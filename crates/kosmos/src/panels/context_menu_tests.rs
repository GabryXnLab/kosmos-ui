//! Uscita animata del menu contestuale (CONTRATTI §C6): dopo la chiusura resta montato per la durata d'uscita; con il
//! movimento ridotto sparisce subito. Esc e clic fuori chiudono, la tastiera nelle voci è quella di `PopupMenu`.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px};

use super::{PopupMenuItem, context_menu};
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
        div().size_full().child(context_menu(div().id("zona").w(px(300.)).h(px(200.)), move |menu, _, _| {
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

fn clic(vcx: &mut VisualTestContext, b: MouseButton, x: f32, y: f32) {
    vcx.simulate_mouse_down(point(px(x), px(y)), b, Default::default());
    vcx.simulate_mouse_up(point(px(x), px(y)), b, Default::default());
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

#[gpui_kit::test]
fn il_menu_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, false);
    clic(&mut vcx, MouseButton::Right, 50., 50.);
    passa(&mut vcx, Duration::from_secs(1));
    assert!(montato(&mut vcx, &s), "aperto: montato");
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert!(montato(&mut vcx, &s), "subito dopo Esc è ancora montato");
    let d = vcx.update(|_, cx| Kosmos::get(cx).theme.motion.slow) * 2;
    passa(&mut vcx, d);
    assert!(!montato(&mut vcx, &s), "dopo la durata d'uscita non c'è più");
}

#[gpui_kit::test]
fn con_movimento_ridotto_il_menu_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    clic(&mut vcx, MouseButton::Right, 50., 50.);
    assert!(montato(&mut vcx, &s));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    assert!(!montato(&mut vcx, &s));
}

#[gpui_kit::test]
fn frecce_e_invio_scelgono_la_voce_e_chiudono(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    clic(&mut vcx, MouseButton::Right, 50., 50.);
    assert!(montato(&mut vcx, &s));
    vcx.simulate_keystrokes("down enter");
    vcx.run_until_parked();
    assert_eq!(s.scelte.get(), 1);
    assert!(!montato(&mut vcx, &s));
}

#[gpui_kit::test]
fn clic_fuori_chiude_e_il_menu_si_riapre(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    clic(&mut vcx, MouseButton::Right, 50., 50.);
    assert!(montato(&mut vcx, &s));
    clic(&mut vcx, MouseButton::Left, 700., 500.);
    assert!(!montato(&mut vcx, &s), "clic fuori: chiuso");
    clic(&mut vcx, MouseButton::Right, 60., 60.);
    assert!(montato(&mut vcx, &s), "riaperto");
}
