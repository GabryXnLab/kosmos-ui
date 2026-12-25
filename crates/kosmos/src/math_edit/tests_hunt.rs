//! Prove della caccia avversaria: confini di grafemi, annidamento, forme storte, LaTeX e testo con controlli.

use super::tests_support::*;
use super::tree::{MAX_DEPTH, depth};
use super::*;

fn key(d: &mut Doc, keys: &str) {
    for c in keys.chars() {
        d.type_char(c, &[]);
    }
}

fn shape(kind: ShapeKind, slots: &[&str]) -> Node {
    Node::Shape(Shape { kind, slots: slots.iter().map(|s| Row::text(s)).collect() })
}

/// `n` radici una dentro l'altra, costruite senza ricorsione.
fn nested(n: usize) -> Row {
    let mut row = Row::text("x");
    for _ in 0..n {
        row = Row(vec![Node::Shape(Shape { kind: ShapeKind::Root { indexed: false }, slots: vec![row] })]);
    }
    row
}

#[test]
fn selection_leaving_a_slot_keeps_the_whole_shape() {
    let mut d = doc("yfrac(a▮|b)");
    d.move_cursor(Motion::Left, true);
    d.move_cursor(Motion::Left, true);
    assert_eq!(d.selection().map(|r| r.0.len()), Some(1), "{}", d.debug_string());
    assert!(d.debug_string().starts_with("y▮⟦frac("), "{}", d.debug_string());
    d.move_cursor(Motion::Left, true);
    assert_eq!(d.selection().map(|r| r.0.len()), Some(2), "{}", d.debug_string());
}

#[test]
fn down_in_an_incomplete_grid_never_leaves_the_tree() {
    let grid = shape(ShapeKind::Grid { cols: 2 }, &["a", "b", "c"]);
    let mut d = Doc::from_row(Row(vec![grid]));
    d.set_cursor(Cursor { path: vec![(0, 1)], index: 0 });
    d.move_cursor(Motion::Down, false);
    assert!(d.row().at(&d.cursor().path).is_some(), "{:?}", d.cursor());
    assert!(!d.debug_string().is_empty());
}

#[test]
fn malformed_shapes_are_repaired_on_the_way_in() {
    let frac = shape(ShapeKind::Frac, &["1"]);
    let root = shape(ShapeKind::Root { indexed: true }, &[]);
    let sup = shape(ShapeKind::Sup, &["a", "b"]);
    let d = Doc::from_row(Row(vec![frac, root, sup]));
    assert_eq!(d.debug_string(), "frac(1|)root[]()^(ab)▮");
    let mut d = Doc::from_row(Row::default());
    d.replace_selection(Row(vec![shape(ShapeKind::Frac, &[])]));
    assert_eq!(d.debug_string(), "frac(|)▮");
}

#[test]
fn a_grapheme_is_one_step_and_one_deletion() {
    for g in ["e\u{301}", "x\u{20d7}", "👨\u{200d}👩\u{200d}👧", "👍\u{1f3fd}", "🇮🇹"] {
        let n = g.chars().count();
        let mut d = Doc::from_row(Row::text(&format!("a{g}b")));
        d.move_cursor(Motion::Left, false);
        d.move_cursor(Motion::Left, false);
        assert_eq!(d.cursor().index, 1, "{g:?} a sinistra");
        d.move_cursor(Motion::Right, false);
        assert_eq!(d.cursor().index, 1 + n, "{g:?} a destra");
        d.set_cursor(Cursor { path: vec![], index: 2 });
        assert_eq!(d.cursor().index, 1, "{g:?}: il cursore non sta a metà");
        d.delete();
        assert_eq!(d.row(), &Row::text("ab"), "{g:?} Canc");
        d.undo();
        d.set_cursor(Cursor { path: vec![], index: 1 + n });
        d.backspace();
        assert_eq!(d.row(), &Row::text("ab"), "{g:?} Backspace");
    }
    // Due bandiere restano due.
    let mut d = Doc::from_row(Row::text("🇮🇹🇫🇷"));
    d.backspace();
    assert_eq!(d.row(), &Row::text("🇮🇹"));
}

#[test]
fn the_left_term_keeps_a_combining_accent() {
    let mut d = Doc::from_row(Row::text("1+e\u{301}"));
    key(&mut d, "/");
    assert_eq!(d.debug_string(), "1+frac(e\u{301}|▮)");
}

#[test]
fn typing_cannot_nest_past_the_limit() {
    let mut d = Doc::from_row(Row::default());
    key(&mut d, &"^".repeat(MAX_DEPTH + 10));
    assert_eq!(d.cursor().path.len(), MAX_DEPTH);
    assert_eq!(depth(&d.row().0), MAX_DEPTH);
    assert!(to_latex(d.row()).starts_with("{}^{"));
    assert!(layout(d.row(), 16., &Mono).size().0 > 0.);
    // Anche avvolgendo ciò che c'è già: la frazione non si apre e non perde nulla.
    d.select_all();
    let before = d.row().clone();
    key(&mut d, "/");
    assert_eq!(d.row(), &before);
    // Una parola automatica al limite resta testo.
    let mut d = Doc::from_row(Row::default());
    key(&mut d, &"^".repeat(MAX_DEPTH));
    for c in "sqrt".chars() {
        d.type_char(c, &auto());
    }
    assert_eq!(depth(&d.row().0), MAX_DEPTH);
    assert!(d.debug_string().contains("sqrt▮"));
}

#[test]
fn a_very_deep_row_from_outside_is_flattened_not_overflowed() {
    let d = Doc::from_row(nested(50_000));
    assert_eq!(depth(&d.row().0), MAX_DEPTH);
    assert!(to_latex(d.row()).contains('x'), "il testo più in fondo resta");
    let mut d = doc("frac(▮|)");
    d.replace_selection(nested(50_000));
    assert_eq!(depth(&d.row().0), MAX_DEPTH);
}

#[test]
fn latex_of_a_very_deep_row_stops_recursing() {
    let row = nested(20_000);
    let tex = to_latex(&row);
    assert!(tex.starts_with(r"\sqrt{") && tex.contains('x'));
    // Il rilascio di un albero così è ricorsivo di suo: la prova non lo fa.
    std::mem::forget(row);
}

#[test]
fn latex_of_hostile_characters_stays_well_formed() {
    assert_eq!(to_latex(&Row::text(r"a\b")), r"a\backslash b");
    assert_eq!(to_latex(&Row::text("a~b")), r"a\sim b");
    let x = |k: ShapeKind, s: &str| shape(k, &[s]);
    let mut row = Row::text("x");
    row.0.extend([x(ShapeKind::Sup, "a"), x(ShapeKind::Sub, "b"), x(ShapeKind::Sup, "c")]);
    assert_eq!(to_latex(&row), "x^{a}_{b}{}^{c}");
    let idx = shape(ShapeKind::Root { indexed: true }, &["a]", "x"]);
    assert_eq!(to_latex(&Row(vec![idx])), r"\sqrt[{a]}]{x}");
}

#[test]
fn control_characters_never_reach_the_document() {
    let p = PlainSyntax;
    assert_eq!(p.to_text(&p.from_text("1\n2\t3\r")), "123");
    assert_eq!(Doc::from_row(Row::text("a\nb")).row(), &Row::text("ab"));
    let mut d = Doc::from_row(Row::default());
    d.insert(Insert::Text("a\r\nb".into()));
    d.replace_selection(Row::text("\n"));
    assert_eq!(d.row(), &Row::text("ab"));
    // Ciò che non è controllo passa intatto, grafemi compresi.
    let t = "e\u{301}+👨\u{200d}👩";
    assert_eq!(p.to_text(&p.from_text(t)), t);
}
