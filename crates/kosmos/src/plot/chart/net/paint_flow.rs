//! Flussi animati sugli archi (`NetEdge::flow`) e distintivi sui nodi (`NetNode::badge`) di `NetGraph`. Il resto del
//! fotogramma è in `paint.rs`.

use std::f32::consts::FRAC_1_SQRT_2;

use gpui_kit::*;

use super::lod::RING_PX;
use super::paint::{Frame, at};
use super::scene::Role;
use crate::plot::render::{Align, text};

/// Raggio (px) di un impulso e di un distintivo senza testo; archi animati disegnati al più.
const PULSE_R: f32 = 2.6;
const BADGE_DOT: f32 = 4.5;
const MAX_FLOWS: usize = 600;

/// Inchiostro del testo di un distintivo su `float`: il tono, se regge il contrasto del testo piccolo (4,5:1), altrimenti `fg`
/// (il tono resta nel bordo). In athena `warn`, `ok` e `highlight` chiari stanno sotto.
pub(super) fn badge_ink(p: &crate::Palette, tone: crate::Tone) -> Hsla {
    let c = tone.color(p);
    if crate::tokens::contrast(c, p.float) >= 4.5 { c } else { p.fg }
}

/// Impulsi in viaggio su un arco con intensità `k` (0..1): da 1 a 3.
pub(super) fn pulses(k: f32) -> usize {
    1 + (k.clamp(0., 1.) * 2.).round() as usize
}

/// Frazioni del tratto visibile dell'arco (0 = bordo del nodo d'origine) dove stanno gli impulsi alla fase `phase`
/// (giri compiuti, solo la parte frazionaria conta): equidistanti e in avanti verso `to`; a fase 0 (movimento ridotto)
/// ognuno sta a metà del suo tratto, lontano dai nodi e dalla punta.
pub(super) fn pulse_at(phase: f32, j: usize, n: usize) -> f32 {
    (phase + (j as f32 + 0.5) / n as f32).rem_euclid(1.)
}

/// Impulsi `accent` lungo gli archi con flusso, fuori dai dischi dei nodi; gli archi fuori vista non si disegnano.
pub fn flows(f: &Frame, w: &mut Window) {
    let st = f.st;
    if st.flows.is_empty() || st.scene.plan.lod.is_none() {
        return;
    }
    let (size, zoom, pos, topo) = (st.size, st.cam.zoom, st.positions(), &st.scene.topo);
    let dim = st.scene.plan.hovering || st.scene.plan.isolated;
    let color = if dim { f.p.fg3 } else { f.p.accent };
    for fl in st.flows.iter().take(MAX_FLOWS) {
        let l = topo.links[fl.link as usize];
        let (a, b) = (st.cam.to_screen(size, pos[l.from as usize]), st.cam.to_screen(size, pos[l.to as usize]));
        if a[0].max(b[0]) < 0. || a[1].max(b[1]) < 0. || a[0].min(b[0]) > size[0] || a[1].min(b[1]) > size[1] {
            continue;
        }
        let (ra, rb) = (topo.radius[l.from as usize] * zoom, topo.radius[l.to as usize] * zoom);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy);
        let span = len - ra - rb;
        if span <= 2. * PULSE_R {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        let (n, lap) = (fl.pulses, fl.speed.map_or(f.phase, |v| v * f.secs));
        for j in 0..n {
            let s = ra + span * pulse_at(lap, j, n);
            let c = at(f.origin, [a[0] + ux * s, a[1] + uy * s]);
            let r = PULSE_R;
            let bounds = Bounds::new(point(c.x - px(r), c.y - px(r)), gpui_kit::size(px(2. * r), px(2. * r)));
            w.paint_quad(quad(bounds, r, color, px(0.), color, BorderStyle::Solid));
        }
    }
}

/// Distintivo in alto a destra del nodo: un punto del tono o una pastiglia con il testo nel tono, bordata del tono.
pub fn badges(f: &Frame, w: &mut Window, cx: &mut App) {
    let size = f32::from(f.ink.size);
    for d in f.st.scene.plan.nodes.iter().filter(|d| d.r >= RING_PX && d.role != Role::Dim) {
        let Some(b) = f.st.nodes[d.i as usize].badge.as_ref() else { continue };
        let color = b.tone.color(f.p);
        let off = d.r * FRAC_1_SQRT_2;
        let c = [d.at[0] + off, d.at[1] - off];
        if b.text.is_empty() {
            let r = BADGE_DOT;
            let bounds = Bounds::new(at(f.origin, [c[0] - r, c[1] - r]), gpui_kit::size(px(2. * r), px(2. * r)));
            w.paint_quad(quad(bounds, r, color, px(1.5), f.p.bg, BorderStyle::Solid));
            continue;
        }
        let h = size * 1.45;
        let wd = (b.text.chars().count() as f32 * size * 0.62 + h * 0.6).max(h);
        let x0 = c[0] - h / 2.;
        let bounds = Bounds::new(at(f.origin, [x0, c[1] - h / 2.]), gpui_kit::size(px(wd), px(h)));
        w.paint_quad(quad(bounds, h / 2., f.p.float, px(1.2), color, BorderStyle::Solid));
        text(w, cx, f.ink, &b.text, at(f.origin, [x0 + wd / 2., c[1] - size * 0.65]), badge_ink(f.p, b.tone), Align::Center);
    }
}
