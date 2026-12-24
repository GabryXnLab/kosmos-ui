//! P-12: il riordino emette un solo evento con gli indici giusti, da trascinamento e da tastiera.
use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px};

use super::{ReorderList, ReorderRow, drop_slot, key_move, shift};

#[test]
fn slot_shift_and_keys() {
    assert_eq!(drop_slot(-30., 40., 4), 0);
    assert_eq!(drop_slot(19., 40., 4), 0);
    assert_eq!(drop_slot(21., 40., 4), 1);
    assert_eq!(drop_slot(500., 40., 4), 3);
    // La riga 1 portata al posto 3: 2 e 3 salgono, 0 resta.
    assert_eq!([0, 2, 3].map(|i| shift(i, 1, 3)), [0., -1., -1.]);
    // La riga 3 portata al posto 1: 1 e 2 scendono.
    assert_eq!([0, 1, 2].map(|i| shift(i, 3, 1)), [0., 1., 1.]);
    assert_eq!(key_move(0, true, 3), None);
    assert_eq!(key_move(0, false, 3), Some((0, 1)));
    assert_eq!(key_move(2, false, 3), None);
}

type Log = Rc<RefCell<Vec<(usize, usize)>>>;

struct Harness(Log);

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.0.clone();
        div().w(px(300.)).child(
            ReorderList::new("r")
                .row_height(px(40.))
                .rows(["a", "b", "c", "d"].map(|k| ReorderRow::new(k, k, k)))
                .on_reorder(move |&(a, b), _, _| log.borrow_mut().push((a, b))),
        )
    }
}

fn setup(cx: &mut TestAppContext) -> (VisualTestContext, Log) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let log = Log::default();
    let view = cx.new(|_| Harness(log.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    (vcx, log)
}

#[gpui_kit::test]
fn keyboard_moves_the_focused_row_with_one_event(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup(cx);
    vcx.simulate_keystrokes("tab");
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_keystrokes("alt-down");
    assert_eq!(*log.borrow(), [(0, 1)]);
    // L'app non ha riordinato: la riga a fuoco è ancora la prima e al bordo alto non succede nulla.
    vcx.simulate_keystrokes("alt-up");
    assert_eq!(*log.borrow(), [(0, 1)]);
}

#[gpui_kit::test]
fn dragging_a_row_emits_one_event_on_drop(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup(cx);
    let m = Modifiers::default();
    vcx.simulate_mouse_down(point(px(100.), px(20.)), MouseButton::Left, m);
    for y in [30., 60., 90., 120., 140.] {
        vcx.simulate_mouse_move(point(px(100.), px(y)), Some(MouseButton::Left), m);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    assert!(log.borrow().is_empty(), "nessun evento prima del rilascio");
    vcx.simulate_mouse_up(point(px(100.), px(140.)), MouseButton::Left, m);
    vcx.run_until_parked();
    // Riga 0 presa al centro e lasciata a y 140: la presa la fissa GPUI all'avvio del trascinamento (oltre la soglia,
    // y 20-30), quindi il centro della riga cade fra 130 e 140 → posto 3.
    assert_eq!(*log.borrow(), [(0, 3)]);
}

/// Lista le cui righe cambiano mentre si trascina.
struct Live(Log, Rc<RefCell<Vec<&'static str>>>);

impl Render for Live {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.0.clone();
        let rows: Vec<_> = self.1.borrow().iter().map(|k| ReorderRow::new(*k, *k, *k)).collect();
        div().w(px(300.)).child(ReorderList::new("r").row_height(px(40.)).rows(rows).on_reorder(move |&(a, b), _, _| log.borrow_mut().push((a, b))))
    }
}

#[gpui_kit::test]
fn rows_changed_during_a_drag_keep_the_held_row(cx: &mut TestAppContext) {
    let _ = setup(cx);
    let (log, rows) = (Log::default(), Rc::new(RefCell::new(vec!["a", "b", "c", "d"])));
    let view = cx.new(|_| Live(log.clone(), rows.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let m = Modifiers::default();
    // Prende «d», cambia le righe, porta in cima e lascia.
    let mut drag = |after: &[&'static str]| {
        *rows.borrow_mut() = vec!["a", "b", "c", "d"];
        log.borrow_mut().clear();
        let draw = |vcx: &mut VisualTestContext| {
            vcx.update(|w, _| w.refresh());
            vcx.run_until_parked();
        };
        draw(&mut vcx);
        vcx.simulate_mouse_down(point(px(100.), px(140.)), MouseButton::Left, m);
        for y in [130., 120.] {
            vcx.simulate_mouse_move(point(px(100.), px(y)), Some(MouseButton::Left), m);
        }
        draw(&mut vcx);
        *rows.borrow_mut() = after.to_vec();
        draw(&mut vcx);
        vcx.simulate_mouse_move(point(px(100.), px(10.)), Some(MouseButton::Left), m);
        draw(&mut vcx);
        vcx.simulate_mouse_up(point(px(100.), px(10.)), MouseButton::Left, m);
        vcx.run_until_parked();
        log.borrow().clone()
    };
    assert_eq!(drag(&["b", "d"]), [(1, 0)], "«d» ora è la seconda");
    assert_eq!(drag(&["a", "b"]), [], "«d» non c'è più");
}

#[gpui_kit::test]
fn removing_the_focused_row_leaves_the_focus_to_its_neighbour(cx: &mut TestAppContext) {
    let _ = setup(cx);
    let (log, rows) = (Log::default(), Rc::new(RefCell::new(vec!["a", "b", "c", "d"])));
    let view = cx.new(|_| Live(log.clone(), rows.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    let draw = |vcx: &mut VisualTestContext| {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    };
    draw(&mut vcx);
    vcx.simulate_keystrokes("tab");
    draw(&mut vcx);
    vcx.simulate_keystrokes("end");
    draw(&mut vcx);
    // L'ultima, poi la prima rimasta: il fuoco passa sempre a una riga che c'è.
    rows.borrow_mut().pop();
    draw(&mut vcx);
    vcx.simulate_keystrokes("alt-up");
    assert_eq!(*log.borrow(), [(2, 1)]);
}
