//! Misura di una riga: larghezza, ascesa e discesa, e per ogni nodo la sua; le sagome in `measure_shapes`.

use super::layout::{GlyphStyle, Measure};
use super::measure_shapes::measure_shape;
use super::model::{Node, Row};

/// Minimo della dimensione di una casella annidata, in frazioni della dimensione base.
pub(super) const MIN_SIZE: f32 = 0.6;
/// Margine orizzontale interno di ogni sagoma, in frazioni della dimensione.
pub(super) const PAD: f32 = 0.06;
/// Margine della moltiplicazione implicita (regola 2), in px.
pub(super) const IMPLICIT_MUL: f32 = 1.;

pub(super) struct Ctx<'a> {
    pub m: &'a dyn Measure,
    pub base: f32,
}

impl Ctx<'_> {
    pub fn child(&self, size: f32, factor: f32) -> f32 {
        (size * factor).max(self.base * MIN_SIZE)
    }
}

pub(super) struct RowM {
    pub w: f32,
    pub asc: f32,
    pub desc: f32,
    pub size: f32,
    pub items: Vec<ItemM>,
}

pub(super) struct ItemM {
    pub w: f32,
    /// Margine a sinistra compreso in `w` (moltiplicazione implicita): il rettangolo del nodo comincia dopo.
    pub lead: f32,
    pub asc: f32,
    pub desc: f32,
    pub glyph: Option<(char, GlyphStyle)>,
    pub kind: ItemKind,
}

pub(super) enum ItemKind {
    Char,
    Shape(Vec<SlotM>),
}

/// Una casella dentro la sagoma: indice, scostamento orizzontale dal bordo sinistro della sagoma e altezza della sua
/// linea di base sopra quella della riga che la contiene.
pub(super) struct SlotM {
    pub idx: usize,
    pub dx: f32,
    pub up: f32,
    pub row: RowM,
}

pub(super) fn char_style(c: char) -> GlyphStyle {
    match c {
        '0'..='9' | '.' | ',' => GlyphStyle::Digit,
        '+' | '−' | '·' | '×' | '±' | '÷' => GlyphStyle::BinaryOp,
        '=' | '<' | '>' | '≤' | '≥' | '≠' | '≈' | '→' | '←' | '⇒' | '≡' | '∈' => GlyphStyle::Relation,
        c if c.is_alphabetic() => GlyphStyle::Variable,
        _ => GlyphStyle::Symbol,
    }
}

/// Variabile o numero seguito da una variabile o da una funzione: prodotto scritto senza segno.
fn implicit_mul(prev: Option<GlyphStyle>, cur: GlyphStyle) -> bool {
    matches!(prev, Some(GlyphStyle::Variable | GlyphStyle::Digit)) && matches!(cur, GlyphStyle::Variable | GlyphStyle::Function)
}

pub(super) fn measure_row(ctx: &Ctx, row: &Row, size: f32) -> RowM {
    let (mut asc, mut desc) = ctx.m.line(size);
    if row.0.is_empty() {
        return RowM { w: 0.5 * size, asc, desc, size, items: vec![] };
    }
    let funcs = row.function_runs();
    let mut items = Vec::with_capacity(row.0.len());
    let mut w = 0.;
    let mut prev: Option<GlyphStyle> = None;
    for (i, node) in row.0.iter().enumerate() {
        let item = match node {
            Node::Char(c) => {
                let style = if funcs[i] { GlyphStyle::Function } else { char_style(*c) };
                let gap = match style {
                    GlyphStyle::BinaryOp => 0.2 * size,
                    GlyphStyle::Relation => 0.28 * size,
                    _ => 0.,
                };
                let (a, d) = ctx.m.line(size);
                let lead = if implicit_mul(prev, style) { IMPLICIT_MUL } else { 0. };
                prev = Some(style);
                ItemM { w: ctx.m.advance(*c, style, size) + 2. * gap + lead, lead, asc: a, desc: d, glyph: Some((*c, style)), kind: ItemKind::Char }
            }
            Node::Shape(sh) => {
                prev = None;
                measure_shape(ctx, sh, size)
            }
        };
        w += item.w;
        asc = asc.max(item.asc);
        desc = desc.max(item.desc);
        items.push(item);
    }
    RowM { w, asc, desc, size, items }
}
