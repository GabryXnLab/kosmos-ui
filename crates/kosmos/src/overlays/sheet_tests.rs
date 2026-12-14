//! Uscita animata dello sheet (CONTRATTI §C6): dopo la chiusura è ancora montato, dopo la durata d'uscita no; con il
//! movimento ridotto sparisce subito; la larghezza non supera 3/4 della finestra.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px};

use super::sheet::{Sheet, close_sheet, open_sheet, sheet_width};
use super::{OverlayRoot, Side, root};
use crate::Kosmos;

struct Vuota;
impl Render for Vuota {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full()
    }
}

struct Radice(Option<Entity<OverlayRoot>>);
impl Render for Radice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = self.0.get_or_insert_with(|| {
            let v: AnyView = cx.new(|_| Vuota).into();
            root(v, window, cx)
        });
        host.clone()
    }
}

fn setup(cx: &mut TestAppContext, reduce: bool) -> (VisualTestContext, Rc<Cell<usize>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let window = cx.add_window(|_, _| Radice(None));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.run_until_parked();
    let n = Rc::new(Cell::new(0));
    let c = n.clone();
    vcx.update(|w, cx| {
        open_sheet(w, cx, Side::Right, move |_, _| {
            c.set(c.get() + 1);
            Sheet::new("Titolo").body("corpo")
        })
    });
    vcx.run_until_parked();
    (vcx, n)
}

fn passa(vcx: &mut VisualTestContext, d: Duration) {
    vcx.executor().advance_clock(d);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn montato(vcx: &mut VisualTestContext, n: &Cell<usize>) -> bool {
    let prima = n.get();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    n.get() > prima
}

#[gpui_kit::test]
fn lo_sheet_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let (mut vcx, n) = setup(cx, false);
    let m = vcx.update(|_, cx| Kosmos::get(cx).theme.motion);
    passa(&mut vcx, m.slow * 2);
    assert!(montato(&mut vcx, &n), "aperto: montato");
    vcx.update(close_sheet);
    vcx.run_until_parked();
    assert!(montato(&mut vcx, &n), "subito dopo la chiusura è ancora montato");
    passa(&mut vcx, m.fast * 2);
    assert!(!montato(&mut vcx, &n), "dopo la durata d'uscita non c'è più");
}

#[gpui_kit::test]
fn con_movimento_ridotto_lo_sheet_sparisce_subito(cx: &mut TestAppContext) {
    let (mut vcx, n) = setup(cx, true);
    assert!(montato(&mut vcx, &n));
    vcx.update(close_sheet);
    vcx.run_until_parked();
    assert!(!montato(&mut vcx, &n));
}

#[test]
fn la_larghezza_dello_sheet_non_supera_tre_quarti_della_finestra() {
    let h = px(32.);
    assert_eq!(sheet_width(None, h, px(4000.)), h * 14.);
    assert_eq!(sheet_width(None, h, px(760.)), h * 14.);
    assert_eq!(sheet_width(None, h, px(500.)), px(375.));
    assert_eq!(sheet_width(Some(px(900.)), h, px(760.)), px(570.));
    assert_eq!(sheet_width(Some(px(300.)), h, px(760.)), px(300.));
}
