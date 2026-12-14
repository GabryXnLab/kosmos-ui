//! Strato a tutta finestra: apertura, Esc, rifiuto della chiusura, ritorno del focus, uno alla volta.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, FocusHandle, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};
use kosmos::overlays::{self, Fullscreen};

struct Base(FocusHandle);
impl Render for Base {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().track_focus(&self.0)
    }
}

struct Radice(gpui_kit::Entity<overlays::OverlayRoot>);
impl Render for Radice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

struct Strato(Rc<Cell<usize>>);
impl Render for Strato {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.set(self.0.get() + 1);
        div().size_full().child("strato")
    }
}

fn setup(cx: &mut TestAppContext) -> (VisualTestContext, FocusHandle) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        kosmos::install(kosmos::presets::athena(), true, cx);
    });
    let mut focus = None;
    let window = cx.add_window(|window, cx| {
        let h = cx.focus_handle();
        focus = Some(h.clone());
        let v = cx.new(|_| Base(h));
        Radice(overlays::root(v, window, cx))
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let h = focus.expect("focus");
    vcx.update(|window, cx| window.focus(&h, cx));
    vcx.run_until_parked();
    (vcx, h)
}

fn open(vcx: &mut VisualTestContext, content: Fullscreen) {
    vcx.update(|window, cx| overlays::open_fullscreen(window, cx, content));
    vcx.run_until_parked();
}

fn view(vcx: &mut VisualTestContext) -> AnyView {
    vcx.update(|_, cx| cx.new(|_| Strato(Default::default())).into())
}

#[gpui_kit::test]
fn esc_chiude_e_il_focus_torna(cx: &mut TestAppContext) {
    let (mut vcx, base) = setup(cx);
    let v = view(&mut vcx);
    open(&mut vcx, Fullscreen::new(v));
    vcx.update(|window, _| assert!(!base.is_focused(window), "il focus è passato allo strato"));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    vcx.update(|window, _| assert!(base.is_focused(window)));
    // Chiuso: una nuova apertura è accettata.
    let v = view(&mut vcx);
    let chiesto = Rc::new(Cell::new(0));
    let c = chiesto.clone();
    open(&mut vcx, Fullscreen::new(v).on_close_request(move |_, _| { c.set(c.get() + 1); true }));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert_eq!(chiesto.get(), 1);
}

#[gpui_kit::test]
fn la_richiesta_di_chiusura_puo_rifiutare(cx: &mut TestAppContext) {
    let (mut vcx, base) = setup(cx);
    let v = view(&mut vcx);
    let chiesto = Rc::new(Cell::new(0));
    let c = chiesto.clone();
    open(&mut vcx, Fullscreen::new(v).on_close_request(move |_, _| { c.set(c.get() + 1); false }));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert_eq!(chiesto.get(), 1);
    vcx.update(|window, _| assert!(!base.is_focused(window), "rifiutata: lo strato resta"));
    // Da codice si chiude comunque.
    vcx.update(overlays::close_fullscreen);
    vcx.run_until_parked();
    vcx.update(|window, _| assert!(base.is_focused(window)));
    assert_eq!(chiesto.get(), 1);
}

#[gpui_kit::test]
fn la_seconda_apertura_e_ignorata(cx: &mut TestAppContext) {
    let (mut vcx, _) = setup(cx);
    let (a, b) = (view(&mut vcx), view(&mut vcx));
    let chiesto = Rc::new(Cell::new(0));
    let c = chiesto.clone();
    open(&mut vcx, Fullscreen::new(a).on_close_request(move |_, _| { c.set(c.get() + 1); true }));
    open(&mut vcx, Fullscreen::new(b));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert_eq!(chiesto.get(), 1, "resta il primo strato");
}

fn setup_motion(cx: &mut TestAppContext, reduce: bool) -> (VisualTestContext, Rc<Cell<usize>>) {
    let (mut vcx, _) = setup(cx);
    vcx.update(|_, cx| cx.set_reduce_motion(reduce));
    (vcx, Default::default())
}

/// Il contenuto è montato se un fotogramma lo disegna di nuovo.
fn montato(vcx: &mut VisualTestContext, disegni: &Rc<Cell<usize>>) -> bool {
    let prima = disegni.get();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    disegni.get() > prima
}

fn apri_contato(vcx: &mut VisualTestContext, disegni: &Rc<Cell<usize>>) {
    let d = disegni.clone();
    let v: AnyView = vcx.update(|_, cx| cx.new(|_| Strato(d)).into());
    open(vcx, Fullscreen::new(v));
}

#[gpui_kit::test]
fn lo_strato_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, d) = setup_motion(cx, false);
    let m = vcx.update(|_, cx| kosmos::Kosmos::get(cx).theme.motion);
    apri_contato(&mut vcx, &d);
    vcx.executor().advance_clock(m.slow * 2);
    assert!(montato(&mut vcx, &d), "aperto: montato");
    vcx.update(overlays::close_fullscreen);
    vcx.run_until_parked();
    assert!(montato(&mut vcx, &d), "subito dopo la chiusura è ancora montato");
    vcx.executor().advance_clock(m.slow * 2);
    vcx.run_until_parked();
    assert!(!montato(&mut vcx, &d), "dopo la durata d'uscita non c'è più");
}

#[gpui_kit::test]
fn con_movimento_ridotto_lo_strato_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, d) = setup_motion(cx, true);
    apri_contato(&mut vcx, &d);
    assert!(montato(&mut vcx, &d));
    vcx.update(overlays::close_fullscreen);
    vcx.run_until_parked();
    assert!(!montato(&mut vcx, &d));
}
