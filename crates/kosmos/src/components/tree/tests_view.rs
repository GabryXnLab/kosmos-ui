//! Prove della resa: parti pure (sezioni, tastiera, rilascio) e la vista in una finestra di prova.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{SharedString, point, px, size};

use super::dnd::move_event;
use super::nav::{self, Step};
use super::section::{layout, starts, Line};
use super::*;

fn tree() -> Vec<TreeItem> {
    // 0 A / 1 a1 / 2 a2 / 3 B / 4 b1 / 5 C
    vec![
        TreeItem::new("A", "Alfa"),
        TreeItem::new("a1", "Uno").parent("A"),
        TreeItem::new("a2", "Due").parent("A"),
        TreeItem::new("B", "Beta"),
        TreeItem::new("b1", "Tre").parent("B"),
        TreeItem::new("C", "Gamma"),
    ]
}

fn ids(v: &[&str]) -> Vec<SharedString> {
    v.iter().map(|s| SharedString::from(s.to_string())).collect()
}

fn rows(depths: &[(u32, u16)]) -> Vec<Row> {
    depths.iter().map(|&(item, depth)| Row { item, depth, open: false, last: false, branch: false }).collect()
}

#[test]
fn sections_group_roots_and_hide_closed_ones() {
    let all = rows(&[(0, 0), (1, 1), (3, 0), (4, 1), (5, 0)]);
    let (mut out, mut lines) = (Vec::new(), Vec::new());
    // Sezione 0 da A (voce 0), sezione 1 da C (voce 5).
    layout(&all, &[0, 5], &[0, 1], &[false, false], &mut out, &mut lines);
    assert_eq!(lines, [Line::Section(0), Line::Row(0), Line::Row(1), Line::Row(2), Line::Row(3), Line::Section(1), Line::Row(4)]);
    layout(&all, &[0, 5], &[0, 1], &[true, false], &mut out, &mut lines);
    assert_eq!(lines, [Line::Section(0), Line::Section(1), Line::Row(0)]);
    assert_eq!(out.iter().map(|r| r.item).collect::<Vec<_>>(), [5]);
}

#[test]
fn section_header_follows_the_first_visible_root_under_a_filter() {
    // Il filtro ha tolto A (inizio della sezione 0): l'intestazione compare sulla prima radice rimasta del gruppo.
    let all = rows(&[(3, 0), (4, 1), (5, 0)]);
    let (mut out, mut lines) = (Vec::new(), Vec::new());
    layout(&all, &[0, 5], &[0, 1], &[false, false], &mut out, &mut lines);
    assert_eq!(lines, [Line::Section(0), Line::Row(0), Line::Row(1), Line::Section(1), Line::Row(2)]);
}

#[test]
fn unknown_first_root_is_ignored() {
    let items = tree();
    let secs = vec![TreeSection::new("s0", "S0", "A"), TreeSection::new("sx", "SX", "nope"), TreeSection::new("s1", "S1", "C")];
    let (mut st, mut ow) = (Vec::new(), Vec::new());
    starts(&items, &secs, &mut st, &mut ow);
    assert_eq!((st, ow), (vec![0, 5], vec![0, 2]));
}

#[test]
fn keyboard_steps_clamp_and_start_from_the_edges() {
    assert_eq!(nav::step(0, None, Step::Down, 10), None);
    assert_eq!(nav::step(5, None, Step::Down, 10), Some(0));
    assert_eq!(nav::step(5, None, Step::Up, 10), Some(4));
    assert_eq!(nav::step(5, Some(4), Step::Down, 10), Some(4));
    assert_eq!(nav::step(5, Some(0), Step::Up, 10), Some(0));
    assert_eq!(nav::step(30, Some(3), Step::PageDown, 10), Some(13));
    assert_eq!(nav::step(30, Some(3), Step::PageUp, 10), Some(0));
    assert_eq!((nav::step(9, Some(4), Step::Home, 10), nav::step(9, Some(4), Step::End, 10)), (Some(0), Some(8)));
}

#[test]
fn parent_and_first_child_rows() {
    let r = rows(&[(0, 0), (1, 1), (2, 2), (3, 1), (4, 0)]);
    assert_eq!(nav::parent_row(&r, 2), Some(1));
    assert_eq!(nav::parent_row(&r, 3), Some(0));
    assert_eq!(nav::parent_row(&r, 0), None);
    assert_eq!(nav::first_child(&r, 0), Some(1));
    assert_eq!(nav::first_child(&r, 2), None);
    assert_eq!(nav::first_child(&r, 4), None);
}

#[test]
fn type_ahead_cycles_on_one_letter_and_refines_on_more() {
    let items = tree();
    let r = rows(&[(0, 0), (1, 1), (3, 0)]);
    let label = |i: u32| items[i as usize].label.as_ref();
    // «Alfa», «Uno», «Beta»: una lettera cerca dopo il cursore, più lettere restano sulla riga se ancora corrisponde.
    assert_eq!(nav::find_prefix(&r, label, Some(0), "b"), Some(2));
    assert_eq!(nav::find_prefix(&r, label, Some(0), "a"), Some(0));
    assert_eq!(nav::find_prefix(&r, label, Some(0), "al"), Some(0));
    assert_eq!(nav::find_prefix(&r, label, None, "u"), Some(1));
    assert_eq!(nav::find_prefix(&r, label, Some(0), "zz"), None);
}

#[test]
fn drop_maps_to_move_events() {
    let items = tree();
    let mv = |d| match move_event(&items, ids(&["C"]), d) {
        TreeEvent::Move { into, before, .. } => (into.map(|s| s.to_string()), before.map(|s| s.to_string())),
        e => panic!("{e:?}"),
    };
    assert_eq!(mv(Drop::Into(3)), (Some("B".into()), None));
    assert_eq!(mv(Drop::Before(2)), (None, Some("a2".into())));
    // Dopo a1: prima di a2. Dopo a2 (ultimo figlio): in coda ai figli di A. Dopo B: prima di C è la mossa stessa, quindi in coda.
    assert_eq!(mv(Drop::After(1)), (None, Some("a2".into())));
    assert_eq!(mv(Drop::After(2)), (Some("A".into()), None));
    assert_eq!(mv(Drop::After(3)), (None, None));
}

#[test]
fn after_skips_the_dragged_siblings() {
    let items = tree();
    let TreeEvent::Move { before, .. } = move_event(&items, ids(&["a2"]), Drop::After(1)) else { panic!() };
    assert_eq!(before, None);
}

pub(super) fn events(cx: &mut gpui_kit::TestAppContext) -> (gpui_kit::Entity<TreeView>, &mut gpui_kit::VisualTestContext, Rc<RefCell<Vec<TreeEvent>>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|_, _| TreeView::new("t").items(tree()).expanded(ids(&["A"])));
    let log: Rc<RefCell<Vec<TreeEvent>>> = Rc::default();
    let l = log.clone();
    vcx.update(|_, cx| cx.subscribe(&view, move |_, ev: &TreeEvent, _| l.borrow_mut().push(ev.clone())).detach());
    (view, vcx, log)
}

#[gpui_kit::test]
fn the_view_selects_toggles_and_reveals_through_its_api(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, log) = events(cx);
    vcx.update(|_, cx| {
        view.update(cx, |t, cx| {
            assert_eq!(t.rows.len(), 5);
            t.reveal("b1", cx);
            assert_eq!(t.rows.len(), 6);
            assert_eq!(t.selected_ids(), ids(&["b1"]));
            t.set_filter("due", cx);
            assert_eq!(t.rows.iter().map(|r| r.item).collect::<Vec<_>>(), [0, 2]);
        });
    });
    let got = log.borrow();
    assert!(matches!(&got[0], TreeEvent::Toggle { id, open: true } if id.as_ref() == "B"));
    assert!(matches!(&got[1], TreeEvent::Select(v) if v.len() == 1));
}

#[gpui_kit::test]
fn set_items_keeps_selection_by_id(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, _) = events(cx);
    vcx.update(|_, cx| {
        view.update(cx, |t, cx| {
            t.reveal("a2", cx);
            let mut moved = tree();
            moved.rotate_left(1);
            t.set_items(moved, cx);
            assert_eq!(t.selected_ids(), ids(&["a2"]));
            t.set_items(vec![TreeItem::new("z", "Z")], cx);
            assert!(t.selected_ids().is_empty());
        });
    });
}

#[gpui_kit::test]
fn keyboard_moves_selection_opens_and_asks_for_rename_and_context(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, log) = events(cx);
    vcx.draw(point(gpui_kit::Pixels::ZERO, gpui_kit::Pixels::ZERO), size(px(240.), px(400.)), |_, _| gpui_kit::div().size(px(400.)).child(view.clone()));
    vcx.update(|w, cx| {
        let f = view.update(cx, |t, cx| t.focus_handle(cx));
        w.focus(&f, cx);
    });
    vcx.simulate_keystrokes("down down right enter delete");
    let got = log.borrow();
    // Giù, Giù: «Uno» (a1) dopo «Alfa»; → su una foglia non fa nulla; Invio apre; Canc chiede il contesto.
    assert!(matches!(&got[0], TreeEvent::Select(v) if v[0].as_ref() == "A"));
    assert!(matches!(&got[1], TreeEvent::Select(v) if v[0].as_ref() == "a1"));
    assert!(got.iter().any(|e| matches!(e, TreeEvent::Open(id) if id.as_ref() == "a1")));
    assert!(matches!(got.last(), Some(TreeEvent::Context { id, .. }) if id.as_ref() == "a1"));
}

#[gpui_kit::test]
fn left_and_right_collapse_and_expand(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, log) = events(cx);
    vcx.draw(point(gpui_kit::Pixels::ZERO, gpui_kit::Pixels::ZERO), size(px(240.), px(400.)), |_, _| gpui_kit::div().size(px(400.)).child(view.clone()));
    vcx.update(|w, cx| {
        let f = view.update(cx, |t, cx| t.focus_handle(cx));
        w.focus(&f, cx);
    });
    vcx.simulate_keystrokes("down left");
    assert!(matches!(log.borrow().last(), Some(TreeEvent::Toggle { id, open: false }) if id.as_ref() == "A"));
    vcx.simulate_keystrokes("right");
    assert!(matches!(log.borrow().last(), Some(TreeEvent::Toggle { id, open: true }) if id.as_ref() == "A"));
}

#[gpui_kit::test]
fn items_replaced_during_a_drag_never_move_the_wrong_item(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, VisualTestContext};
    let (view, vcx, log) = events(cx);
    let m = Modifiers::default();
    let redraw = |vcx: &mut VisualTestContext| {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    };
    let lift = |vcx: &mut VisualTestContext| {
        view.update(vcx, |t, cx| t.set_items(tree().into_iter().map(|t| t.draggable(true)).collect(), cx));
        redraw(vcx);
        log.borrow_mut().clear();
        // Ultima riga (Gamma): la quinta con «A» aperta e «B» chiusa.
        let y = view.read_with(vcx, |t, _| f32::from(t.bounds.get().origin.y)) + super::view::ROW_H * 4.5;
        for (i, dy) in [0., 6., 8.].into_iter().enumerate() {
            let at = point(px(60.), px(y + dy));
            if i == 0 { vcx.simulate_mouse_down(at, MouseButton::Left, m) } else { vcx.simulate_mouse_move(at, Some(MouseButton::Left), m) }
        }
        assert!(vcx.update(|_, cx| cx.has_active_drag()), "il trascinamento è partito");
        redraw(vcx);
        y
    };
    let top = |y: f32| point(px(60.), px(y - super::view::ROW_H * 4.4));
    // L'elenco si riordina con la voce in mano: si muove ancora Gamma.
    let y = lift(vcx);
    let mut turned: Vec<TreeItem> = tree().into_iter().map(|t| t.draggable(true)).collect();
    turned.rotate_left(1);
    turned.swap(4, 3);
    view.update(vcx, |t, cx| t.set_items(turned, cx));
    redraw(vcx);
    vcx.simulate_mouse_move(top(y), Some(MouseButton::Left), m);
    vcx.simulate_mouse_up(top(y), MouseButton::Left, m);
    vcx.run_until_parked();
    let moved: Vec<_> = log.borrow().iter().filter_map(|e| match e { TreeEvent::Move { ids, .. } => Some(ids.clone()), _ => None }).collect();
    assert_eq!(moved, [ids(&["C"])]);
    // La voce presa sparisce e l'elenco si accorcia: nessun evento, nessun panico.
    let y = lift(vcx);
    view.update(vcx, |t, cx| t.set_items(vec![TreeItem::new("A", "Alfa")], cx));
    redraw(vcx);
    vcx.simulate_mouse_move(top(y), Some(MouseButton::Left), m);
    vcx.simulate_mouse_up(top(y), MouseButton::Left, m);
    vcx.run_until_parked();
    assert!(!log.borrow().iter().any(|e| matches!(e, TreeEvent::Move { .. })));
}

#[gpui_kit::test]
fn reloading_the_same_items_keeps_the_drop_target(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton};
    let (view, vcx, log) = events(cx);
    let items = || tree().into_iter().map(|t| { let folder = t.id == "B"; t.droppable(folder) }).collect::<Vec<_>>();
    let m = Modifiers::default();
    // Porta Gamma (quinta riga) al centro di «Beta» (quarta), ricarica le voci e rilascia senza altri movimenti.
    let mut drop_after = |reloaded: Vec<TreeItem>| {
        view.update(vcx, |t, cx| t.set_items(items(), cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        log.borrow_mut().clear();
        let y = view.read_with(vcx, |t, _| f32::from(t.bounds.get().origin.y));
        let row = |r: f32| point(px(60.), px(y + super::view::ROW_H * r));
        vcx.simulate_mouse_down(row(4.5), MouseButton::Left, m);
        for r in [4.3, 4., 3.5] {
            vcx.simulate_mouse_move(row(r), Some(MouseButton::Left), m);
        }
        view.update(vcx, |t, cx| t.set_items(reloaded, cx));
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        vcx.simulate_mouse_up(row(3.5), MouseButton::Left, m);
        vcx.run_until_parked();
        log.borrow().iter().filter_map(|e| match e { TreeEvent::Move { ids, into, .. } => Some((ids.clone(), into.clone())), _ => None }).collect::<Vec<_>>()
    };
    assert_eq!(drop_after(items()), [(ids(&["C"]), Some("B".into()))], "voci identiche");
    let counted = items().into_iter().map(|t| t.badge("3")).collect();
    assert_eq!(drop_after(counted), [(ids(&["C"]), Some("B".into()))], "cambia solo il segno a destra");
    let mut turned = items();
    turned.swap(3, 5);
    assert_eq!(drop_after(turned), [], "ordine diverso: gli indici non valgono più");
    let refusing = items().into_iter().map(|t| t.droppable(false)).collect();
    assert_eq!(drop_after(refusing), [], "«Beta» non accetta più");
}

#[gpui_kit::test]
fn reveal_opens_a_closed_section(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, _) = events(cx);
    vcx.update(|_, cx| {
        view.update(cx, |t, cx| {
            t.set_sections(vec![TreeSection::new("s0", "S0", "A"), TreeSection::new("s1", "S1", "C")], cx);
            t.toggle_section(0, cx);
            t.reveal("a2", cx);
            assert_eq!(t.selected_ids(), ids(&["a2"]));
        });
    });
}

/// Porta `item` sulla riga `row` al 50% della sua altezza (dentro, per una cartella; dopo, per una foglia).
fn hold_over(view: &gpui_kit::Entity<TreeView>, vcx: &mut gpui_kit::VisualTestContext, item: &str, row: usize) {
    let b = gpui_kit::Bounds::new(point(px(0.), px(0.)), size(px(300.), px(600.)));
    vcx.update(|_, cx| view.update(cx, |t, cx| t.drag_over(item, point(px(20.), px(28. * (row as f32 + 0.6))), b, cx)));
}

#[gpui_kit::test]
fn a_target_hidden_during_a_drag_receives_nothing(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, log) = events(cx);
    vcx.update(|_, cx| view.update(cx, |t, cx| t.set_items(tree().into_iter().map(|i| i.draggable(true)).collect(), cx)));
    hold_over(&view, vcx, "C", 1);
    vcx.update(|_, cx| view.update(cx, |t, cx| {
        assert_eq!(t.drop, Some(Drop::After(1)));
        // La ricerca dell'app nasconde «Uno» col trascinamento in corso.
        t.set_filter("gamma", cx);
        t.drop_now("C", cx);
    }));
    assert!(!log.borrow().iter().any(|e| matches!(e, TreeEvent::Move { .. })), "{:?}", log.borrow());
}

/// Un evento del mouse fra i dati nuovi e il disegno successivo (fuori dai test GPUI non ridisegna prima dell'evento).
#[gpui_kit::test]
fn a_click_before_the_redraw_acts_on_the_row_that_was_drawn(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::{MouseButton, MouseDownEvent, PlatformInput};
    let (view, vcx, log) = events(cx);
    vcx.simulate_resize(size(px(300.), px(300.)));
    vcx.run_until_parked();
    // Quinta riga: C («Gamma»).
    let mut click = |items: Vec<TreeItem>| {
        vcx.update(|_, cx| view.update(cx, |t, cx| t.set_items(tree(), cx)));
        vcx.run_until_parked();
        log.borrow_mut().clear();
        vcx.update(|w, cx| {
            let y = f32::from(view.read(cx).bounds.get().top()) + 28. * 4.5;
            view.update(cx, |t, cx| t.set_items(items, cx));
            let down = MouseDownEvent { button: MouseButton::Right, position: point(px(60.), px(y)), modifiers: Default::default(), click_count: 1, first_mouse: false };
            w.dispatch_event(PlatformInput::MouseDown(down), cx);
        });
        log.borrow().iter().filter_map(|e| if let TreeEvent::Context { id, .. } = e { Some(id.to_string()) } else { None }).collect::<Vec<_>>()
    };
    assert_eq!(click(tree()), ["C"]);
    let mut more = tree();
    more.insert(0, TreeItem::new("N", "Nuova"));
    assert_eq!(click(more), ["C"], "la voce vista, non quella ora allo stesso indice");
    assert!(click(vec![TreeItem::new("A", "Alfa")]).is_empty(), "la voce non c'è più");
}

#[gpui_kit::test]
fn reloading_the_items_keeps_the_shift_anchor(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, _) = events(cx);
    vcx.update(|_, cx| {
        view.update(cx, |t, cx| {
            // Righe: A, a1, a2, B, C. Clic su B, poi Maiusc+clic su a1: l'àncora resta B.
            let shift = Modifiers { shift: true, ..Default::default() };
            t.select_row(3, Modifiers::default(), cx);
            t.select_row(1, shift, cx);
            let mut more = tree();
            more.insert(0, TreeItem::new("N", "Nuova"));
            t.set_items(more, cx);
            // Righe: N, A, a1, a2, B, C.
            t.select_row(5, shift, cx);
            assert_eq!(t.selected_ids(), ids(&["B", "C"]));
        });
    });
}
