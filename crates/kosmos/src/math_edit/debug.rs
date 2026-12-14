//! Forma di prova del documento: `frac(a|b)`, `root(x)`, `root[n](x)`, `^(…)`, `_(…)`, `fence((…))`,
//! `grid2(a|b|c|d)`, `big∫(a|b|corpo|x)`, `under lim(x→0|corpo)`; `▮` = cursore, `⟦…⟧` = selezione.

use super::edit::Doc;
use super::model::{Node, Row, Shape, ShapeKind};

impl Doc {
    pub fn debug_string(&self) -> String {
        let mut out = String::new();
        write_row(self, &self.root, &mut Vec::new(), &mut out);
        out
    }
}

fn write_row(doc: &Doc, row: &Row, path: &mut Vec<(usize, usize)>, out: &mut String) {
    let here = *path == doc.cursor.path;
    let sel = if here { doc.sel_range() } else { None };
    for i in 0..=row.0.len() {
        if sel.is_some_and(|(_, hi)| hi == i) {
            out.push('⟧');
        }
        if here && doc.cursor.index == i {
            out.push('▮');
        }
        if sel.is_some_and(|(lo, _)| lo == i) {
            out.push('⟦');
        }
        match row.0.get(i) {
            Some(Node::Char(c)) => out.push(*c),
            Some(Node::Shape(sh)) => write_shape(doc, sh, i, path, out),
            None => {}
        }
    }
}

fn write_shape(doc: &Doc, sh: &Shape, node: usize, path: &mut Vec<(usize, usize)>, out: &mut String) {
    let slots = |doc: &Doc, path: &mut Vec<(usize, usize)>, out: &mut String, range: std::ops::Range<usize>| {
        for k in range.clone() {
            if k > range.start {
                out.push('|');
            }
            path.push((node, k));
            write_row(doc, &sh.slots[k], path, out);
            path.pop();
        }
    };
    let all = 0..sh.slots.len();
    match &sh.kind {
        ShapeKind::Frac => {
            out.push_str("frac(");
            slots(doc, path, out, all);
            out.push(')');
        }
        ShapeKind::Root { indexed: false } => {
            out.push_str("root(");
            slots(doc, path, out, all);
            out.push(')');
        }
        ShapeKind::Root { indexed: true } => {
            out.push_str("root[");
            slots(doc, path, out, 0..1);
            out.push_str("](");
            slots(doc, path, out, 1..2);
            out.push(')');
        }
        ShapeKind::Sup | ShapeKind::Sub => {
            out.push_str(if sh.kind == ShapeKind::Sup { "^(" } else { "_(" });
            slots(doc, path, out, all);
            out.push(')');
        }
        ShapeKind::Fence { open, close } => {
            out.push_str("fence(");
            out.push(*open);
            slots(doc, path, out, all);
            out.push(*close);
            out.push(')');
        }
        ShapeKind::Grid { cols } => {
            out.push_str(&format!("grid{cols}("));
            slots(doc, path, out, all);
            out.push(')');
        }
        ShapeKind::Big { glyph, .. } => {
            out.push_str(&format!("big{glyph}("));
            slots(doc, path, out, all);
            out.push(')');
        }
        ShapeKind::Under { label } => {
            out.push_str(&format!("under {label}("));
            slots(doc, path, out, all);
            out.push(')');
        }
    }
}
