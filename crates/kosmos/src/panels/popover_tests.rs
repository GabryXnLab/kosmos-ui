//! Uscita animata del Popover (CONTRATTI §C6): dopo la chiusura il contenuto è ancora montato, dopo la durata
//! d'uscita no; con il movimento ridotto sparisce subito.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};

use super::popover::{Popover, PopoverClose};
use crate::Kosmos;

#[derive(Default, Clone)]
struct Sonda {
    disegni: Rc<Cell<usize>>,
    chiudi: Rc<RefCell<Option<PopoverClose>>>,
}

struct Radice(Sonda);
impl Render for Radice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let s = self.0.clone();
        div().size_full().child(
            Popover::new("p").open_initially(true).trigger(div().w(gpui_kit::px(40.)).h(gpui_kit::px(20.))).content_closable(move |c, _, _| {
                s.disegni.set(s.disegni.get() + 1);
                *s.chiudi.borrow_mut() = Some(c.clone());
                div().child("dentro")
            }),
        )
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

fn passa(vcx: &mut VisualTestContext, d: Duration) {
    vcx.executor().advance_clock(d);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

/// Disegni del contenuto durante un fotogramma.
fn montato(vcx: &mut VisualTestContext, s: &Sonda) -> bool {
    let prima = s.disegni.get();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    s.disegni.get() > prima
}

fn chiudi(vcx: &mut VisualTestContext, s: &Sonda) {
    let c = s.chiudi.borrow().clone().expect("contenuto disegnato");
    vcx.update(|w, cx| c.close(w, cx));
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn il_popover_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, false);
    let m = vcx.update(|_, cx| Kosmos::get(cx).theme.motion);
    passa(&mut vcx, Duration::from_secs(1));
    assert!(montato(&mut vcx, &s), "aperto: montato");
    chiudi(&mut vcx, &s);
    assert!(montato(&mut vcx, &s), "subito dopo la chiusura è ancora montato");
    passa(&mut vcx, m.slow * 2);
    assert!(!montato(&mut vcx, &s), "dopo la durata d'uscita non c'è più");
}

#[gpui_kit::test]
fn con_movimento_ridotto_il_popover_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, s) = setup(cx, true);
    passa(&mut vcx, Duration::from_secs(1));
    assert!(montato(&mut vcx, &s));
    chiudi(&mut vcx, &s);
    assert!(!montato(&mut vcx, &s));
}
