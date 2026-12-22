//! P-13e: la bacheca emette un solo evento con origine e destinazione, da tastiera e da trascinamento.
use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px};

use super::{Board, BoardCard, BoardColumn, BoardMove, BoardPos, Dir, card_border, key_target, target_slot, visible};

fn pos(col: usize, idx: usize) -> BoardPos {
    BoardPos { col, idx }
}

#[test]
fn keys_slots_and_visible_range() {
    let lens = [3, 1, 0];
    assert_eq!(key_target(pos(0, 1), Dir::Up, &lens), Some(pos(0, 0)));
    assert_eq!(key_target(pos(0, 0), Dir::Up, &lens), None);
    assert_eq!(key_target(pos(0, 2), Dir::Down, &lens), None);
    assert_eq!(key_target(pos(0, 2), Dir::Right, &lens), Some(pos(1, 1)));
    assert_eq!(key_target(pos(1, 0), Dir::Right, &lens), Some(pos(2, 0)));
    assert_eq!(key_target(pos(2, 0), Dir::Right, &lens), None);
    assert_eq!(key_target(pos(0, 0), Dir::Left, &lens), None);
    // Altra colonna: si può lasciare in fondo; la stessa no (la carta presa non conta).
    assert_eq!(target_slot(500., 40., 3, false), 3);
    assert_eq!(target_slot(500., 40., 3, true), 2);
    assert_eq!(visible(0., 100., 40., 500, 2), 0..5);
    assert_eq!(visible(4000., 100., 40., 500, 2), 98..105);
    assert_eq!(visible(0., 100., 40., 2, 2), 0..2);
}

type Log = Rc<RefCell<Vec<BoardMove>>>;

/// Con `strict` la colonna «doing» rifiuta ogni carta (nessuna azione per quel passaggio).
struct Harness(Log, bool);

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (log, strict) = (self.0.clone(), self.1);
        let col = |k: &'static str, cards: &[&'static str]| BoardColumn::new(k, k).cards(cards.iter().map(|c| BoardCard::new(*c, *c, *c)));
        div().w(px(700.)).h(px(400.)).child(
            Board::new("b")
                .column_width(px(200.))
                .card_height(px(40.))
                .columns([col("todo", &["a", "b", "c"]), col("doing", &["d"]), col("done", &[])])
                .on_move(move |m, _, _| log.borrow_mut().push(m.clone()))
                .when(strict, |b| b.accepts(|_, _, col| col != 1)),
        )
    }
}

fn setup(cx: &mut TestAppContext) -> (VisualTestContext, Log) {
    setup_with(cx, false)
}

fn setup_with(cx: &mut TestAppContext, strict: bool) -> (VisualTestContext, Log) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let log = Log::default();
    let view = cx.new(|_| Harness(log.clone(), strict));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    (vcx, log)
}

fn mv(card: &str, from: (usize, usize), to: (usize, usize)) -> BoardMove {
    BoardMove { card: card.to_string().into(), from: pos(from.0, from.1), to: pos(to.0, to.1) }
}

#[gpui_kit::test]
fn keyboard_moves_the_focused_card_between_columns(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup(cx);
    vcx.simulate_keystrokes("tab");
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_keystrokes("alt-right");
    assert_eq!(*log.borrow(), [mv("a", (0, 0), (1, 0))]);
    vcx.simulate_keystrokes("alt-down");
    assert_eq!(log.borrow()[1], mv("a", (0, 0), (0, 1)));
    // Al bordo sinistro non succede nulla.
    vcx.simulate_keystrokes("alt-left");
    assert_eq!(log.borrow().len(), 2);
}

#[gpui_kit::test]
fn dragging_a_card_to_another_column_emits_one_event_on_drop(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup(cx);
    let m = Modifiers::default();
    // Colonna 0 a x 0-200, colonna 1 a 212-412; intestazione alta più di una riga di controlli, la prima carta sotto.
    let y0 = f32::from(vcx.update(|_, cx| crate::Kosmos::get(cx).theme.shape.control_h_lg)) + 8. + 20.;
    vcx.simulate_mouse_down(point(px(100.), px(y0)), MouseButton::Left, m);
    for x in [120., 160., 220., 300.] {
        vcx.simulate_mouse_move(point(px(x), px(y0 + 5.)), Some(MouseButton::Left), m);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    assert!(log.borrow().is_empty(), "nessun evento prima del rilascio");
    vcx.simulate_mouse_up(point(px(300.), px(y0 + 5.)), MouseButton::Left, m);
    vcx.run_until_parked();
    assert_eq!(*log.borrow(), [mv("a", (0, 0), (1, 0))]);
}

#[gpui_kit::test]
fn empty_column_shows_a_card_sized_drop_target(cx: &mut TestAppContext) {
    let (mut vcx, _) = setup(cx);
    let slot = vcx.debug_bounds("board-empty").expect("la colonna vuota disegna il suo bersaglio");
    assert_eq!(slot.size.height, px(40.), "alto come una carta");
    assert!(slot.size.width > px(100.));
}

#[gpui_kit::test]
fn card_border_strengthens_on_hover_in_every_preset(cx: &mut TestAppContext) {
    let _ = cx;
    for preset in [crate::presets::athena(), crate::presets::riftgate_mono()] {
        for dark in [true, false] {
            let p = preset.palette(dark);
            let (rest, hover) = (card_border(p, 0.), card_border(p, 1.));
            assert!((rest.a - p.line.a).abs() < 1e-4 && (hover.a - p.line_strong.a).abs() < 1e-4);
            assert!(hover.a > rest.a, "hover più marcato che a riposo");
        }
    }
}

/// Trascina la prima carta di «todo» fino a `x` e la lascia lì.
fn drag_first_card_to(vcx: &mut VisualTestContext, x: f32) {
    let m = Modifiers::default();
    let y0 = f32::from(vcx.update(|_, cx| crate::Kosmos::get(cx).theme.shape.control_h_lg)) + 8. + 20.;
    vcx.simulate_mouse_down(point(px(100.), px(y0)), MouseButton::Left, m);
    for step in [120., 160., x - 40., x] {
        vcx.simulate_mouse_move(point(px(step), px(y0 + 5.)), Some(MouseButton::Left), m);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    vcx.simulate_mouse_up(point(px(x), px(y0 + 5.)), MouseButton::Left, m);
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn a_column_without_an_action_refuses_the_drop(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup_with(cx, true);
    drag_first_card_to(&mut vcx, 300.);
    assert!(log.borrow().is_empty(), "«doing» rifiuta: nessun evento");
    // Passando sopra «doing» per arrivare a «done», che accetta, la carta arriva.
    drag_first_card_to(&mut vcx, 520.);
    assert_eq!(*log.borrow(), [mv("a", (0, 0), (2, 0))]);
}

#[gpui_kit::test]
fn a_column_without_an_action_refuses_the_key_move(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup_with(cx, true);
    vcx.simulate_keystrokes("tab");
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_keystrokes("alt-right");
    assert!(log.borrow().is_empty(), "da tastiera verso «doing»: niente");
    vcx.simulate_keystrokes("alt-down");
    assert_eq!(*log.borrow(), [mv("a", (0, 0), (0, 1))], "nella stessa colonna accetta");
}

#[test]
fn a_shorter_column_still_shows_its_last_cards() {
    // Lo scorrimento è ancora quello della colonna lunga: `gpui` lo riporta nei limiti solo dopo questo disegno.
    assert_eq!(super::visible(5000., 400., 80., 3, 1), 0..3);
    assert_eq!(super::visible(5000., 400., 80., 20, 1), 14..20);
}

/// Bacheca la cui prima colonna cambia mentre si trascina.
struct Live(Log, Rc<RefCell<Vec<&'static str>>>);

impl Render for Live {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.0.clone();
        let col = |k: &'static str, cards: &[&'static str]| BoardColumn::new(k, k).cards(cards.iter().map(|c| BoardCard::new(*c, *c, *c)));
        div().w(px(700.)).h(px(400.)).child(
            Board::new("b")
                .column_width(px(200.))
                .card_height(px(40.))
                .columns([col("todo", &self.1.borrow()), col("doing", &["z"])])
                .on_move(move |m, _, _| log.borrow_mut().push(m.clone())),
        )
    }
}

#[gpui_kit::test]
fn cards_changed_during_a_drag_keep_the_held_card(cx: &mut TestAppContext) {
    let _ = setup(cx);
    let (log, cards) = (Log::default(), Rc::new(RefCell::new(Vec::new())));
    let view = cx.new(|_| Live(log.clone(), cards.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let mut drag = |after: &[&'static str]| {
        *cards.borrow_mut() = vec!["c", "a", "b"];
        log.borrow_mut().clear();
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        let m = Modifiers::default();
        let start = point(px(100.), vcx.update(|_, cx| crate::Kosmos::get(cx).theme.shape.control_h_lg) + px(28.));
        vcx.simulate_mouse_down(start, MouseButton::Left, m);
        for dx in [10., 20.] {
            vcx.simulate_mouse_move(start + point(px(dx), px(0.)), Some(MouseButton::Left), m);
        }
        *cards.borrow_mut() = after.to_vec();
        for x in [230., 260.] {
            vcx.update(|w, _| w.refresh());
            vcx.run_until_parked();
            vcx.simulate_mouse_move(point(px(x), start.y), Some(MouseButton::Left), m);
        }
        vcx.simulate_mouse_up(point(px(260.), start.y), MouseButton::Left, m);
        vcx.run_until_parked();
        log.borrow().clone()
    };
    assert_eq!(drag(&["a", "c"]), [mv("c", (0, 1), (1, 0))], "«c» ora è la seconda");
    assert_eq!(drag(&["a", "b"]), [], "«c» non c'è più");
}
