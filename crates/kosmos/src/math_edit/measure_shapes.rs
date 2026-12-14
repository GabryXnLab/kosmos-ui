//! Misura delle sagome. Coordinate verso l'alto (`up`) dalla linea di base della riga che le contiene.

use super::layout::GlyphStyle;
use super::measure::{Ctx, ItemKind, ItemM, PAD, RowM, SlotM, measure_row};
use super::model::{Row, Shape, ShapeKind};

/// Altezza dell'asse (filetto di frazione, centro delle matrici) sopra la linea di base.
pub(super) const AXIS: f32 = 0.3;
/// Distanza fra filetto e caselle.
const GAP: f32 = 0.12;
const SUP: f32 = 0.74;
const SUB: f32 = 0.72;
const FRAC: f32 = 0.86;
const LIMIT: f32 = 0.72;
const INDEX: f32 = 0.7;

static EMPTY: Row = Row(Vec::new());

/// Costruisce l'ingombro della sagoma man mano che si piazzano le caselle.
struct Build {
    asc: f32,
    desc: f32,
    slots: Vec<SlotM>,
}

impl Build {
    fn new() -> Self {
        Self { asc: 0., desc: 0., slots: vec![] }
    }

    fn put(&mut self, idx: usize, dx: f32, up: f32, row: RowM) {
        self.grow(up, row.asc, row.desc);
        self.slots.push(SlotM { idx, dx, up, row });
    }

    fn grow(&mut self, up: f32, asc: f32, desc: f32) {
        self.asc = self.asc.max(up + asc);
        self.desc = self.desc.max(desc - up);
    }

    fn finish(self, w: f32) -> ItemM {
        ItemM { w, lead: 0., asc: self.asc.max(0.), desc: self.desc.max(0.), glyph: None, kind: ItemKind::Shape(self.slots) }
    }
}

pub(super) fn measure_shape(ctx: &Ctx, sh: &Shape, size: f32) -> ItemM {
    let slot = |i: usize| sh.slots.get(i).unwrap_or(&EMPTY);
    let p = PAD * size;
    let mut b = Build::new();
    match &sh.kind {
        ShapeKind::Frac => {
            let cs = ctx.child(size, FRAC);
            let (n, d) = (measure_row(ctx, slot(0), cs), measure_row(ctx, slot(1), cs));
            let inner = n.w.max(d.w);
            let (g, axis) = (GAP * size, AXIS * size);
            let (nx, dx) = (p + (inner - n.w) / 2., p + (inner - d.w) / 2.);
            let (nu, du) = (axis + g + n.desc, axis - g - d.asc);
            b.put(0, nx, nu, n);
            b.put(1, dx, du, d);
            b.finish(inner + 2. * p)
        }
        ShapeKind::Root { indexed } => {
            let body = measure_row(ctx, slot(usize::from(*indexed)), size);
            let rw = ctx.m.advance('√', GlyphStyle::Symbol, size);
            let vgap = 0.15 * size;
            let mut lead = 0.;
            b.grow(0., body.asc + vgap, body.desc);
            if *indexed {
                let idx = measure_row(ctx, slot(0), ctx.child(size, INDEX));
                let up = 0.5 * (body.asc + vgap) + idx.desc;
                lead = (idx.w - 0.3 * size).max(0.);
                b.put(0, p, up, idx);
            }
            let w = p + lead + rw + body.w + p;
            b.put(usize::from(*indexed), p + lead + rw, 0., body);
            b.finish(w)
        }
        ShapeKind::Sup | ShapeKind::Sub => {
            let sup = sh.kind == ShapeKind::Sup;
            let c = measure_row(ctx, slot(0), ctx.child(size, if sup { SUP } else { SUB }));
            let up = if sup { (0.42 * size).max(c.desc + 0.15 * size) } else { -(0.3 * size).max(0.5 * c.asc) };
            let w = c.w + 2. * p;
            b.put(0, p, up, c);
            b.finish(w)
        }
        ShapeKind::Fence { open, close } => {
            let c = measure_row(ctx, slot(0), size);
            let gw = |g: &char| if matches!(g, '|' | '‖') { 0.25 * size } else { 0.35 * size };
            let (ow, cw) = (gw(open), gw(close));
            let m = 0.08 * size;
            b.grow(0., c.asc + m, c.desc + m);
            let w = p + ow + c.w + cw + p;
            b.put(0, p + ow, 0., c);
            b.finish(w)
        }
        ShapeKind::Grid { cols } => grid(ctx, sh, (*cols).max(1), size, b),
        ShapeKind::Big { glyph, binder, differential } => big(ctx, sh, (*glyph, *binder, *differential), size, b),
        ShapeKind::Under { label } => {
            let (la, ld) = ctx.m.line(size);
            let lw: f32 = label.chars().map(|c| ctx.m.advance(c, GlyphStyle::Function, size)).sum();
            let low = measure_row(ctx, slot(0), ctx.child(size, LIMIT));
            let body = measure_row(ctx, slot(1), size);
            let col = lw.max(low.w);
            let low_up = -(ld + 0.1 * size + low.asc);
            let bx = p + col + 0.15 * size;
            b.grow(0., la, ld);
            let w = bx + body.w + p;
            b.put(0, p + (col - low.w) / 2., low_up, low);
            b.put(1, bx, 0., body);
            b.finish(w)
        }
    }
}

fn grid(ctx: &Ctx, sh: &Shape, cols: usize, size: f32, mut b: Build) -> ItemM {
    let p = PAD * size;
    let rows = sh.slots.len().div_ceil(cols).max(1);
    let cells: Vec<RowM> = sh.slots.iter().map(|r| measure_row(ctx, r, size)).collect();
    let mut col_w = vec![0f32; cols];
    let (mut row_a, mut row_d) = (vec![0f32; rows], vec![0f32; rows]);
    for (k, c) in cells.iter().enumerate() {
        col_w[k % cols] = col_w[k % cols].max(c.w);
        row_a[k / cols] = row_a[k / cols].max(c.asc);
        row_d[k / cols] = row_d[k / cols].max(c.desc);
    }
    let (cgap, rgap) = (0.6 * size, 0.25 * size);
    let total_w = col_w.iter().sum::<f32>() + cgap * (cols - 1) as f32;
    let total_h = (0..rows).map(|r| row_a[r] + row_d[r]).sum::<f32>() + rgap * (rows - 1) as f32;
    let top = AXIS * size + total_h / 2.;
    b.grow(0., top, total_h / 2. - AXIS * size);
    let mut col_x = vec![0f32; cols];
    for c in 1..cols {
        col_x[c] = col_x[c - 1] + col_w[c - 1] + cgap;
    }
    let mut row_y = vec![0f32; rows];
    for r in 1..rows {
        row_y[r] = row_y[r - 1] + row_a[r - 1] + row_d[r - 1] + rgap;
    }
    for (k, c) in cells.into_iter().enumerate() {
        let (r, col) = (k / cols, k % cols);
        let dx = p + col_x[col] + (col_w[col] - c.w) / 2.;
        b.put(k, dx, top - row_y[r] - row_a[r], c);
    }
    b.finish(total_w + 2. * p)
}

fn big(ctx: &Ctx, sh: &Shape, (glyph, binder, differential): (char, bool, bool), size: f32, mut b: Build) -> ItemM {
    let slot = |i: usize| sh.slots.get(i).unwrap_or(&EMPTY);
    let p = PAD * size;
    let gs = size * 1.4;
    let gw = ctx.m.advance(glyph, GlyphStyle::Symbol, gs);
    let (ga, gd) = ctx.m.line(gs);
    let (axis, half) = (AXIS * size, (ga + gd) / 2.);
    let (g_top, g_bottom) = (axis + half, axis - half);
    b.grow(0., g_top, -g_bottom);
    let ls = ctx.child(size, LIMIT);
    let (low, high) = (measure_row(ctx, slot(0), ls), measure_row(ctx, slot(1), ls));
    let high_w = high.w;
    // La variabile sta nel limite inferiore («k = 1») o, con il differenziale, in coda al corpo («d x»).
    let var = binder.then(|| measure_row(ctx, slot(3), if differential { size } else { ls }));
    let (pre, tail) = if differential { (None, var) } else { (var, None) };
    let eq = ctx.m.advance('=', GlyphStyle::Relation, ls);
    let pre_w = pre.as_ref().map_or(0., |r| r.w + eq);
    let low_w = pre_w + low.w;
    let low_asc = low.asc.max(pre.as_ref().map_or(0., |r| r.asc));
    let low_desc = low.desc.max(pre.as_ref().map_or(0., |r| r.desc));
    let side = matches!(glyph, '∫' | '∬' | '∭' | '∮');
    let lead = if side {
        let x = p + gw + 0.05 * size;
        let mut hi_up = g_top - high.asc;
        let lo_up = g_bottom + low_desc;
        let clash = (lo_up + low_asc) - (hi_up - high.desc);
        if clash > 0. {
            hi_up += clash;
        }
        b.put(1, x, hi_up, high);
        put_low(&mut b, pre, low, pre_w, x, lo_up);
        gw + 0.05 * size + high_w.max(low_w)
    } else {
        let col = gw.max(high.w).max(low_w);
        b.put(1, p + (col - high.w) / 2., g_top + 0.08 * size + high.desc, high);
        put_low(&mut b, pre, low, pre_w, p + (col - low_w) / 2., g_bottom - 0.08 * size - low_asc);
        col
    };
    let body = measure_row(ctx, slot(2), size);
    let bx = p + lead + 0.15 * size;
    let mut w = bx + body.w;
    b.put(2, bx, 0., body);
    if let Some(v) = tail {
        let vx = w + 0.15 * size + ctx.m.advance('d', GlyphStyle::Variable, size);
        w = vx + v.w;
        b.put(3, vx, 0., v);
    }
    b.finish(w + p)
}

fn put_low(b: &mut Build, pre: Option<RowM>, low: RowM, pre_w: f32, dx: f32, up: f32) {
    b.put(0, dx + pre_w, up, low);
    if let Some(v) = pre {
        b.put(3, dx, up, v);
    }
}
