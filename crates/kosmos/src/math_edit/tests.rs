//! Prove di accettazione di T-11 senza finestra: digitazione, movimento, cancellazione, annulla, LaTeX.

use super::tests_support::*;
use super::*;

fn dbg(keys: &str) -> String {
    typed(keys).debug_string()
}

fn key(d: &mut Doc, keys: &str) {
    let auto = auto();
    for c in keys.chars() {
        d.type_char(c, &auto);
    }
}

#[test]
fn slash_wraps_the_left_term() {
    assert_eq!(dbg("1/2"), "frac(1|2▮)");
    assert_eq!(dbg("x+1/2"), "x+frac(1|2▮)");
    assert_eq!(dbg("(x+1)/2"), "frac(x+1|2▮)");
    let mut d = typed("2x^2");
    d.move_cursor(Motion::Right, false);
    key(&mut d, "/3");
    assert_eq!(d.debug_string(), "frac(2x^(2)|3▮)");
}

#[test]
fn scripts() {
    assert_eq!(dbg("x^2"), "x^(2▮)");
    assert_eq!(dbg("x_1"), "x_(1▮)");
    let mut d = typed("x^2");
    d.move_cursor(Motion::Right, false);
    assert_eq!(d.debug_string(), "x^(2)▮");
}

#[test]
fn auto_commands() {
    assert_eq!(dbg("sqrt"), "root(▮)");
    let mut d = typed("sqrtx");
    d.move_cursor(Motion::Right, false);
    assert_eq!(d.debug_string(), "root(x)▮");
    assert_eq!(dbg("pi"), "π▮");
    assert_eq!(dbg("sin"), "sin▮");
    assert_eq!(dbg("xpi"), "xpi▮", "la parola deve essere intera");
}

#[test]
fn fences_close_and_operators_are_typographic() {
    assert_eq!(dbg("(x"), "fence((x▮))");
    assert_eq!(dbg("(x)"), "fence((x))▮");
    assert_eq!(dbg("[a]"), "fence([a])▮");
    assert_eq!(dbg("|a|"), "fence(|a|)▮");
    assert_eq!(dbg("a*b-c"), "a·b−c▮");
    assert_eq!(dbg(")"), ")▮", "una chiusura senza apertura è un carattere");
}

#[test]
fn slash_on_selection() {
    let mut d = typed("x+1");
    d.select_all();
    assert_eq!(d.debug_string(), "⟦x+1⟧▮");
    assert_eq!(d.selection(), Some(Row::text("x+1")));
    key(&mut d, "/");
    assert_eq!(d.debug_string(), "frac(x+1|▮)");
}

#[test]
fn backspace_rules() {
    let mut d = doc("frac(▮|)");
    d.backspace();
    assert_eq!(d.debug_string(), "▮");
    let mut d = doc("frac(1|▮2)");
    d.backspace();
    assert_eq!(d.debug_string(), "1▮2");
    let mut d = doc("frac(1|2)▮");
    d.backspace();
    assert_eq!(d.debug_string(), "frac(1|2▮)");
    let mut d = doc("a frac(|)▮");
    d.backspace();
    assert_eq!(d.debug_string(), "a ▮", "una sagoma vuota sparisce");
    let mut d = doc("frac(▮1|2)");
    d.backspace();
    assert_eq!(d.debug_string(), "▮12");
    let mut d = doc("frac(1▮|2)");
    d.delete();
    assert_eq!(d.debug_string(), "1▮2");
}

#[test]
fn motion() {
    let mut d = doc("frac(1▮|2)");
    d.move_cursor(Motion::Down, false);
    assert_eq!(d.debug_string(), "frac(1|2▮)");
    d.move_cursor(Motion::Up, false);
    assert_eq!(d.debug_string(), "frac(1▮|2)");
    let mut d = doc("frac(▮1|2)");
    d.move_cursor(Motion::Left, false);
    assert_eq!(d.debug_string(), "▮frac(1|2)");
    d.move_cursor(Motion::Right, false);
    d.move_cursor(Motion::Right, false);
    d.move_cursor(Motion::Right, false);
    assert_eq!(d.debug_string(), "frac(1|▮2)");
    let mut d = doc("▮x^(2)");
    for want in ["x▮^(2)", "x^(▮2)", "x^(2▮)", "x^(2)▮"] {
        d.move_cursor(Motion::Right, false);
        assert_eq!(d.debug_string(), want);
    }
    let mut d = doc("x^(2▮)");
    d.move_cursor(Motion::Down, false);
    assert_eq!(d.debug_string(), "x^(2)▮", "giù esce da un apice");
    let mut d = doc("x_(1▮)");
    d.move_cursor(Motion::Up, false);
    assert_eq!(d.debug_string(), "x_(1)▮", "su esce da un pedice");
    let mut d = doc("grid2(a▮|b|c|d)");
    d.move_cursor(Motion::Down, false);
    assert_eq!(d.debug_string(), "grid2(a|b|c▮|d)");
    d.move_cursor(Motion::Right, false);
    d.move_cursor(Motion::Up, false);
    assert_eq!(d.debug_string(), "grid2(a|▮b|c|d)");
    let mut d = doc("frac(1|23▮)");
    d.move_cursor(Motion::Home, false);
    assert_eq!(d.debug_string(), "frac(1|▮23)");
}

#[test]
fn next_slot_visits_big_operator_in_order() {
    let mut d = doc("big∫(▮|||)");
    for want in ["big∫(|▮||)", "big∫(||▮|)", "big∫(|||▮)", "big∫(|||)▮"] {
        d.move_cursor(Motion::NextSlot, false);
        assert_eq!(d.debug_string(), want);
    }
    d.move_cursor(Motion::PrevSlot, false);
    assert_eq!(d.debug_string(), "big∫(|||▮)", "dalla riga radice rientra nell'ultima casella della sagoma precedente");
}

#[test]
fn insert_shape_for_every_kind() {
    let kinds = [
        (ShapeKind::Frac, "frac(▮|)"),
        (ShapeKind::Root { indexed: false }, "root(▮)"),
        (ShapeKind::Root { indexed: true }, "root[▮]("),
        (ShapeKind::Sup, "^(▮)"),
        (ShapeKind::Sub, "_(▮)"),
        (ShapeKind::Fence { open: '(', close: ')' }, "fence((▮))"),
        (ShapeKind::Grid { cols: 2 }, "grid2(▮|||)"),
        (ShapeKind::Big { glyph: '∫', binder: true, differential: true }, "big∫(▮|||)"),
        (ShapeKind::Big { glyph: 'Σ', binder: false, differential: false }, "bigΣ(▮||)"),
        (ShapeKind::Under { label: "lim".into() }, "under lim(▮|)"),
    ];
    for (kind, want) in kinds {
        let mut d = Doc::from_row(Row::default());
        d.insert(Insert::Shape { kind: kind.clone(), wrap: Wrap::None });
        let got = d.debug_string();
        assert!(got.starts_with(want.trim_end_matches('(')) || got == want, "{kind:?}: {got} vs {want}");
        if let Some(Node::Shape(sh)) = d.row().0.first() {
            assert_eq!(sh.slots.len(), kind.slot_count(), "{kind:?}");
        }
        assert_eq!(d.row().0.len(), 1);
        // con la selezione: finisce nella casella di contenuto
        let mut d = typed("ab");
        d.select_all();
        d.insert(Insert::Shape { kind: kind.clone(), wrap: Wrap::Selection });
        let Some(Node::Shape(sh)) = d.row().0.first() else { panic!("{kind:?}") };
        assert_eq!(sh.slots[kind.content_slot()], Row::text("ab"), "{kind:?}");
        assert_eq!(d.row().0.len(), 1, "{kind:?}");
    }
    let mut d = Doc::from_row(Row::default());
    d.insert(Insert::Shape { kind: ShapeKind::Root { indexed: true }, wrap: Wrap::None });
    assert_eq!(d.debug_string(), "root[▮]()");
    let mut d = typed("ab");
    d.select_all();
    d.insert(Insert::Shape { kind: ShapeKind::Root { indexed: true }, wrap: Wrap::Selection });
    assert_eq!(d.debug_string(), "root[▮](ab)");
    let mut d = typed("ab");
    d.select_all();
    d.insert(Insert::Shape { kind: ShapeKind::Root { indexed: false }, wrap: Wrap::Selection });
    assert_eq!(d.debug_string(), "root(ab▮)", "senza caselle vuote il cursore va in fondo al contenuto");
}

#[test]
fn undo_redo_roundtrip() {
    let auto = auto();
    let mut d = Doc::from_row(Row::default());
    let mut forms = vec![d.debug_string()];
    for c in "x+1/2".chars() {
        d.type_char(c, &auto);
        forms.push(d.debug_string());
    }
    let last = d.debug_string();
    let mut back = vec![];
    while d.undo() {
        back.push(d.debug_string());
    }
    assert_eq!(d.debug_string(), "▮");
    assert_eq!(back, ["x+frac(1|▮)", "x+1▮", "▮"]);
    while d.redo() {}
    assert_eq!(d.debug_string(), last);
    assert!(!d.redo());
    // una digitazione dopo l'annulla cancella il ripeti
    d.undo();
    key(&mut d, "9");
    assert!(!d.redo());
}

#[test]
fn undo_has_a_limit() {
    let mut d = Doc::from_row(Row::default());
    for _ in 0..300 {
        d.insert(Insert::Text("a".into()));
    }
    let mut n = 0;
    while d.undo() {
        n += 1;
    }
    assert_eq!(n, 200);
}

#[test]
fn selection_widens_to_the_whole_shape() {
    let mut d = doc("frac(a▮b|c)x");
    d.move_cursor(Motion::Left, true);
    assert_eq!(d.debug_string(), "frac(⟦a⟧▮b|c)x".replace("⟦a⟧▮", "▮⟦a⟧"));
    let mut d = doc("frac(a▮b|c)x");
    d.move_cursor(Motion::Down, true);
    assert!(d.debug_string().starts_with("▮⟦frac(") || d.debug_string().starts_with("⟦frac("), "{}", d.debug_string());
    assert_eq!(d.selection().map(|r| r.0.len()), Some(1));
    // sostituire la selezione
    d.replace_selection(Row::text("Z"));
    assert_eq!(d.debug_string(), "Z▮x");
}

fn frac(a: &str, b: &str) -> Row {
    Row(vec![Node::Shape(Shape { kind: ShapeKind::Frac, slots: vec![Row::text(a), Row::text(b)] })])
}

fn shape(kind: ShapeKind, slots: &[&str]) -> Node {
    Node::Shape(Shape { kind, slots: slots.iter().map(|s| Row::text(s)).collect() })
}

#[test]
fn latex_forms() {
    assert_eq!(to_latex(&frac("1", "2")), r"\frac{1}{2}");
    assert_eq!(to_latex(&Row(vec![shape(ShapeKind::Root { indexed: false }, &["x"])])), r"\sqrt{x}");
    assert_eq!(to_latex(&Row(vec![shape(ShapeKind::Root { indexed: true }, &["3", "x"])])), r"\sqrt[3]{x}");
    let mut x2 = Row::text("x");
    x2.0.push(shape(ShapeKind::Sup, &["2"]));
    assert_eq!(to_latex(&x2), "x^{2}");
    let mut x1 = Row::text("x");
    x1.0.push(shape(ShapeKind::Sub, &["1"]));
    assert_eq!(to_latex(&x1), "x_{1}");
    let int = shape(ShapeKind::Big { glyph: '∫', binder: true, differential: true }, &["a", "b", "x", "x"]);
    assert_eq!(to_latex(&Row(vec![int])), r"\int_{a}^{b} x \, dx");
    let sum = shape(ShapeKind::Big { glyph: 'Σ', binder: true, differential: false }, &["1", "n", "k", "k"]);
    assert_eq!(to_latex(&Row(vec![sum])), r"\sum_{k=1}^{n} k");
    let grid = shape(ShapeKind::Grid { cols: 2 }, &["1", "2", "3", "4"]);
    let Node::Shape(g) = grid else { unreachable!() };
    let m = Node::Shape(Shape { kind: ShapeKind::Fence { open: '(', close: ')' }, slots: vec![Row(vec![Node::Shape(g)])] });
    assert_eq!(to_latex(&Row(vec![m])), r"\begin{pmatrix}1 & 2\\ 3 & 4\end{pmatrix}");
    let lim = shape(ShapeKind::Under { label: "lim".into() }, &["x→0", "f"]);
    assert_eq!(to_latex(&Row(vec![lim])), r"\lim_{x \to 0} f");
    assert_eq!(to_latex(&Row::text("π")), r"\pi");
    assert_eq!(to_latex(&Row::text("−")), "-");
    assert_eq!(to_latex(&Row::text("·")), r"\cdot");
    assert_eq!(to_latex(&Row::text("2·x")), r"2\cdot x");
    assert_eq!(to_latex(&Row::text("πx")), r"\pi x");
    assert_eq!(to_latex(&Row::text("sinx")), "sinx", "«sinx» non è un nome noto: resta un prodotto");
    assert_eq!(to_latex(&Row::text("sin·x")), r"\sin\cdot x");
    assert_eq!(to_latex(&Row::text("sin")), r"\sin");
    let mut xx = Row::text("x");
    xx.0.push(shape(ShapeKind::Sup, &["a"]));
    xx.0.push(shape(ShapeKind::Sup, &["b"]));
    assert_eq!(to_latex(&xx), "x^{a}{}^{b}");
}

#[test]
fn doc_reader_roundtrips_debug_forms() {
    for s in ["frac(1▮|2)", "x^(2▮)", "root[3](x▮)", "fence((a▮))", "grid2(a|b|c|▮d)", "big∫(a|b|▮x|x)", "under lim(x→0|▮f)"] {
        assert_eq!(doc(s).debug_string(), s);
    }
}

#[test]
fn module_is_generic() {
    let app = ["ath", "ena"].concat();
    let files = [
        include_str!("mod.rs"), include_str!("model.rs"), include_str!("cursor.rs"), include_str!("edit.rs"),
        include_str!("delete.rs"), include_str!("debug.rs"), include_str!("layout.rs"), include_str!("place.rs"),
        include_str!("measure.rs"), include_str!("measure_shapes.rs"), include_str!("latex.rs"), include_str!("tree.rs"),
    ];
    for f in files {
        assert!(!f.to_lowercase().contains(&app));
    }
    assert!(include_str!("../../../../docs/CATALOGO.md").contains("math_edit"));
}

#[test]
fn select_all_on_an_empty_row_leaves_no_anchor() {
    let mut d = typed("");
    d.select_all();
    key(&mut d, "ab");
    assert_eq!(d.debug_string(), "ab▮");
}
