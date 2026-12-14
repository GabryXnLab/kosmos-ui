//! Uscita animata del menu a tendina (CONTRATTI §C6): il menu vive in un `Popover`, quindi dopo la chiusura resta
//! montato per la durata d'uscita; con il movimento ridotto sparisce subito. Tastiera e clic fuori continuano a chiuderlo.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px};

use super::{PopupMenuItem, menu_button};
use crate::Kosmos;

#[derive(Default, Clone)]
struct Sonda {
    disegni: Rc<Cell<usize>>,
    scelte: Rc<Cell<usize>>,
}

struct Radice(Sonda);
impl Render for Radice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let s = self.0.clone();
        div().size_full().child(menu_button("m", "Azioni", move |menu, _, _| {
            let (d, c) = (s.disegni.clone(), s.scelte.clone());
            menu.item(
                PopupMenuItem::element(move |_, _| {
                    d.set(d.get() + 1);
                    div().child("voce")
                })
                .on_click(move |_, _, _| c.set(c.get() + 1)),
            )
        }))
    }
}

fn setup(cx: &mut TestAppContext, reduce: bool) -> (VisualTestContext, Sonda) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let sonda = Sonda::default();
    let s = sonda.clone();
    let window = cx.add_window(move |_, _| Radice(s));
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.run_until_parked();
    (vcx, sonda)
}

fn clic(vcx: &mut VisualTestContext, x: f32, y: f32) {
    vcx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Default::default());
    vcx.run_until_parked();
}

fn passa(vcx: &mut VisualTestContext, d: Duration) {
    vcx.executor().advance_clock(d);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn montato(vcx: &mut VisualTestContext, s: &Sonda) -> bool {
    let prima = s.disegni.get();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    s.disegni.get() > prima
}

fn durata_uscita(vcx: &mut VisualTestContext) -> Duration {
    vcx.update(|_, cx| Kosmos::get(cx).theme.motion.slow) * 2
}

#[gpui_kit::test]
fn il_menu_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, false);
    clic(&mut vcx, 10., 10.);
    passa(&mut vcx, Duration::from_secs(1));
    assert!(montato(&mut vcx, &s), "aperto: montato");
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert!(montato(&mut vcx, &s), "subito dopo Esc è ancora montato");
    let d = durata_uscita(&mut vcx);
    passa(&mut vcx, d);
    assert!(!montato(&mut vcx, &s), "dopo la durata d'uscita non c'è più");
}

#[gpui_kit::test]
fn con_movimento_ridotto_il_menu_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    clic(&mut vcx, 10., 10.);
    assert!(montato(&mut vcx, &s));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert!(!montato(&mut vcx, &s));
}

#[gpui_kit::test]
fn frecce_e_invio_scelgono_la_voce_e_chiudono(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    clic(&mut vcx, 10., 10.);
    assert!(montato(&mut vcx, &s));
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();
    assert_eq!(s.scelte.get(), 1, "Invio sulla voce evidenziata la sceglie");
    assert!(!montato(&mut vcx, &s), "scelta la voce il menu si chiude");
}

#[gpui_kit::test]
fn clic_fuori_chiude_e_il_menu_si_riapre(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    clic(&mut vcx, 10., 10.);
    assert!(montato(&mut vcx, &s));
    clic(&mut vcx, 700., 500.);
    assert!(!montato(&mut vcx, &s), "clic fuori: chiuso");
    clic(&mut vcx, 10., 10.);
    assert!(montato(&mut vcx, &s), "riaperto");
}

#[gpui_kit::test]
fn tab_e_invio_aprono_il_menu_e_giu_invio_scelgono(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
        cx.set_reduce_motion(true);
    });
    let s = Sonda::default();
    let vista = cx.new(|_| Radice(s.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(vista.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let tasto = |vcx: &mut VisualTestContext, k: &str| {
        let keystroke = vcx.update(|_, cx| gpui_kit::Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
        vcx.simulate_event(gpui_kit::KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
        vcx.simulate_event(gpui_kit::KeyUpEvent { keystroke });
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    };
    vcx.simulate_keystrokes("tab");
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    tasto(&mut vcx, "enter");
    assert!(montato(&mut vcx, &s), "Tab porta il focus sull'innesco, Invio apre");
    tasto(&mut vcx, "down");
    tasto(&mut vcx, "enter");
    assert_eq!(s.scelte.get(), 1);
}
