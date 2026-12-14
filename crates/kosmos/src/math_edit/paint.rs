//! Disegno della formula: le sette regole del piano §2.3 (font per ruolo, spaziature, filetto di frazione, radicale a
//! tratto, delimitatori elastici, cursore con alone, casella vuota tratteggiata). Solo token del tema.

use gpui_kit::*;

use super::cursor::Cursor;
use super::layout::{GlyphStyle, ItemBox, Layout, Measure, Rect, RowBox};
use super::measure::PAD;
use super::measure_shapes::AXIS;
use super::model::{Node, Row, Shape, ShapeKind};
use super::text_measure::{TextMeasure, display_char};
use crate::plot::paint::{dash_polyline, stroke};
use crate::tokens::Palette;

/// Spessore del filetto di frazione, del radicale e dei delimitatori (regole 3-4).
const RULE: f32 = 1.25;

pub(super) struct Scene<'a> {
    pub layout: &'a Layout,
    pub row: &'a Row,
    pub cursor: &'a Cursor,
    /// Selezione: (da, a) nella riga del cursore.
    pub sel: Option<(usize, usize)>,
    pub text: &'a TextMeasure,
    pub pal: &'a Palette,
    pub origin: Point<Pixels>,
    pub focused: bool,
    /// Segnaposto di un documento vuoto: dopo il cursore, in `fg3`.
    pub placeholder: Option<&'a str>,
}

fn pt(o: Point<Pixels>, x: f32, y: f32) -> Point<Pixels> {
    point(o.x + px(x), o.y + px(y))
}

fn quad(w: &mut Window, o: Point<Pixels>, r: Rect, color: Hsla, radius: f32) {
    let b = Bounds::new(pt(o, r.x, r.y), size(px(r.w), px(r.h)));
    w.paint_quad(fill(b, color).corner_radii(px(radius)));
}

fn grow(r: Rect, by: f32) -> Rect {
    Rect { x: r.x - by, y: r.y - by, w: r.w + 2. * by, h: r.h + 2. * by }
}

pub(super) fn paint_formula(window: &mut Window, cx: &mut App, s: &Scene) {
    let (p, o) = (s.pal, s.origin);
    let cursor = s.cursor;
    if s.focused {
        selection(window, s);
        if !cursor.path.is_empty() {
            quad(window, o, grow(s.layout.slot_rect(&cursor.path), 2.), p.soft(p.accent), 4.);
        }
    }
    for rb in s.layout.rows() {
        let Some(row) = s.row.at(&rb.path) else { continue };
        if rb.path.is_empty() || !row.0.is_empty() {
            for (i, (node, item)) in row.0.iter().zip(&rb.items).enumerate() {
                match node {
                    Node::Char(c) => glyph(window, cx, s, rb, item, *c),
                    Node::Shape(sh) => shape(window, cx, s, rb, (i, item), sh),
                }
            }
        } else {
            placeholder(window, o, rb.rect, p.fg3);
        }
    }
    if let (Some(t), Some(root)) = (s.placeholder, s.layout.rows().first()) {
        let (x, base) = (f32::from(o.x) + root.rect.right(), f32::from(o.y) + root.baseline);
        s.text.paint(window, cx, t, (GlyphStyle::Symbol, root.size), (x, base), p.fg3);
    }
    if s.focused {
        let c = s.layout.caret(cursor);
        let bar = Rect { x: c.x - 1., y: c.y + 0.5, w: 2., h: (c.h - 1.).max(2.) };
        let glow = BoxShadow { color: p.accent.opacity(0.6), offset: point(px(0.), px(0.)), blur_radius: px(6.), spread_radius: px(0.), inset: false };
        let b = Bounds::new(pt(o, bar.x, bar.y), size(px(bar.w), px(bar.h)));
        window.paint_drop_shadows(b, Corners::all(px(1.)), &[glow]);
        quad(window, o, bar, p.accent, 1.);
    }
}

/// Casella vuota: rettangolo tratteggiato (regola 7).
fn placeholder(window: &mut Window, o: Point<Pixels>, r: Rect, color: Hsla) {
    let r = grow(r, -1.);
    let (x1, y1) = (r.right(), r.bottom());
    let ring = [(r.x, r.y), (x1, r.y), (x1, y1), (r.x, y1), (r.x, r.y)];
    for seg in dash_polyline(&ring, 3., 2.) {
        let pts: Vec<_> = seg.iter().map(|&(x, y)| pt(o, x, y)).collect();
        stroke(window, &pts, color, 1.);
    }
}

fn selection(window: &mut Window, s: &Scene) {
    let (Some((lo, hi)), Some(rb)) = (s.sel, s.layout.rows().iter().find(|r| r.path == s.cursor.path)) else { return };
    let (x0, x1) = (rb.carets.get(lo).copied().unwrap_or(rb.rect.x), rb.carets.get(hi).copied().unwrap_or(rb.rect.right()));
    quad(window, s.origin, Rect { x: x0, y: rb.rect.y, w: x1 - x0, h: rb.rect.h }, s.pal.accent.opacity(0.28), 2.);
}

impl Scene<'_> {
    /// La riga della casella `n` della sagoma `i` della riga `row_path`.
    fn row_box(&self, row_path: &[(usize, usize)], i: usize, n: usize) -> Option<&RowBox> {
        let mut path = row_path.to_vec();
        path.push((i, n));
        self.layout.rows().iter().find(|r| r.path == path)
    }
}

fn glyph(window: &mut Window, cx: &mut App, s: &Scene, rb: &RowBox, item: &ItemBox, c: char) {
    let Some((_, style)) = item.glyph else { return };
    let color = match style {
        GlyphStyle::Relation => s.pal.fg2,
        _ => s.pal.fg,
    };
    // Il layout riserva ai segni binari e alle relazioni uno spazio ai due lati (regola 2): il glifo sta al centro.
    let w = s.text.advance(display_char(c), style, rb.size);
    let x = item.rect.x + (item.rect.w - w) / 2.;
    s.text.paint(window, cx, &display_char(c).to_string(), (style, rb.size), (f32::from(s.origin.x) + x, f32::from(s.origin.y) + rb.baseline), color);
}

fn shape(window: &mut Window, cx: &mut App, s: &Scene, rb: &RowBox, (i, item): (usize, &ItemBox), sh: &Shape) {
    let (p, size) = (s.pal, rb.size);
    let pad = PAD * size;
    let slot = |n: usize| {
        let mut path = rb.path.clone();
        path.push((i, n));
        s.layout.slot_rect(&path)
    };
    let r = item.rect;
    let o = s.origin;
    let at = |x: f32, y: f32| pt(o, x, y);
    let text_at = |x: f32, base: f32| (f32::from(o.x) + x, f32::from(o.y) + base);
    match &sh.kind {
        ShapeKind::Frac => {
            let (n, d) = (slot(0), slot(1));
            let y = (n.bottom() + d.y) / 2.;
            quad(window, o, Rect { x: r.x + pad, y: y - RULE / 2., w: r.w - 2. * pad, h: RULE }, p.fg, 1.);
        }
        ShapeKind::Root { indexed } => {
            let body = slot(usize::from(*indexed));
            let rw = s.text.advance('√', GlyphStyle::Symbol, size);
            let (top, bottom, bx) = (r.y + RULE, r.bottom() - 1., body.x);
            let h = bottom - top;
            let pts = [at(bx - rw, top + 0.62 * h), at(bx - 0.72 * rw, top + 0.54 * h), at(bx - 0.45 * rw, bottom), at(bx - 0.04 * rw, top), at(body.right() + pad, top)];
            stroke(window, &pts, p.fg, RULE);
        }
        ShapeKind::Fence { open, close } => {
            let body = slot(0);
            let active = s.focused && inside(s.cursor, &rb.path, i);
            let (ow, cw) = (body.x - r.x - pad, r.right() - pad - body.right());
            let (top, bottom) = (r.y + 1., r.bottom() - 1.);
            let color = if active { p.accent } else { p.fg2 };
            if active {
                quad(window, o, Rect { x: r.x, y: r.y, w: r.w, h: r.h }, p.soft(p.accent), 3.);
            }
            delimiter(window, *open, (r.x + pad, ow), (top, bottom), color, true, at);
            delimiter(window, *close, (body.right(), cw), (top, bottom), color, false, at);
        }
        ShapeKind::Big { glyph, binder, differential } => {
            let gs = size * 1.4;
            let (ga, gd) = s.text.line(gs);
            let side = matches!(glyph, '∫' | '∬' | '∭' | '∮');
            let gw = s.text.advance(*glyph, GlyphStyle::Symbol, gs);
            let x = if side { r.x + pad } else { slot(1).center().0 - gw / 2. };
            let base = rb.baseline - AXIS * size + (ga - gd) / 2.;
            let (gx, gb) = text_at(x, base);
            s.text.paint(window, cx, &glyph.to_string(), (GlyphStyle::Symbol, gs), (gx, gb), p.fg);
            if *binder {
                let v = slot(3);
                if *differential {
                    let dw = s.text.advance('d', GlyphStyle::Variable, size);
                    let (dx, db) = text_at(v.x - dw, rb.baseline);
                    s.text.paint(window, cx, "d", (GlyphStyle::Variable, size), (dx, db), p.fg);
                } else {
                    let low = s.row_box(&rb.path, i, 0);
                    let (ex, eb) = text_at(v.right(), low.map_or(rb.baseline, |l| l.baseline));
                    s.text.paint(window, cx, "=", (GlyphStyle::Relation, low.map_or(size * 0.72, |l| l.size)), (ex, eb), p.fg2);
                }
            }
        }
        ShapeKind::Under { label } => {
            let lw: f32 = label.chars().map(|c| s.text.advance(c, GlyphStyle::Function, size)).sum();
            let (x, b) = text_at(slot(0).center().0 - lw / 2., rb.baseline);
            s.text.paint(window, cx, label, (GlyphStyle::Function, size), (x, b), p.fg);
        }
        ShapeKind::Sup | ShapeKind::Sub | ShapeKind::Grid { .. } => {}
    }
}

/// `true` se il cursore sta dentro la sagoma `i` della riga `row_path`.
fn inside(c: &Cursor, row_path: &[(usize, usize)], i: usize) -> bool {
    c.path.len() > row_path.len() && c.path[..row_path.len()] == *row_path && c.path[row_path.len()].0 == i
}

/// Delimitatore elastico (regola 6): un tratto che copre tutta l'altezza, tondo, quadro o barra.
fn delimiter(window: &mut Window, g: char, (x, w): (f32, f32), (top, bottom): (f32, f32), color: Hsla, left: bool, at: impl Fn(f32, f32) -> Point<Pixels>) {
    // `near`: lato del contenuto; `far`: lato esterno.
    let (near, far) = if left { (x + w - 1., x + 1.) } else { (x + 1., x + w - 1.) };
    let mid = (top + bottom) / 2.;
    let pts: Vec<Point<Pixels>> = match g {
        '(' | ')' => {
            let ctrl = 2. * far - near;
            (0..=12)
                .map(|k| {
                    let t = k as f32 / 12.;
                    let u = 1. - t;
                    at((u * u + t * t) * near + 2. * u * t * ctrl, u * u * top + 2. * u * t * mid + t * t * bottom)
                })
                .collect()
        }
        '[' | ']' => vec![at(near, top), at(far, top), at(far, bottom), at(near, bottom)],
        _ => vec![at((near + far) / 2., top), at((near + far) / 2., bottom)],
    };
    stroke(window, &pts, color, RULE);
}
