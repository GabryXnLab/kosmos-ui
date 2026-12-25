//! `Tour`: Invio avanza, Esc salta, Avanti sull'ultimo finisce; gli eventi sono quelli attesi e il fuoco torna indietro.
use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Tour, TourEvent, TourStep, install, presets, tour_anchor, tour_anchor_bounds};

struct Host {
    tour: Entity<Tour>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(div().m(px(40.)).child(tour_anchor("uno", div().w(px(120.)).h(px(32.)))))
            .child(div().m(px(40.)).child(tour_anchor("due", div().w(px(120.)).h(px(32.)))))
            .child(self.tour.clone())
    }
}

fn setup(cx: &mut TestAppContext) -> (Entity<Tour>, VisualTestContext, Rc<RefCell<Vec<TourEvent>>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let steps = vec![
            TourStep::new("uno", "Primo", "Il primo passo"),
            TourStep::new("due", "Secondo", "Il secondo passo"),
            TourStep::new("assente", "Terzo", "Un bersaglio mai disegnato: la scheda sta al centro"),
        ];
        Host { tour: cx.new(|cx| Tour::new(steps, window, cx)) }
    });
    let tour = window.root(cx).unwrap().read_with(cx, |h, _| h.tour.clone());
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    vcx.update(|_, cx| {
        cx.subscribe(&tour, move |_, ev: &TourEvent, _| l.borrow_mut().push(*ev)).detach();
    });
    vcx.simulate_resize(size(px(900.), px(600.)));
    frames(&mut vcx);
    (tour, vcx, log)
}

fn frames(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
}

fn start(tour: &Entity<Tour>, vcx: &mut VisualTestContext) {
    vcx.update(|w, cx| tour.update(cx, |t, cx| t.start(w, cx)));
    frames(vcx);
}

#[gpui_kit::test]
fn invio_avanza_fino_alla_fine_ed_emette_gli_eventi_giusti(cx: &mut TestAppContext) {
    let (tour, mut vcx, log) = setup(cx);
    assert!(!vcx.read(|cx| tour.read(cx).is_active()));
    start(&tour, &mut vcx);
    assert!(vcx.read(|cx| tour.read(cx).is_active()));
    vcx.simulate_keystrokes("enter");
    vcx.simulate_keystrokes("enter");
    assert_eq!(vcx.read(|cx| tour.read(cx).step()), 2);
    vcx.simulate_keystrokes("enter");
    assert!(!vcx.read(|cx| tour.read(cx).is_active()));
    assert_eq!(*log.borrow(), [TourEvent::StepChanged(0), TourEvent::StepChanged(1), TourEvent::StepChanged(2), TourEvent::Finished]);
}

#[gpui_kit::test]
fn esc_salta_al_passo_corrente_e_indietro_torna_al_precedente(cx: &mut TestAppContext) {
    let (tour, mut vcx, log) = setup(cx);
    start(&tour, &mut vcx);
    vcx.simulate_keystrokes("enter");
    vcx.simulate_keystrokes("left");
    vcx.simulate_keystrokes("enter");
    vcx.simulate_keystrokes("escape");
    assert!(!vcx.read(|cx| tour.read(cx).is_active()));
    assert_eq!(*log.borrow(), [TourEvent::StepChanged(0), TourEvent::StepChanged(1), TourEvent::StepChanged(0), TourEvent::StepChanged(1), TourEvent::Skipped(1)]);
    // Spento, Invio non emette più niente.
    vcx.simulate_keystrokes("enter");
    assert_eq!(log.borrow().len(), 5);
}

#[gpui_kit::test]
fn un_tour_si_puo_riavviare_dopo_averlo_saltato(cx: &mut TestAppContext) {
    let (tour, mut vcx, log) = setup(cx);
    start(&tour, &mut vcx);
    vcx.simulate_keystrokes("escape");
    start(&tour, &mut vcx);
    assert_eq!(vcx.read(|cx| tour.read(cx).step()), 0);
    assert_eq!(*log.borrow(), [TourEvent::StepChanged(0), TourEvent::Skipped(0), TourEvent::StepChanged(0)]);
}

#[gpui_kit::test]
fn dopo_un_clic_sui_bottoni_la_tastiera_guida_ancora_il_tour(cx: &mut TestAppContext) {
    let (tour, mut vcx, _) = setup(cx);
    start(&tour, &mut vcx);
    // Tab porta sul bottone «Salta»: Invio lo aziona, non avanza.
    fuoco_avanti(&mut vcx, 1);
    frames(&mut vcx);
    premi(&mut vcx, "enter");
    frames(&mut vcx);
    assert!(!vcx.read(|cx| tour.read(cx).is_active()), "Invio su «Salta» chiude");
    assert_eq!(vcx.read(|cx| tour.read(cx).step()), 0);
    // «Avanti» dal suo bottone smonta il bottone a fuoco: Esc deve chiudere lo stesso.
    start(&tour, &mut vcx);
    fuoco_avanti(&mut vcx, 2);
    frames(&mut vcx);
    premi(&mut vcx, "space");
    frames(&mut vcx);
    assert_eq!(vcx.read(|cx| tour.read(cx).step()), 1);
    vcx.simulate_keystrokes("escape");
    assert!(!vcx.read(|cx| tour.read(cx).is_active()), "Esc chiude dopo un clic su «Avanti»");
}

/// Tasto premuto e rilasciato: un bottone si aziona al rilascio.
fn premi(vcx: &mut VisualTestContext, key: &'static str) {
    vcx.simulate_keystrokes(key);
    vcx.simulate_event(gpui_kit::KeyUpEvent { keystroke: gpui_kit::Keystroke::parse(key).unwrap() });
}

/// Come Tab, che senza `Root` non è legato.
fn fuoco_avanti(vcx: &mut VisualTestContext, n: usize) {
    for _ in 0..n {
        vcx.update(|w, cx| w.focus_next(cx));
        frames(vcx);
    }
}

struct Mutevole {
    tour: Entity<Tour>,
    bersaglio: bool,
    fuori: gpui_kit::FocusHandle,
}

impl Render for Mutevole {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(div().track_focus(&self.fuori).w(px(10.)).h(px(10.)))
            .when(self.bersaglio, |d| d.child(div().m(px(40.)).child(tour_anchor("sparisce", div().w(px(120.)).h(px(32.))))))
            .child(self.tour.clone())
    }
}

fn mutevole(cx: &mut TestAppContext, passi: usize) -> (Entity<Mutevole>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let steps = (0..passi).map(|_| TourStep::new("sparisce", "Passo", "Testo")).collect();
        Mutevole { tour: cx.new(|cx| Tour::new(steps, window, cx)), bersaglio: true, fuori: cx.focus_handle() }
    });
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(600.)));
    frames(&mut vcx);
    (view, vcx)
}

#[gpui_kit::test]
fn un_bersaglio_sparito_non_resta_registrato(cx: &mut TestAppContext) {
    let (view, mut vcx) = mutevole(cx, 1);
    let tour = vcx.read(|cx| view.read(cx).tour.clone());
    start(&tour, &mut vcx);
    assert!(vcx.read(|cx| tour_anchor_bounds(cx, "sparisce")).is_some());
    view.update(&mut vcx, |v, cx| {
        v.bersaglio = false;
        cx.notify();
    });
    frames(&mut vcx);
    assert!(vcx.read(|cx| tour_anchor_bounds(cx, "sparisce")).is_none(), "l'elemento non c'è più");
    assert!(vcx.read(|cx| tour.read(cx).is_active()), "il tour va avanti, con la scheda al centro");
    view.update(&mut vcx, |v, cx| {
        v.bersaglio = true;
        cx.notify();
    });
    frames(&mut vcx);
    assert!(vcx.read(|cx| tour_anchor_bounds(cx, "sparisce")).is_some(), "ricomparso, si ritrova");
}

#[gpui_kit::test]
fn avviato_due_volte_il_tour_restituisce_il_fuoco_a_chi_lo_aveva(cx: &mut TestAppContext) {
    let (view, mut vcx) = mutevole(cx, 2);
    let (tour, fuori) = vcx.read(|cx| (view.read(cx).tour.clone(), view.read(cx).fuori.clone()));
    vcx.update(|w, cx| w.focus(&fuori, cx));
    frames(&mut vcx);
    start(&tour, &mut vcx);
    start(&tour, &mut vcx);
    vcx.simulate_keystrokes("escape");
    assert!(vcx.update(|w, _| fuori.is_focused(w)));
}

#[gpui_kit::test]
fn un_tour_senza_passi_non_parte_e_non_disegna(cx: &mut TestAppContext) {
    let (view, mut vcx) = mutevole(cx, 0);
    let tour = vcx.read(|cx| view.read(cx).tour.clone());
    start(&tour, &mut vcx);
    vcx.update(|w, cx| {
        tour.update(cx, |t, cx| {
            t.next(w, cx);
            t.back(w, cx);
            t.skip(w, cx);
            t.stop(w, cx);
        })
    });
    frames(&mut vcx);
    assert!(!vcx.read(|cx| tour.read(cx).is_active()));
}
