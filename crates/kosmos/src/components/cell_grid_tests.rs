//! La griglia in una finestra di prova: selezione da tastiera, modifica con testo diverso dal mostrato, conferma, annulla.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Render, Window, div, px};

use super::{CellGrid, GridCell, GridColumn, GridRow};

struct Wrap(Entity<CellGrid>);

impl Render for Wrap {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.)).h(px(320.)).child(self.0.clone())
    }
}

type Log = Rc<RefCell<Vec<(usize, usize, String)>>>;

fn setup(cx: &mut gpui_kit::TestAppContext) -> (Entity<CellGrid>, Log, &mut gpui_kit::VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (v, vcx) = cx.add_window_view(|w, cx| Wrap(cx.new(|cx| CellGrid::new(w, cx))));
    let grid = v.read_with(vcx, |v, _| v.0.clone());
    let log: Log = Rc::default();
    let l = log.clone();
    grid.update(vcx, |g, cx| {
        g.set_columns([GridColumn::new("Nome"), GridColumn::new("Valore").numeric()], cx);
        g.set_rows(
            [
                GridRow::new([GridCell::new("a"), GridCell::new("4,0").edit("=2*2")]).derived(["", "x = 2"]),
                GridRow::new([GridCell::new("b"), GridCell::new("#DIV/0").edit("=1/0").error("denominatore nullo")]),
            ],
            cx,
        );
        g.set_completions(["sqrt", "sin"], cx);
        g.on_commit(move |r, c, t, _, _| l.borrow_mut().push((r, c, t.to_string())));
    });
    let focus = grid.read_with(vcx, |g, _| g.focus_for_test());
    vcx.update(|w, cx| focus.focus(w, cx));
    (grid, log, vcx)
}

#[gpui_kit::test]
fn arrows_move_and_enter_edits_the_formula_not_the_shown_value(cx: &mut gpui_kit::TestAppContext) {
    let (grid, log, vcx) = setup(cx);
    vcx.simulate_keystrokes("right");
    assert_eq!(grid.read_with(vcx, |g, _| g.selected()), (0, 1));
    vcx.simulate_keystrokes("enter");
    assert!(grid.read_with(vcx, |g, _| g.is_editing()));
    vcx.simulate_keystrokes("end 3");
    vcx.simulate_keystrokes("enter");
    assert_eq!(*log.borrow(), [(0, 1, "=2*23".to_owned())], "il campo parte dalla formula");
    assert_eq!(grid.read_with(vcx, |g, _| (g.selected(), g.is_editing())), ((1, 1), false), "Invio conferma e scende");
}

#[gpui_kit::test]
fn escape_cancels_and_unchanged_text_is_not_committed(cx: &mut gpui_kit::TestAppContext) {
    let (grid, log, vcx) = setup(cx);
    vcx.simulate_keystrokes("down right enter x escape");
    assert!(log.borrow().is_empty());
    assert!(!grid.read_with(vcx, |g, _| g.is_editing()));
    vcx.simulate_keystrokes("enter enter");
    assert!(log.borrow().is_empty(), "stesso testo: nessun commit");
}

#[gpui_kit::test]
fn typing_starts_an_edit_and_completion_fills_the_name(cx: &mut gpui_kit::TestAppContext) {
    let (_, log, vcx) = setup(cx);
    vcx.simulate_keystrokes("right = s q");
    vcx.simulate_keystrokes("tab");
    vcx.simulate_keystrokes("enter");
    assert_eq!(*log.borrow(), [(0, 1, "=sqrt".to_owned())], "Tab accetta il suggerimento, Invio conferma");
}

#[gpui_kit::test]
fn the_app_can_give_the_rows_back_inside_on_commit(cx: &mut gpui_kit::TestAppContext) {
    let (grid, log, vcx) = setup(cx);
    let (me, l) = (grid.clone(), log.clone());
    grid.update(vcx, |g, _| {
        g.on_commit(move |r, c, t, _, cx| {
            l.borrow_mut().push((r, c, t.to_string()));
            me.update(cx, |g, cx| g.set_rows([GridRow::new([GridCell::new("n"), GridCell::new(t)]), GridRow::new(["b", "c"])], cx));
        });
    });
    vcx.simulate_keystrokes("right enter end 3 enter");
    vcx.simulate_keystrokes("up delete");
    assert_eq!(*log.borrow(), [(0, 1, "=2*23".to_owned()), (0, 1, String::new())]);
}

#[gpui_kit::test]
fn an_edited_cell_that_disappears_is_not_committed_elsewhere(cx: &mut gpui_kit::TestAppContext) {
    let (grid, log, vcx) = setup(cx);
    vcx.simulate_keystrokes("down enter x");
    grid.update(vcx, |g, cx| g.set_rows([GridRow::new(["a", "b"])], cx));
    vcx.simulate_keystrokes("enter");
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    // Senza più colonne la selezione resta nella griglia.
    grid.update(vcx, |g, cx| {
        g.select(0, 1, cx);
        g.set_columns([GridColumn::new("Nome")], cx);
        assert_eq!(g.selected(), (0, 0));
    });
}
