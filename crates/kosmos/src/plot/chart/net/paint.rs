//! Disegno di un fotogramma di `NetGraph` a partire dal piano di `scene.rs`: archi in lotti (un percorso per stile e
//! acceso/spento, a blocchi per non superare i vertici di un percorso GPUI), poi nodi (un quadrato arrotondato per i
//! tondi, un percorso per tono per le forme poligonali), anelli di avanzamento in un solo percorso e le etichette.

use gpui_kit::*;

use super::label_place;
use super::lod::{DOT_PX, RING_PX};
use super::model::{NetNode, SHAPES, STYLES};
use super::scene::{Plan, Role, Seg};
use super::state::NetState;
use crate::plot::render::{Align, Ink, text};
use crate::{Palette, Tone};

/// Segmenti per percorso: i vertici di un percorso GPUI sono `u16`.
const CHUNK: usize = 1_200;
const TONES: [Tone; 8] = [Tone::Neutral, Tone::Accent, Tone::Highlight, Tone::Ok, Tone::Warn, Tone::Err, Tone::Info, Tone::Unknown];
const DIM: f32 = 0.28;
const EDGE_W: f32 = 1.2;
const EDGE_W_LIT: f32 = 2.;
const PATH_W: f32 = 2.8;
/// Raggio della medaglia del passo e dei due anelli della frontiera (px oltre il bordo del nodo).
const MEDAL_R: f32 = 8.5;
const FRONTIER_GAP: [f32; 2] = [7., 10.5];
/// Lunghezza (px) della punta di un arco orientato.
const HEAD: f32 = 7.;
/// Dimensioni di tratteggio e punteggiatura degli stili 1 e 2.
const DASH: [f32; 2] = [7., 4.];
const DOTTED: [f32; 2] = [1.5, 3.5];

pub struct Frame<'a> {
    pub st: &'a NetState,
    pub origin: Point<Pixels>,
    pub p: &'a Palette,
    pub ink: &'a Ink<'a>,
    /// Giri compiuti dagli impulsi dei flussi (`paint_flow`); fermo con il movimento ridotto.
    pub phase: f32,
    /// Secondi dall'avvio mentre i flussi si muovono (0 con il movimento ridotto): per quelli con velocità misurata.
    pub secs: f32,
}

pub(super) fn at(origin: Point<Pixels>, v: [f32; 2]) -> Point<Pixels> {
    point(origin.x + px(v[0]), origin.y + px(v[1]))
}

pub fn paint(f: &Frame, w: &mut Window, cx: &mut App) {
    let plan = &f.st.scene.plan;
    super::paint_extra::guides(f, w, cx);
    edges(f, plan, w);
    super::paint_flow::flows(f, w);
    nodes(f, plan, w);
    rings(f, plan, w);
    frontier(f, plan, w);
    medals(f, plan, w, cx);
    labels(f, plan, w, cx);
    super::paint_flow::badges(f, w, cx);
    super::paint_extra::counts(f, w, cx);
    super::paint_extra::minimap(f, w);
}

fn edges(f: &Frame, plan: &Plan, w: &mut Window) {
    let Some(lod) = plan.lod else { return };
    for style in 0..STYLES as usize {
        for lit in [false, true] {
            let segs = &plan.segs[style * 2 + lit as usize];
            if segs.is_empty() {
                continue;
            }
            let (color, width) = match (lit, plan.hovering || plan.isolated) {
                (true, _) => (f.p.accent, EDGE_W_LIT),
                (false, true) => (f.p.fg3.opacity(lod.edge_alpha * 0.4), EDGE_W),
                (false, false) => (f.p.fg3.opacity(lod.edge_alpha), if style == 3 { EDGE_W * 1.8 } else { EDGE_W }),
            };
            for chunk in segs.chunks(CHUNK) {
                let mut b = PathBuilder::stroke(px(width));
                match style {
                    1 => b = b.dash_array(&[px(DASH[0]), px(DASH[1])]),
                    2 => b = b.dash_array(&[px(DOTTED[0]), px(DOTTED[1])]),
                    _ => {}
                }
                for s in chunk {
                    b.move_to(at(f.origin, s.a));
                    b.line_to(at(f.origin, s.b));
                }
                if let Ok(path) = b.build() {
                    w.paint_path(path, color);
                }
            }
            heads(f, segs, color, w);
        }
    }
    path(f, plan, w);
}

/// Archi del cammino: spessi, in `highlight`, sopra gli altri.
fn path(f: &Frame, plan: &Plan, w: &mut Window) {
    for chunk in plan.path.chunks(CHUNK) {
        let mut b = PathBuilder::stroke(px(PATH_W));
        for s in chunk {
            b.move_to(at(f.origin, s.a));
            b.line_to(at(f.origin, s.b));
        }
        if let Ok(p) = b.build() {
            w.paint_path(p, f.p.highlight);
        }
    }
    heads(f, &plan.path, f.p.highlight, w);
}

/// Punte degli archi orientati di un lotto, in un solo percorso pieno.
fn heads(f: &Frame, segs: &[Seg], color: Hsla, w: &mut Window) {
    for chunk in segs.chunks(CHUNK) {
        let mut b = PathBuilder::fill();
        let mut any = false;
        for s in chunk.iter().filter(|s| s.directed && s.rb >= DOT_PX) {
            let (dx, dy) = (s.b[0] - s.a[0], s.b[1] - s.a[1]);
            let len = dx.hypot(dy);
            if len < s.rb + HEAD {
                continue;
            }
            let (ux, uy) = (dx / len, dy / len);
            let tip = [s.b[0] - ux * s.rb, s.b[1] - uy * s.rb];
            let base = [tip[0] - ux * HEAD, tip[1] - uy * HEAD];
            let wing = HEAD * 0.4;
            b.add_polygon(&[at(f.origin, tip), at(f.origin, [base[0] - uy * wing, base[1] + ux * wing]), at(f.origin, [base[0] + uy * wing, base[1] - ux * wing])], true);
            any = true;
        }
        if let Some(path) = any.then(|| b.build().ok()).flatten() {
            w.paint_path(path, color);
        }
    }
}

fn tint(f: &Frame, n: &NetNode, role: Role) -> Hsla {
    let c = n.tone.color(f.p);
    if role == Role::Dim { c.opacity(DIM) } else { c }
}

fn square(c: Point<Pixels>, r: f32) -> Bounds<Pixels> {
    Bounds::new(point(c.x - px(r), c.y - px(r)), size(px(2. * r), px(2. * r)))
}

fn nodes(f: &Frame, plan: &Plan, w: &mut Window) {
    // Prima i nodi comuni, poi il vicinato e per ultimo il nodo sotto il mouse, che resta in cima.
    for pass in [Role::Normal, Role::Dim, Role::Neighbor, Role::Hover] {
        for d in plan.nodes.iter().filter(|d| d.role == pass) {
            let n = &f.st.nodes[d.i as usize];
            let c = at(f.origin, d.at);
            let color = tint(f, n, d.role);
            let r = d.r.max(1.);
            let shape = n.shape % SHAPES;
            if d.r < DOT_PX || shape == 0 || shape == 1 {
                let radius = if shape == 1 && d.r >= DOT_PX { (r * 0.28).max(1.) } else { r };
                if n.ghost && d.r >= DOT_PX {
                    w.paint_quad(quad(square(c, r), radius, f.p.surface, px(1.5), color, BorderStyle::Dashed));
                } else {
                    w.paint_quad(quad(square(c, r), radius, color, px(0.), color, BorderStyle::Solid));
                }
            }
            if f.st.selected[d.i as usize] {
                w.paint_quad(quad(square(c, r + 3.5), r + 3.5, transparent_black(), px(2.), f.p.accent, BorderStyle::Solid));
            } else if d.role == Role::Hover {
                w.paint_quad(quad(square(c, r + 3.), r + 3., transparent_black(), px(1.5), f.p.fg, BorderStyle::Solid));
            }
        }
    }
    polygons(f, plan, w);
}

/// Rombi e triangoli: un percorso pieno per ogni tono (e per i nodi attenuati), non uno per nodo.
fn polygons(f: &Frame, plan: &Plan, w: &mut Window) {
    if !f.st.nodes.iter().any(|n| n.shape % SHAPES >= 2) {
        return;
    }
    for tone in TONES {
        for dim in [false, true] {
            let mut b = PathBuilder::fill();
            let mut any = false;
            for d in plan.nodes.iter().filter(|d| d.r >= DOT_PX && (d.role == Role::Dim) == dim) {
                let n = &f.st.nodes[d.i as usize];
                if n.tone != tone || n.shape % SHAPES < 2 {
                    continue;
                }
                let c = d.at;
                let r = d.r * 1.2;
                let v = |x: f32, y: f32| at(f.origin, [c[0] + x * r, c[1] + y * r]);
                let mut pts = [v(0., -1.); 4];
                let len = if n.shape % SHAPES == 2 {
                    pts = [v(0., -1.), v(1., 0.), v(0., 1.), v(-1., 0.)];
                    4
                } else {
                    pts[..3].copy_from_slice(&[v(0., -1.), v(0.9, 0.7), v(-0.9, 0.7)]);
                    3
                };
                b.add_polygon(&pts[..len], true);
                any = true;
            }
            if let Some(path) = any.then(|| b.build().ok()).flatten() {
                let c = tone.color(f.p);
                w.paint_path(path, if dim { c.opacity(DIM) } else { c });
            }
        }
    }
}

/// Anello di avanzamento: un arco dalle ore 12 in senso orario, un percorso per tono (`ring_tone`; senza, `highlight`).
fn rings(f: &Frame, plan: &Plan, w: &mut Window) {
    let mut paths: [(PathBuilder, bool); TONES.len() + 1] = std::array::from_fn(|_| (PathBuilder::stroke(px(2.)), false));
    for d in plan.nodes.iter().filter(|d| d.r >= RING_PX && d.role != Role::Dim) {
        let n = &f.st.nodes[d.i as usize];
        let Some(v) = n.ring.filter(|v| *v > 0.) else { continue };
        let (b, any) = &mut paths[n.ring_tone.map_or(TONES.len(), |t| t as usize)];
        let radius = d.r + 3.5;
        let steps = ((v * 36.).ceil() as usize).max(2);
        for k in 0..=steps {
            let a = -std::f32::consts::FRAC_PI_2 + v * std::f32::consts::TAU * k as f32 / steps as f32;
            let pt = at(f.origin, [d.at[0] + radius * a.cos(), d.at[1] + radius * a.sin()]);
            if k == 0 { b.move_to(pt) } else { b.line_to(pt) }
        }
        *any = true;
    }
    for (k, (b, any)) in paths.into_iter().enumerate() {
        if let Some(path) = any.then(|| b.build().ok()).flatten() {
            w.paint_path(path, TONES.get(k).map_or(f.p.highlight, |t| t.color(f.p)));
        }
    }
}

/// Frontiera: doppio anello `accent` (pieno e tratteggiato) fuori dall'anello di avanzamento.
fn frontier(f: &Frame, plan: &Plan, w: &mut Window) {
    for d in plan.nodes.iter().filter(|d| d.r >= RING_PX && d.role != Role::Dim && f.st.nodes[d.i as usize].frontier) {
        let c = at(f.origin, d.at);
        w.paint_quad(quad(square(c, d.r + FRONTIER_GAP[0]), d.r + FRONTIER_GAP[0], transparent_black(), px(1.8), f.p.accent, BorderStyle::Solid));
        w.paint_quad(quad(square(c, d.r + FRONTIER_GAP[1]), d.r + FRONTIER_GAP[1], transparent_black(), px(1.2), f.p.accent, BorderStyle::Dashed));
    }
}

/// Medaglia del passo del cammino in alto a sinistra del nodo: disco `highlight` con il numero.
fn medals(f: &Frame, plan: &Plan, w: &mut Window, cx: &mut App) {
    for d in plan.nodes.iter().filter(|d| d.r >= RING_PX && f.st.step[d.i as usize] > 0) {
        let off = d.r * std::f32::consts::FRAC_1_SQRT_2 + MEDAL_R * 0.6;
        let c = [d.at[0] - off, d.at[1] - off];
        w.paint_quad(quad(square(at(f.origin, c), MEDAL_R), MEDAL_R, f.p.highlight, px(1.5), f.p.bg, BorderStyle::Solid));
        let top = at(f.origin, [c[0], c[1] - f32::from(f.ink.size) * 0.65]);
        text(w, cx, f.ink, &f.st.step[d.i as usize].to_string(), top, f.p.on_accent, Align::Center);
    }
}

fn labels(f: &Frame, plan: &Plan, w: &mut Window, cx: &mut App) {
    let m = f.st.label_metrics;
    for &k in &plan.labels {
        let d = &plan.nodes[k as usize];
        let n = &f.st.nodes[d.i as usize];
        let full = d.role == Role::Hover || f.st.selected[d.i as usize];
        let (s, chars) = if full { (&n.label, f.st.full_len(d.i)) } else { (&f.st.short[d.i as usize], f.st.short_len(d.i)) };
        let [x0, y0, x1, y1] = label_place::bounds(d, chars, &m);
        let plate = Bounds::new(at(f.origin, [x0, y0]), size(px(x1 - x0), px(y1 - y0)));
        w.paint_quad(fill(plate, label_place::plate(f.p)).corner_radii(px(3.)));
        let below = point(f.origin.x + px(d.at[0]), f.origin.y + px(d.at[1] + d.r.max(1.) + label_place::GAP));
        text(w, cx, f.ink, s, below, label_place::ink(f.p, d.role, full), Align::Center);
    }
}
