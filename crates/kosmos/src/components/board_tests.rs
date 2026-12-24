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

/// Bacheca con una colonna di `n` carte a richiesta («0», «1», …), alta circa sei carte.
struct Long(Log, usize);

impl Render for Long {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.0.clone();
        let card = |i: usize| BoardCard::new(i.to_string(), i.to_string(), div());
        div().w(px(700.)).h(px(400.)).child(
            Board::new("b")
                .column_width(px(200.))
                .card_height(px(40.))
                .columns([BoardColumn::new("todo", "todo").lazy_cards(self.1, card), BoardColumn::new("done", "done")])
                .on_move(move |m, _, _| log.borrow_mut().push(m.clone())),
        )
    }
}

fn setup_long(cx: &mut TestAppContext, n: usize) -> (VisualTestContext, Log) {
    let _ = setup(cx);
    let log = Log::default();
    let view = cx.new(|_| Long(log.clone(), n));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    (vcx, log)
}

/// La carta a fuoco: quella che Alt+→ sposta nella colonna vuota.
fn focused(vcx: &mut VisualTestContext, log: &Log) -> Option<usize> {
    log.borrow_mut().clear();
    vcx.simulate_keystrokes("alt-right");
    log.borrow().first().map(|m| m.from.idx)
}

#[gpui_kit::test]
fn arrows_home_and_end_reach_the_cards_out_of_view(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup_long(cx, 100);
    vcx.simulate_keystrokes("tab");
    assert_eq!(focused(&mut vcx, &log), Some(0));
    for i in 1..=30 {
        vcx.simulate_keystrokes("down");
        assert_eq!(focused(&mut vcx, &log), Some(i));
    }
    vcx.simulate_keystrokes("end");
    assert_eq!(focused(&mut vcx, &log), Some(99));
    vcx.simulate_keystrokes("up up");
    assert_eq!(focused(&mut vcx, &log), Some(97));
    vcx.simulate_keystrokes("home");
    assert_eq!(focused(&mut vcx, &log), Some(0));
    // A giro, come in ogni gruppo.
    vcx.simulate_keystrokes("up");
    assert_eq!(focused(&mut vcx, &log), Some(99));
    vcx.simulate_keystrokes("down");
    assert_eq!(focused(&mut vcx, &log), Some(0));
}

#[gpui_kit::test]
fn the_column_scrolls_to_the_card_reached_from_the_keyboard(cx: &mut TestAppContext) {
    let (mut vcx, log) = setup_long(cx, 100);
    // Anche partendo da un clic: il fuoco non è ancora da tastiera.
    let y0 = f32::from(vcx.update(|_, cx| crate::Kosmos::get(cx).theme.shape.control_h_lg)) + 28.;
    vcx.simulate_click(point(px(100.), px(y0)), Modifiers::default());
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_keystrokes("end");
    vcx.run_until_parked();
    // L'ultima carta sta in fondo alla colonna visibile: la si prende col mouse e la si porta nella colonna vuota.
    let m = Modifiers::default();
    vcx.simulate_mouse_down(point(px(100.), px(370.)), MouseButton::Left, m);
    for x in [120., 160., 260., 300.] {
        vcx.simulate_mouse_move(point(px(x), px(370.)), Some(MouseButton::Left), m);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    vcx.simulate_mouse_up(point(px(300.), px(370.)), MouseButton::Left, m);
    assert_eq!(*log.borrow(), [mv("99", (0, 99), (1, 0))]);
}

#[test]
fn the_window_widens_only_around_the_focused_card() {
    use super::focus::{reveal, with_focus};
    assert_eq!(with_focus(10..13, None, 100), [10, 11, 12]);
    assert_eq!(with_focus(10..13, Some(12), 100), [0, 10, 11, 12, 13, 99]);
    assert_eq!(with_focus(10..12, Some(50), 100), [0, 10, 11, 49, 50, 51, 99]);
    assert_eq!(with_focus(0..1, Some(0), 1), [0]);
    // Già in vista: ferma; sotto e sopra: il minimo; più alta della colonna: il suo inizio.
    assert_eq!(reveal(100., 300., 4, 50., 8.), 100.);
    assert_eq!(reveal(0., 300., 9, 50., 8.), 208.);
    assert_eq!(reveal(400., 300., 2, 50., 8.), 100.);
    assert_eq!(reveal(0., 30., 2, 50., 8.), 100.);
}

#[test]
fn the_target_stays_inside_the_columns_of_now() {
    use super::target_now;
    assert_eq!(target_now(pos(0, 0), pos(1, 3), &[2, 1]), Some(pos(1, 1)), "altra colonna: in fondo");
    assert_eq!(target_now(pos(0, 0), pos(0, 3), &[2, 1]), Some(pos(0, 1)), "la stessa: la carta presa non conta");
    assert_eq!(target_now(pos(0, 0), pos(1, 0), &[2, 1]), Some(pos(1, 0)));
    assert_eq!(target_now(pos(0, 0), pos(2, 0), &[2, 1]), None, "la colonna non c'è più");
}

#[gpui_kit::test]
fn cards_removed_under_a_still_pointer_never_leave_the_target_past_the_end(cx: &mut TestAppContext) {
    let _ = setup(cx);
    let (log, cards) = (Log::default(), Rc::new(RefCell::new(vec!["a", "b", "c", "d"])));
    let view = cx.new(|_| Live(log.clone(), cards.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let m = Modifiers::default();
    // «z», nella seconda colonna, portata in fondo alla prima.
    let y0 = f32::from(vcx.update(|_, cx| crate::Kosmos::get(cx).theme.shape.control_h_lg)) + 28.;
    vcx.simulate_mouse_down(point(px(300.), px(y0)), MouseButton::Left, m);
    let end = point(px(100.), px(350.));
    for at in [point(px(280.), px(y0)), point(px(150.), px(300.)), end] {
        vcx.simulate_mouse_move(at, Some(MouseButton::Left), m);
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    // I dati cambiano a puntatore fermo, poi si rilascia.
    *cards.borrow_mut() = vec!["a"];
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_mouse_up(end, MouseButton::Left, m);
    vcx.run_until_parked();
    assert_eq!(*log.borrow(), [mv("z", (1, 0), (0, 1))]);
}

type Data = Rc<RefCell<[Vec<String>; 2]>>;

/// Bacheca a due colonne i cui dati cambiano con [`apply`], come farebbe l'app.
struct Applying(Data, Log);

impl Render for Applying {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (data, log) = (self.0.clone(), self.1.clone());
        let col = |k: &'static str, c: usize| {
            let (data, len) = (data.clone(), self.0.borrow()[c].len());
            BoardColumn::new(k, k).lazy_cards(len, move |i| {
                let key = data.borrow()[c][i].clone();
                let id = key.clone();
                BoardCard::new(key.clone(), key, div().w(px(10.)).h(px(10.)).debug_selector(move || id.clone()))
            })
        };
        div().w(px(700.)).h(px(400.)).child(
            Board::new("b")
                .column_width(px(200.))
                .card_height(px(40.))
                .columns([col("todo", 0), col("done", 1)])
                .on_move(move |m, _, _| log.borrow_mut().push(m.clone())),
        )
    }
}

/// Colonne di 100 carte («a0»…, «b0»…).
fn setup_applying(cx: &mut TestAppContext) -> (VisualTestContext, Data, Log) {
    let _ = setup(cx);
    let cards = |p: &str| (0..100).map(|i| format!("{p}{i}")).collect::<Vec<_>>();
    let (data, log) = (Rc::new(RefCell::new([cards("a"), cards("b")])), Log::default());
    let view = cx.new(|_| Applying(data.clone(), log.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    redraw(&mut vcx);
    (vcx, data, log)
}

fn redraw(vcx: &mut VisualTestContext) {
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

/// Preme `key` sulla carta a fuoco e restituisce la mossa chiesta, senza applicarla.
fn ask(vcx: &mut VisualTestContext, log: &Log, key: &str) -> Option<BoardMove> {
    log.borrow_mut().clear();
    vcx.simulate_keystrokes(key);
    log.borrow().first().cloned()
}

fn apply(vcx: &mut VisualTestContext, data: &Data, m: &BoardMove) {
    let mut d = data.borrow_mut();
    let card = d[m.from.col].remove(m.from.idx);
    d[m.to.col].insert(m.to.idx, card);
    drop(d);
    redraw(vcx);
}

/// La carta è disegnata intera nella parte visibile della colonna (sotto l'intestazione, dentro i 400 px).
fn shown(vcx: &mut VisualTestContext, key: &'static str) -> bool {
    let head = vcx.update(|_, cx| crate::Kosmos::get(cx).theme.shape.control_h_lg);
    vcx.debug_bounds(key).is_some_and(|b| b.top() > head && b.bottom() < px(400.))
}

/// Scorre in fondo la seconda colonna.
fn scroll_second_column_to_the_end(vcx: &mut VisualTestContext) {
    let delta = gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-100_000.)));
    vcx.simulate_event(gpui_kit::ScrollEvent { position: point(px(300.), px(200.)), delta, ..Default::default() });
    redraw(vcx);
}

#[gpui_kit::test]
fn a_card_moved_to_a_column_scrolled_elsewhere_keeps_the_focus(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    scroll_second_column_to_the_end(&mut vcx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    let m = ask(&mut vcx, &log, "alt-right").unwrap();
    assert_eq!(m, mv("a0", (0, 0), (1, 0)));
    apply(&mut vcx, &data, &m);
    assert!(shown(&mut vcx, "a0"), "la colonna d'arrivo scorre fino alla carta");
    // Il fuoco è ancora suo: le frecce partono da lì e Alt+← la riporta indietro.
    vcx.simulate_keystrokes("down down up up");
    let back = ask(&mut vcx, &log, "alt-left");
    assert_eq!(back, Some(mv("a0", (1, 0), (0, 0))));
}

#[gpui_kit::test]
fn a_card_moved_deep_into_a_long_column_keeps_the_focus(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    vcx.simulate_keystrokes("end up up");
    let m = ask(&mut vcx, &log, "alt-right").unwrap();
    assert_eq!(m, mv("a97", (0, 97), (1, 97)));
    // L'app applica più tardi: nel frattempo la bacheca si ridisegna con i dati di prima.
    redraw(&mut vcx);
    apply(&mut vcx, &data, &m);
    assert!(shown(&mut vcx, "a97"));
    assert_eq!(ask(&mut vcx, &log, "alt-left"), Some(mv("a97", (1, 97), (0, 97))));
}

#[gpui_kit::test]
fn a_card_the_app_puts_elsewhere_in_the_column_keeps_the_focus(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    let mut m = ask(&mut vcx, &log, "alt-right").unwrap();
    // Una colonna ordinata dall'app: la carta finisce in fondo, non dove la mossa chiedeva.
    m.to.idx = 100;
    apply(&mut vcx, &data, &m);
    assert!(shown(&mut vcx, "a0"));
    assert_eq!(ask(&mut vcx, &log, "alt-left"), Some(mv("a0", (1, 100), (0, 99))));
}

#[gpui_kit::test]
fn a_move_the_app_ignores_is_forgotten_when_the_focus_goes_on(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    let m = ask(&mut vcx, &log, "alt-right").unwrap();
    redraw(&mut vcx);
    vcx.simulate_keystrokes("down");
    redraw(&mut vcx);
    // I dati cambiano più tardi per altre ragioni: la carta che non è più a fuoco non richiama lo scorrimento.
    scroll_second_column_to_the_end(&mut vcx);
    apply(&mut vcx, &data, &m);
    assert!(!shown(&mut vcx, "a0"));
    assert_eq!(ask(&mut vcx, &log, "alt-right").map(|m| m.card.to_string()), Some("a1".into()));
}

/// Sei colonne da 200 in 700 px, con una carta ciascuna tranne le ultime: le colonne oltre il bordo non si vedono.
struct Wide(Rc<RefCell<[Vec<&'static str>; 6]>>, Log);

impl Render for Wide {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.1.clone();
        let cols = self.0.borrow().clone().into_iter().enumerate().map(|(i, cards)| {
            let card = |c: &'static str| BoardCard::new(c, c, div().w_full().h(px(10.)).debug_selector(move || c.into()));
            BoardColumn::new(i.to_string(), i.to_string()).cards(cards.into_iter().map(card))
        });
        div().w(px(700.)).h(px(400.)).child(Board::new("b").column_width(px(200.)).card_height(px(40.)).columns(cols).on_move(move |m, _, _| log.borrow_mut().push(m.clone())))
    }
}

type WideData = Rc<RefCell<[Vec<&'static str>; 6]>>;

fn setup_wide(cx: &mut TestAppContext, cards: [Vec<&'static str>; 6]) -> (VisualTestContext, WideData, Log) {
    let _ = setup(cx);
    let (data, log) = (Rc::new(RefCell::new(cards)), Log::default());
    let view = cx.new(|_| Wide(data.clone(), log.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    redraw(&mut vcx);
    (vcx, data, log)
}

/// Preme `key` e applica la mossa chiesta.
fn move_focused(vcx: &mut VisualTestContext, data: &WideData, log: &Log, key: &str) {
    let m = ask(vcx, log, key).expect("una mossa");
    let mut d = data.borrow_mut();
    let card = d[m.from.col].remove(m.from.idx);
    d[m.to.col].insert(m.to.idx, card);
    drop(d);
    redraw(vcx);
}

fn left_of(vcx: &mut VisualTestContext, key: &'static str) -> f32 {
    f32::from(vcx.debug_bounds(key).expect("carta disegnata").left())
}

/// La carta è intera dentro i 700 px della bacheca.
fn across(vcx: &mut VisualTestContext, key: &'static str) -> bool {
    let b = vcx.debug_bounds(key).expect("carta disegnata");
    b.left() > px(0.) && b.right() < px(700.)
}

fn scroll_board(vcx: &mut VisualTestContext, dx: f32) {
    let delta = gpui_kit::ScrollDelta::Pixels(point(px(dx), px(0.)));
    vcx.simulate_event(gpui_kit::ScrollEvent { position: point(px(300.), px(200.)), delta, ..Default::default() });
    redraw(vcx);
}

fn one_card() -> [Vec<&'static str>; 6] {
    [vec!["a"], vec![], vec![], vec![], vec![], vec![]]
}

#[gpui_kit::test]
fn a_card_moved_past_the_side_edges_stays_in_sight(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_wide(cx, one_card());
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    for _ in 0..5 {
        move_focused(&mut vcx, &data, &log, "alt-right");
        assert!(across(&mut vcx, "a"), "a destra");
    }
    for _ in 0..5 {
        move_focused(&mut vcx, &data, &log, "alt-left");
        assert!(across(&mut vcx, "a"), "a sinistra");
    }
}

#[gpui_kit::test]
fn the_board_scrolls_sideways_to_the_column_reached_from_the_keyboard(cx: &mut TestAppContext) {
    let (mut vcx, _, _) = setup_wide(cx, [vec!["a"], vec!["b"], vec!["c"], vec!["d"], vec!["e"], vec!["f"]]);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    let start = left_of(&mut vcx, "a");
    // Le colonne già in vista non spostano la bacheca.
    for key in ["b", "c"] {
        vcx.simulate_keystrokes("tab");
        redraw(&mut vcx);
        assert!(across(&mut vcx, key));
        assert_eq!(left_of(&mut vcx, "a"), start);
    }
    for key in ["d", "e", "f"] {
        vcx.simulate_keystrokes("tab");
        redraw(&mut vcx);
        assert!(across(&mut vcx, key), "{key} a destra");
    }
    for key in ["e", "d", "c", "b", "a"] {
        vcx.simulate_keystrokes("shift-tab");
        redraw(&mut vcx);
        assert!(across(&mut vcx, key), "{key} a sinistra");
    }
    assert_eq!(left_of(&mut vcx, "a"), start);
}

#[gpui_kit::test]
fn an_ignored_move_and_app_updates_leave_the_side_scroll_alone(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_wide(cx, one_card());
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    // Scorrimento col mouse fino in fondo: la carta a fuoco esce di vista e ci resta.
    scroll_board(&mut vcx, -10_000.);
    let away = left_of(&mut vcx, "a");
    assert!(away < 0.);
    assert!(ask(&mut vcx, &log, "alt-right").is_some());
    redraw(&mut vcx);
    assert_eq!(left_of(&mut vcx, "a"), away, "mossa ignorata dall'app");
    data.borrow_mut()[5].push("z");
    redraw(&mut vcx);
    assert_eq!(left_of(&mut vcx, "a"), away, "aggiornamento dell'app");
}

fn insert_first(data: &Data, col: usize, n: usize) {
    data.borrow_mut()[col].splice(0..0, (0..n).map(|i| format!("n{i}")));
}

#[gpui_kit::test]
fn cards_added_above_never_take_the_focus_away(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    // Venti carte nuove in testa: quella a fuoco finisce fuori vista, ma il fuoco è ancora suo e nessuno scorre.
    insert_first(&data, 0, 20);
    redraw(&mut vcx);
    redraw(&mut vcx);
    assert!(shown(&mut vcx, "n0"), "un aggiornamento dell'app non scorre la colonna");
    assert_eq!(ask(&mut vcx, &log, "alt-right").map(|m| (m.card.to_string(), m.from)), Some(("a0".into(), pos(0, 20))));
}

#[gpui_kit::test]
fn a_card_added_above_does_not_scroll_the_column(cx: &mut TestAppContext) {
    let (mut vcx, data, _) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    let delta = gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-1000.)));
    vcx.simulate_event(gpui_kit::ScrollEvent { position: point(px(100.), px(200.)), delta, ..Default::default() });
    redraw(&mut vcx);
    assert!(!shown(&mut vcx, "a0"));
    insert_first(&data, 0, 1);
    redraw(&mut vcx);
    redraw(&mut vcx);
    assert!(!shown(&mut vcx, "a0"), "la colonna resta dov'era");
}

#[gpui_kit::test]
fn removing_the_focused_card_leaves_the_focus_to_its_neighbour(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    vcx.simulate_keystrokes("down down");
    redraw(&mut vcx);
    data.borrow_mut()[0].remove(2);
    redraw(&mut vcx);
    redraw(&mut vcx);
    assert_eq!(ask(&mut vcx, &log, "alt-right").map(|m| m.card.to_string()), Some("a3".into()));
}

/// L'app sposta la carta da un posto a un altro, senza che la tastiera l'abbia chiesto.
fn app_moves(vcx: &mut VisualTestContext, data: &Data, from: (usize, usize), to: (usize, usize)) {
    apply(vcx, data, &mv("", from, to));
    redraw(vcx);
}

#[gpui_kit::test]
fn a_card_the_app_takes_to_another_column_keeps_the_focus(cx: &mut TestAppContext) {
    // Arrivo in vista, poi oltre il bordo della colonna.
    for to in [1, 50] {
        let (mut vcx, data, log) = setup_applying(cx);
        vcx.simulate_keystrokes("tab");
        redraw(&mut vcx);
        app_moves(&mut vcx, &data, (0, 0), (1, to));
        assert_eq!(ask(&mut vcx, &log, "alt-left"), Some(mv("a0", (1, to), (0, to))));
    }
}

#[gpui_kit::test]
fn a_card_the_app_takes_to_an_earlier_column_keeps_the_focus(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab tab");
    redraw(&mut vcx);
    app_moves(&mut vcx, &data, (1, 0), (0, 50));
    assert_eq!(ask(&mut vcx, &log, "alt-right"), Some(mv("b0", (0, 50), (1, 50))));
}

#[gpui_kit::test]
fn a_card_taken_elsewhere_by_the_app_does_not_scroll_the_column(cx: &mut TestAppContext) {
    let (mut vcx, data, _) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    app_moves(&mut vcx, &data, (0, 0), (1, 50));
    assert!(!shown(&mut vcx, "a0"), "un aggiornamento dell'app non scorre la colonna");
}

#[gpui_kit::test]
fn a_card_removed_after_the_app_moved_it_leaves_the_focus_in_its_new_column(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_applying(cx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    app_moves(&mut vcx, &data, (0, 0), (1, 1));
    data.borrow_mut()[1].remove(1);
    redraw(&mut vcx);
    redraw(&mut vcx);
    assert_eq!(ask(&mut vcx, &log, "alt-left"), Some(mv("b1", (1, 1), (0, 1))));
}

/// Una carta sola nella prima colonna (finché `0` è vero) e 10 000 a richiesta nella seconda; `1` conta quelle costruite.
struct Counting(Rc<std::cell::Cell<bool>>, Rc<std::cell::Cell<usize>>);

impl Render for Counting {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let built = self.1.clone();
        let many = BoardColumn::new("done", "done").lazy_cards(10_000, move |i| {
            built.set(built.get() + 1);
            BoardCard::new(i.to_string(), i.to_string(), div())
        });
        let one = self.0.get().then(|| BoardCard::new("a", "a", div()));
        div().w(px(700.)).h(px(400.)).child(Board::new("b").column_width(px(200.)).card_height(px(40.)).columns([BoardColumn::new("todo", "todo").cards(one), many]))
    }
}

#[gpui_kit::test]
fn a_focused_card_that_is_gone_is_not_searched_for_at_every_frame(cx: &mut TestAppContext) {
    let _ = setup(cx);
    let (here, built) = (Rc::new(std::cell::Cell::new(true)), Rc::new(std::cell::Cell::new(0)));
    let view = cx.new(|_| Counting(here.clone(), built.clone()));
    let window = cx.add_window(|w, cx| gpui_kit::base::Root::new(view.clone(), w, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    redraw(&mut vcx);
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    here.set(false);
    redraw(&mut vcx);
    built.set(0);
    redraw(&mut vcx);
    assert!(built.get() < 100, "{} carte costruite in un fotogramma", built.get());
}

#[gpui_kit::test]
fn the_only_card_of_a_column_taken_away_by_the_app_keeps_the_focus(cx: &mut TestAppContext) {
    let (mut vcx, data, log) = setup_wide(cx, one_card());
    vcx.simulate_keystrokes("tab");
    redraw(&mut vcx);
    data.borrow_mut()[0].clear();
    data.borrow_mut()[2].push("a");
    redraw(&mut vcx);
    assert_eq!(ask(&mut vcx, &log, "alt-left"), Some(mv("a", (2, 0), (1, 0))));
}
