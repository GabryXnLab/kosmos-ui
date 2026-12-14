//! Disegno dei modi e dei gruppi di `NetGraph`: gli anelli guida del modo radiale, le fasce dei livelli del modo `Tiers`,
//! la minimappa e il conteggio sugli archi aggregati dei gruppi chiusi (il resto del fotogramma è in `paint.rs`).

use gpui_kit::*;

use super::minimap::{self, H, MAX_DOTS, W};
use super::model::NetMode;
use super::paint::{Frame, at};
use crate::plot::render::{Align, text};

/// Sotto questo zoom il conteggio degli archi non si scrive (sarebbe rumore).
const COUNT_MIN_ZOOM: f32 = 0.3;
const MAX_COUNTS: usize = 60;
/// Un anello più grande (px sullo schermo) è fuori vista da ogni parte: non si disegna.
const MAX_RING_PX: f32 = 8_000.;

/// Un cerchio sottile per anello, centrato sul fuoco (l'origine del mondo); nel modo `Tiers` una linea per livello con
/// il nome sopra, attaccato al bordo sinistro.
pub fn guides(f: &Frame, w: &mut Window, cx: &mut App) {
    if matches!(f.st.mode(), NetMode::Tiers) {
        let size = f.st.size;
        for &(level, y) in &f.st.tiers {
            let sy = f.st.cam.to_screen(size, [0., y])[1];
            if sy < 0. || sy > size[1] {
                continue;
            }
            w.paint_quad(fill(Bounds::new(at(f.origin, [0., sy]), gpui_kit::size(px(size[0]), px(1.))), f.p.fg3.opacity(0.18)));
            if let Some(name) = f.st.tier_names.get(level as usize) {
                text(w, cx, f.ink, name, at(f.origin, [10., sy - f32::from(f.ink.size) * 1.3 - 3.]), f.p.fg3, Align::Left);
            }
        }
    }
    if !matches!(f.st.mode(), NetMode::Radial { .. }) {
        return;
    }
    let c = f.st.cam.to_screen(f.st.size, [0., 0.]);
    for &r in &f.st.rings {
        let r = r * f.st.cam.zoom;
        if r > MAX_RING_PX {
            continue;
        }
        let b = Bounds::new(point(f.origin.x + px(c[0] - r), f.origin.y + px(c[1] - r)), size(px(2. * r), px(2. * r)));
        w.paint_quad(quad(b, r, transparent_black(), px(1.), f.p.fg3.opacity(0.22), BorderStyle::Dashed));
    }
}

/// Il numero di archi originali a metà di ogni arco aggregato in vista.
pub fn counts(f: &Frame, w: &mut Window, cx: &mut App) {
    let (st, size) = (f.st, f.st.size);
    if st.cam.zoom < COUNT_MIN_ZOOM {
        return;
    }
    for (li, label) in st.agg.iter().take(MAX_COUNTS) {
        let l = st.scene.topo.links[*li as usize];
        let (a, b) = (st.cam.to_screen(size, st.positions()[l.from as usize]), st.cam.to_screen(size, st.positions()[l.to as usize]));
        let mid = [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
        if mid[0] < 0. || mid[1] < 0. || mid[0] > size[0] || mid[1] > size[1] {
            continue;
        }
        text(w, cx, f.ink, label, at(f.origin, mid), f.p.fg, Align::Center);
    }
}

/// Minimappa in basso a destra: un punto per nodo (al più `MAX_DOTS`), i nodi del cammino, della frontiera e selezionati
/// più grandi e colorati, e il rettangolo della vista.
pub fn minimap(f: &Frame, w: &mut Window) {
    let st = f.st;
    if !st.minimap || st.nodes.is_empty() {
        return;
    }
    let r = minimap::rect(st.size);
    let Some(map) = minimap::Map::new(st.positions(), &r) else { return };
    let panel = Bounds::new(at(f.origin, [r[0], r[1]]), size(px(W), px(H)));
    w.paint_quad(quad(panel, 8., f.p.float.opacity(0.92), px(1.), f.p.line_strong, BorderStyle::Solid));
    let dot = |c: [f32; 2], half: f32, color: Hsla, w: &mut Window| {
        w.paint_quad(fill(Bounds::new(at(f.origin, [c[0] - half, c[1] - half]), size(px(2. * half), px(2. * half))), color));
    };
    let n = st.nodes.len();
    let stride = minimap::stride(n);
    debug_assert!(n.div_ceil(stride) <= MAX_DOTS);
    for p in st.positions().iter().step_by(stride) {
        dot(map.to_map(*p), 0.9, f.p.fg3.opacity(0.7), w);
    }
    for (i, p) in st.positions().iter().enumerate() {
        let (color, half) = if st.step[i] > 0 {
            (f.p.highlight, 2.2)
        } else if st.selected[i] {
            (f.p.accent, 2.2)
        } else if st.nodes[i].frontier {
            (f.p.accent, 1.6)
        } else {
            continue;
        };
        dot(map.to_map(*p), half, color, w);
    }
    let (lo, hi) = st.cam.world_rect(st.size);
    let (a, b) = (map.to_map(lo), map.to_map(hi));
    let (x0, y0, x1, y1) = (a[0].clamp(r[0], r[2]), a[1].clamp(r[1], r[3]), b[0].clamp(r[0], r[2]), b[1].clamp(r[1], r[3]));
    let view = Bounds::new(at(f.origin, [x0, y0]), size(px((x1 - x0).max(2.)), px((y1 - y0).max(2.))));
    w.paint_quad(quad(view, 2., f.p.accent.opacity(0.12), px(1.2), f.p.accent, BorderStyle::Solid));
}
