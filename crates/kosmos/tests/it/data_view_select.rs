//! `DataView::select`: preselezione di una riga per indice originale.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Cell, Column, DataView, TableSource, install, presets};

struct Tre;
impl TableSource for Tre {
    fn rows(&self) -> usize {
        3
    }
    fn cell(&self, row: usize, _: usize) -> Cell {
        Cell::text(format!("r{row}"))
    }
}

struct Vista(Entity<DataView>);
impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

#[gpui_kit::test]
fn select_marks_original_row(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let held: Rc<RefCell<Option<Entity<DataView>>>> = Rc::default();
    let h = held.clone();
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|cx| DataView::new("t", vec![Column::text("A")], Tre, window, cx));
        *h.borrow_mut() = Some(view.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vista(view)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(400.)));
    let view = held.borrow().clone().expect("vista");
    let sel = |v: &mut VisualTestContext| v.update(|_, cx| view.read(cx).selected());
    assert_eq!(sel(&mut vcx), None);
    vcx.update(|_, cx| view.update(cx, |v, cx| v.select(9, cx))); // fuori dalla sorgente: ignorata
    assert_eq!(sel(&mut vcx), None);
    vcx.update(|_, cx| view.update(cx, |v, cx| v.select(2, cx)));
    assert_eq!(sel(&mut vcx), Some(2));
}
