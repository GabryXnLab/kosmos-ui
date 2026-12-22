//! Primitive di pittura per canvas e grafici di un'app (scene, miniature, rette reali). I colori sono dati del
//! chiamante (colori di scena) oppure token passati da lui: qui non si sceglie nessun colore.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::render::inside;
use crate::Kosmos;

/// Spezzata di colore e spessore dati (grafici e miniature di scena).
pub fn stroke(window: &mut Window, pts: &[Point<Pixels>], color: Hsla, width: f32) {
    if pts.len() < 2 {
        return;
    }
    let mut b = PathBuilder::stroke(px(width));
    b.add_polygon(pts, false);
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

/// Lunghezze (px) di un trattino e dello spazio fra due trattini: costanti allo zoom perché
/// la spezzata arriva già in pixel.
const DASH: f32 = 8.;
const GAP: f32 = 5.;

/// Spezza una spezzata in trattini alternati (`dash` acceso, `gap` spento); il motivo prosegue
/// attraverso i vertici. Ogni trattino è una spezzata di almeno due punti.
pub fn dash_polyline(pts: &[(f32, f32)], dash: f32, gap: f32) -> Vec<Vec<(f32, f32)>> {
    dash_within(pts, dash, gap, None)
}

/// Oltre questi motivi in un solo segmento senza ritaglio (milioni di pixel) il segmento si salta.
const MAX_CYCLES: f64 = 1e6;

/// [`dash_polyline`] senza costruire i trattini fuori da `clip`: contano solo per la fase del motivo.
fn dash_within(pts: &[(f32, f32)], dash: f32, gap: f32, clip: Option<Bounds<Pixels>>) -> Vec<Vec<(f32, f32)>> {
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    if pts.len() < 2 || dash <= 0. || gap <= 0. {
        return out;
    }
    let (dash, gap) = (f64::from(dash), f64::from(gap));
    let cycle = dash + gap;
    let mut on = true;
    let mut left = dash;
    let mut cur: Vec<(f32, f32)> = vec![pts[0]];
    for w in pts.windows(2) {
        let a = [f64::from(w[0].0), f64::from(w[0].1)];
        let d = [f64::from(w[1].0) - a[0], f64::from(w[1].1) - a[1]];
        let len = d[0].hypot(d[1]);
        if len <= f64::from(f32::EPSILON) {
            continue;
        }
        if !len.is_finite() || (clip.is_none() && len / cycle > MAX_CYCLES) {
            cur = if on { vec![w[1]] } else { Vec::new() };
            continue;
        }
        let (from, to) = match clip {
            Some(c) => inside(a, d, len, c).unwrap_or((len, len)),
            None => (0., len),
        };
        let mut pos = 0.;
        while len - pos > left {
            // Oltre la precisione di `f64` non si avanza più.
            if pos + left <= pos {
                break;
            }
            pos += left;
            let t = pos / len;
            let p = ((a[0] + d[0] * t) as f32, (a[1] + d[1] * t) as f32);
            if on {
                cur.push(p);
                out.push(std::mem::take(&mut cur));
                let next = if pos < from { from } else if pos > to { len } else { pos };
                pos += ((next - pos) / cycle).floor() * cycle;
            } else {
                cur = vec![p];
            }
            on = !on;
            left = if on { dash } else { gap };
        }
        left = (left - (len - pos)).max(0.);
        if on {
            cur.push(w[1]);
        }
    }
    if on && cur.len() >= 2 {
        out.push(cur);
    }
    out
}

/// Come [`stroke`], ma tratteggiata se `dashed`.
pub fn stroke_styled(window: &mut Window, pts: &[Point<Pixels>], color: Hsla, width: f32, dashed: bool) {
    if !dashed {
        return stroke(window, pts, color, width);
    }
    let raw: Vec<(f32, f32)> = pts.iter().map(|p| (f32::from(p.x), f32::from(p.y))).collect();
    // Lo spessore sporge dal trattino: quelli appena fuori dal bordo si vedono.
    let clip = window.content_mask().bounds.dilate(px(width));
    for seg in dash_within(&raw, DASH, GAP, Some(clip)) {
        let seg: Vec<Point<Pixels>> = seg.into_iter().map(|(x, y)| point(px(x), px(y))).collect();
        stroke(window, &seg, color, width);
    }
}

/// Poligono pieno (convesso o no) di colore dato.
pub fn fill_polygon(window: &mut Window, pts: &[Point<Pixels>], color: Hsla) {
    if pts.len() < 3 {
        return;
    }
    let mut b = PathBuilder::fill();
    b.add_polygon(pts, true);
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

/// Freccia da `from` a `to` con la punta in `to`; sotto i 2 px non si disegna.
pub fn arrow(window: &mut Window, from: Point<Pixels>, to: Point<Pixels>, color: Hsla, width: f32) {
    let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
    let len = dx.hypot(dy);
    if len < 2. {
        return;
    }
    let (ux, uy) = (dx / len, dy / len);
    let head = (len * 0.4).min(9.);
    let wing = |s: f32| point(to.x - px(ux * head - s * uy * head * 0.5), to.y - px(uy * head + s * ux * head * 0.5));
    stroke(window, &[from, to], color, width);
    stroke(window, &[wing(1.), to, wing(-1.)], color, width);
}

/// Testo di una riga con l'angolo in alto a sinistra in `origin`; `right` lo allinea a destra di `origin`.
pub fn label(window: &mut Window, cx: &mut App, text: &str, origin: Point<Pixels>, size: Pixels, color: Hsla, right: bool) {
    if text.is_empty() {
        return;
    }
    let style = window.text_style();
    let run = TextRun { len: text.len(), font: style.font(), color, background_color: None, underline: None, strikethrough: None };
    let line = window.text_system().shape_line(text.to_string().into(), size, &[run], None);
    let origin = if right { point(origin.x - line.width, origin.y) } else { origin };
    let _ = line.paint(origin, size * 1.3, TextAlign::Left, None, window, cx);
}

/// Punto pieno (quadratino) centrato in `at`.
pub fn dot(window: &mut Window, at: Point<Pixels>, side: f32, color: Hsla) {
    let half = px(side / 2.);
    window.paint_quad(fill(Bounds::new(point(at.x - half, at.y - half), size(px(side), px(side))), color));
}

/// Estremo di un intervallo sulla retta reale: pieno se incluso, vuoto se escluso (colore d'accento).
pub fn endpoint(side: f32, filled: bool, cx: &App) -> Div {
    let p = *Kosmos::get(cx).palette();
    let d = div().w(px(side)).h(px(side)).rounded_full().border_2().border_color(p.accent);
    if filled { d.bg(p.accent) } else { d.bg(p.surface) }
}

/// Tratto di soluzione sulla retta reale (colore d'accento).
pub fn span_bar(thickness: f32, cx: &App) -> Div {
    div().h(px(thickness)).rounded_full().bg(Kosmos::get(cx).palette().accent)
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, point, px, size};

    use super::dash_polyline;

    fn len(seg: &[(f32, f32)]) -> f32 {
        seg.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
    }

    #[test]
    fn straight_line_alternates_dash_and_gap() {
        let d = dash_polyline(&[(0., 0.), (30., 0.)], 8., 5.);
        // trattini a 0-8, 13-21, 26-30
        assert_eq!(d.len(), 3);
        assert!((len(&d[0]) - 8.).abs() < 1e-4 && (len(&d[1]) - 8.).abs() < 1e-4);
        assert!((d[1][0].0 - 13.).abs() < 1e-4);
        assert!((len(&d[2]) - 4.).abs() < 1e-4);
    }

    #[test]
    fn pattern_continues_across_vertices() {
        let d = dash_polyline(&[(0., 0.), (5., 0.), (5., 20.)], 8., 5.);
        // il primo trattino gira l'angolo: 5 + 3 px, poi spazio fino a y=8+5
        assert!((len(&d[0]) - 8.).abs() < 1e-4);
        assert_eq!(d[0].len(), 3);
        assert!((d[1][0].1 - 8.).abs() < 1e-4);
        assert!(d.iter().all(|s| s.len() >= 2));
    }

    #[test]
    fn short_or_degenerate_lines() {
        assert!(dash_polyline(&[(0., 0.)], 8., 5.).is_empty());
        let one = dash_polyline(&[(0., 0.), (3., 0.)], 8., 5.);
        assert_eq!(one, vec![vec![(0., 0.), (3., 0.)]]);
    }

    #[test]
    fn a_line_far_beyond_the_canvas_ends() {
        // Lunghezza infinita in `f32`: il tratto si salta, il resto si disegna.
        let d = dash_polyline(&[(-3e38, 0.), (3e38, 0.), (3e38, 0.)], 8., 5.);
        assert!(d.is_empty(), "{}", d.len());
    }

    #[test]
    fn only_the_visible_dashes_are_built_and_they_are_the_same() {
        let clip = Bounds::new(point(px(0.), px(0.)), size(px(300.), px(200.)));
        let line = [(-1000., 10.), (150., 40.), (160., 90.), (40_000., 95.)];
        let all = super::dash_polyline(&line, 8., 5.);
        let seen = super::dash_within(&line, 8., 5., Some(clip));
        let hit = |d: &Vec<(f32, f32)>| d.iter().any(|p| (0. ..=300.).contains(&p.0));
        let close = |a: &[(f32, f32)], b: &[(f32, f32)]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05);
        let expected: Vec<_> = all.iter().filter(|d| hit(d)).collect();
        assert!(seen.len() < expected.len() + 8 && all.len() > 3000, "{} su {}", seen.len(), all.len());
        for d in expected {
            assert!(seen.iter().any(|s| close(s, d)), "manca {d:?}");
        }
        assert!(super::dash_within(&[(0., 5.), (2e7, 5.)], 8., 5., Some(clip)).len() < 30);
    }
}
