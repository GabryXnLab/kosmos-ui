//! Prove del layout con una misura finta: ogni posizione del cursore ha un filetto, e `hit` lo ritrova.

use super::tests_support::*;
use super::*;

const EPS: f32 = 1e-3;

fn all_cursors(row: &Row, path: &mut Vec<(usize, usize)>, out: &mut Vec<Cursor>) {
    for index in 0..=row.0.len() {
        out.push(Cursor { path: path.clone(), index });
    }
    for (i, n) in row.0.iter().enumerate() {
        if let Node::Shape(sh) = n {
            for (k, s) in sh.slots.iter().enumerate() {
                path.push((i, k));
                all_cursors(s, path, out);
                path.pop();
            }
        }
    }
}

fn all_slots(row: &Row, path: &mut Vec<(usize, usize)>, out: &mut Vec<Vec<(usize, usize)>>) {
    out.push(path.clone());
    for (i, n) in row.0.iter().enumerate() {
        if let Node::Shape(sh) = n {
            for (k, s) in sh.slots.iter().enumerate() {
                path.push((i, k));
                all_slots(s, path, out);
                path.pop();
            }
        }
    }
}

fn inside(r: &Rect, w: f32, h: f32) -> bool {
    r.x >= -EPS && r.y >= -EPS && r.right() <= w + EPS && r.bottom() <= h + EPS
}

fn check(row: &Row, what: &str) {
    let l = layout(row, 20., &Mono);
    let (w, h) = l.size();
    let mut cursors = vec![];
    all_cursors(row, &mut vec![], &mut cursors);
    let mut seen: Vec<(Cursor, Rect)> = vec![];
    for c in &cursors {
        let r = l.caret(c);
        let (cx, cy) = r.center();
        assert_eq!(&l.hit(cx, cy), c, "{what}: hit(caret) {c:?} {r:?}");
        assert!(inside(&r, w, h), "{what}: filetto fuori da size() {c:?} {r:?} {w}x{h}");
        for (o, ro) in &seen {
            assert!(ro != &r, "{what}: {c:?} e {o:?} hanno lo stesso filetto {r:?}");
        }
        seen.push((c.clone(), r));
    }
    let mut slots = vec![];
    all_slots(row, &mut vec![], &mut slots);
    for p in slots {
        let r = l.slot_rect(&p);
        assert!(inside(&r, w, h), "{what}: casella fuori da size() {p:?} {r:?}");
        assert!(r.w > 0. && r.h > 0., "{what}: casella senza dimensioni {p:?}");
    }
}

fn filled(kind: ShapeKind, inner: Row) -> Node {
    let content = kind.content_slot();
    let mut sh = Shape::new(kind);
    for (i, s) in sh.slots.iter_mut().enumerate() {
        *s = if i == content { inner.clone() } else { Row::text("ab") };
    }
    Node::Shape(sh)
}

fn kinds() -> Vec<ShapeKind> {
    vec![
        ShapeKind::Frac,
        ShapeKind::Root { indexed: false },
        ShapeKind::Root { indexed: true },
        ShapeKind::Sup,
        ShapeKind::Sub,
        ShapeKind::Fence { open: '(', close: ')' },
        ShapeKind::Fence { open: '|', close: '|' },
        ShapeKind::Grid { cols: 2 },
        ShapeKind::Grid { cols: 3 },
        ShapeKind::Big { glyph: '∫', binder: true, differential: true },
        ShapeKind::Big { glyph: 'Σ', binder: true, differential: false },
        ShapeKind::Big { glyph: '∏', binder: false, differential: false },
        ShapeKind::Under { label: "lim".into() },
    ]
}

#[test]
fn caret_hit_roundtrip_on_acceptance_forms() {
    for s in [
        "frac(1|2)", "x+frac(1|2)", "frac(x+1|2)", "frac(2x^(2)|3)", "x^(2)", "x_(1)", "root(x)", "root[3](x)", "π",
        "fence((x))", "frac(|)", "big∫(a|b|x|x)", "grid2(a|b|c|d)", "under lim(x→0|f)", "",
    ] {
        check(&doc(s).row().clone(), s);
    }
}

#[test]
fn every_shape_nested_twice() {
    for kind in kinds() {
        let inner = Row(vec![filled(kind.clone(), Row::text("xy"))]);
        let twice = Row(vec![Node::Char('a'), filled(kind.clone(), inner), Node::Char('b')]);
        check(&twice, &format!("{kind:?}"));
    }
}

#[test]
fn nested_mixed_formula() {
    let f = doc("a+frac(x^(2)+root(frac(1|2))|big∫(0|1|fence((x_(1)))|x))").row().clone();
    check(&f, "misto");
}

#[test]
fn frac_geometry() {
    let row = doc("frac(1|2)").row().clone();
    let l = layout(&row, 20., &Mono);
    let (n, d) = (l.slot_rect(&[(0, 0)]), l.slot_rect(&[(0, 1)]));
    let item = l.item_rect(&[], 0).unwrap();
    assert!(n.bottom() <= d.y, "numeratore sopra il denominatore");
    assert!((n.center().0 - d.center().0).abs() < EPS && (n.center().0 - item.center().0).abs() < EPS);
    assert!((n.h - 0.86 * 20.).abs() < EPS && (d.h - 0.86 * 20.).abs() < EPS);
    assert!(n.bottom() <= l.baseline() && d.y >= l.baseline() - 0.3 * 20. - EPS, "il filetto sta presso la linea di base");
}

#[test]
fn script_sizes_and_positions() {
    let row = doc("x^(2)y_(1)").row().clone();
    let l = layout(&row, 20., &Mono);
    let (sup, sub) = (l.slot_rect(&[(1, 0)]), l.slot_rect(&[(3, 0)]));
    assert!((sup.h - 0.74 * 20.).abs() < EPS);
    assert!((sub.h - 0.72 * 20.).abs() < EPS);
    assert!(sup.bottom() <= l.baseline(), "apice sopra la linea di base");
    assert!(sub.center().1 > l.baseline(), "pedice sotto");
    // un apice dentro un apice dentro un apice non scende sotto 0,6 della base
    let deep = doc("x^(y^(z^(w^(v))))").row().clone();
    let l = layout(&deep, 20., &Mono);
    let mut p = vec![];
    for _ in 0..4 {
        p.push((1, 0));
        // il nodo dello script è dopo la lettera: indice 1 in ogni riga
    }
    let r = l.slot_rect(&p);
    assert!((r.h - 0.6 * 20.).abs() < EPS, "{r:?}");
    let mut fr = Row::text("1");
    for _ in 0..6 {
        fr = Row(vec![Node::Shape(Shape { kind: ShapeKind::Frac, slots: vec![fr, Row::text("2")] })]);
    }
    let l = layout(&fr, 20., &Mono);
    let path: Vec<_> = (0..6).map(|_| (0usize, 0usize)).collect();
    assert!((l.slot_rect(&path).h - 0.6 * 20.).abs() < EPS);
}

#[test]
fn fence_covers_its_content_and_empty_slots_have_size() {
    let row = doc("fence((frac(1|2)))").row().clone();
    let l = layout(&row, 20., &Mono);
    let (f, c) = (l.item_rect(&[], 0).unwrap(), l.slot_rect(&[(0, 0)]));
    assert!(f.y <= c.y && f.bottom() >= c.bottom() && f.x < c.x && f.right() > c.right());
    let empty = layout(&doc("frac(|)").row().clone(), 20., &Mono);
    for k in 0..2 {
        let r = empty.slot_rect(&[(0, k)]);
        assert!(r.w > 0. && r.h > 0.);
    }
}

#[test]
fn hit_picks_the_slot_under_the_point() {
    let row = doc("frac(12|34)").row().clone();
    let l = layout(&row, 20., &Mono);
    let n = l.slot_rect(&[(0, 0)]);
    assert_eq!(l.hit(n.x + 1., n.center().1).path, vec![(0, 0)]);
    let far = l.hit(1000., 1000.);
    assert!(far.path.is_empty() && far.index == 1, "{far:?}");
}

#[test]
fn glyph_styles() {
    let l = layout(&Row::text("2x+sin=y"), 20., &Mono);
    let styles: Vec<_> = l.rows()[0].items.iter().map(|i| i.glyph.unwrap().1).collect();
    use GlyphStyle::*;
    assert_eq!(styles, [Digit, Variable, BinaryOp, Function, Function, Function, Relation, Variable]);
}

#[test]
fn implicit_multiplication_has_one_pixel_margin() {
    let l = layout(&Row::text("xy2x+yx"), 20., &Mono);
    let it = &l.rows()[0].items;
    let gap = |a: usize, b: usize| it[b].rect.x - it[a].rect.right();
    assert!((gap(0, 1) - 1.).abs() < EPS, "x y");
    assert!(gap(1, 2).abs() < EPS, "y 2: cifra dopo variabile, nessun margine");
    assert!((gap(2, 3) - 1.).abs() < EPS, "2 x");
    assert!(gap(3, 4).abs() < EPS && gap(4, 5).abs() < EPS, "x + y: nessun margine, solo lo spazio del segno");
    assert!((gap(5, 6) - 1.).abs() < EPS, "y x");
    // il filetto del cursore resta sul bordo della casella precedente, la larghezza totale comprende i margini
    assert!((layout(&Row::text("xy"), 20., &Mono).size().0 - 20. - 1.).abs() < EPS);
    // il margine non separa un nome di funzione dalle sue lettere
    let f = layout(&Row::text("sin"), 20., &Mono);
    assert!((f.size().0 - 30.).abs() < EPS);
}

/// Le righe dei glifi disegnati (carattere, `∑`/`∫` grandi, nome del limite) stanno nella scatola misurata.
fn glyph_lines(row: &Row, l: &Layout, path: &mut Vec<(usize, usize)>, out: &mut Vec<(f32, f32)>) {
    let rb = l.rows().iter().find(|r| &r.path == path).unwrap();
    let (asc, desc) = Mono.line(rb.size);
    for (i, n) in row.0.iter().enumerate() {
        match n {
            Node::Char(_) => out.push((rb.baseline - asc, rb.baseline + desc)),
            Node::Shape(sh) => {
                if let ShapeKind::Big { .. } = sh.kind {
                    let (ga, gd) = Mono.line(rb.size * 1.4);
                    let base = rb.baseline - 0.3 * rb.size + (ga - gd) / 2.;
                    out.push((base - ga, base + gd));
                }
                if let ShapeKind::Under { .. } = sh.kind {
                    out.push((rb.baseline - asc, rb.baseline + desc));
                }
                for (k, s) in sh.slots.iter().enumerate() {
                    path.push((i, k));
                    glyph_lines(s, l, path, out);
                    path.pop();
                }
            }
        }
    }
}

#[test]
fn tall_shapes_box_contains_every_drawn_glyph() {
    for s in ["under lim(x→0|fence((frac(1|x))))", "under lim(frac(1|x)|frac(1|x))", "big Σ(|||)", "big Σ(|)", "x+big Σ(|||)+big∫(|||x)"] {
        let row = doc(s).row().clone();
        let l = layout(&row, 20., &Mono);
        let (_, h) = l.size();
        let mut lines = vec![];
        glyph_lines(&row, &l, &mut vec![], &mut lines);
        assert!(!lines.is_empty(), "{s}");
        for (top, bottom) in lines {
            assert!(top >= -EPS && bottom <= h + EPS, "{s}: glifo {top}..{bottom} fuori dalla scatola 0..{h}");
        }
    }
}

#[test]
fn field_min_height_follows_the_formula() {
    use super::field_view::min_field_height;
    use gpui_kit::px;
    assert_eq!(min_field_height(px(40.), 10.), px(40.));
    assert_eq!(min_field_height(px(40.), 56.), px(66.));
}
