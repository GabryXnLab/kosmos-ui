//! Uscita animata della HoverCard (CONTRATTI §C6): dopo la chiusura la scheda è ancora montata, dopo la durata
//! d'uscita no; con il movimento ridotto sparisce subito.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px};

use super::hover_card::HoverCard;
use crate::Kosmos;

struct Radice(Rc<Cell<usize>>);
impl Render for Radice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let disegni = self.0.clone();
        div().size_full().child(HoverCard::new("h", div().w(px(40.)).h(px(20.)), move |_, _| {
            disegni.set(disegni.get() + 1);
            div().child("dentro")
        }))
    }
}

fn setup(cx: &mut TestAppContext, reduce: bool) -> (VisualTestContext, Rc<Cell<usize>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let disegni = Rc::new(Cell::new(0));
    let d = disegni.clone();
    let window = cx.add_window(move |_, _| Radice(d));
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.run_until_parked();
    (vcx, disegni)
}

fn passa(vcx: &mut VisualTestContext, d: Duration) {
    vcx.executor().advance_clock(d);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn montata(vcx: &mut VisualTestContext, n: &Cell<usize>) -> bool {
    let prima = n.get();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    n.get() > prima
}

/// Porta il puntatore sull'innesco e aspetta l'apertura; poi lo toglie e aspetta la tolleranza di chiusura.
fn apri(vcx: &mut VisualTestContext, n: &Cell<usize>) {
    let m = vcx.update(|_, cx| Kosmos::get(cx).theme.motion);
    vcx.simulate_mouse_move(point(px(10.), px(10.)), None, Default::default());
    passa(vcx, m.hover_open * 2);
    passa(vcx, m.slow * 2);
    assert!(montata(vcx, n), "aperta: montata");
}

fn chiudi(vcx: &mut VisualTestContext) {
    let m = vcx.update(|_, cx| Kosmos::get(cx).theme.motion);
    vcx.simulate_mouse_move(point(px(300.), px(300.)), None, Default::default());
    passa(vcx, m.hover_close);
}

#[gpui_kit::test]
fn la_hover_card_chiusa_resta_montata_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, n) = setup(cx, false);
    let m = vcx.update(|_, cx| Kosmos::get(cx).theme.motion);
    apri(&mut vcx, &n);
    chiudi(&mut vcx);
    assert!(montata(&mut vcx, &n), "subito dopo la chiusura è ancora montata");
    passa(&mut vcx, m.slow * 2);
    assert!(!montata(&mut vcx, &n), "dopo la durata d'uscita non c'è più");
}

#[gpui_kit::test]
fn con_movimento_ridotto_la_hover_card_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, n) = setup(cx, true);
    apri(&mut vcx, &n);
    chiudi(&mut vcx);
    assert!(!montata(&mut vcx, &n));
}
