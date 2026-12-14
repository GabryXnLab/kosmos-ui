//! Primitive di pittura per canvas e grafici di un'app (scene, miniature, rette reali). I colori sono dati del
//! chiamante (colori di scena) oppure token passati da lui: qui non si sceglie nessun colore.

use gpui_kit::prelude::*;
use gpui_kit::*;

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
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    if pts.len() < 2 || dash <= 0. || gap <= 0. {
        return out;
    }
    let mut on = true;
    let mut left = dash;
    let mut cur: Vec<(f32, f32)> = vec![pts[0]];
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        if len <= f32::EPSILON {
            continue;
        }
        let mut pos = 0.;
        while len - pos > left {
            pos += left;
            let t = pos / len;
            let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            if on {
                cur.push(p);
                out.push(std::mem::take(&mut cur));
            } else {
                cur = vec![p];
            }
            on = !on;
            left = if on { dash } else { gap };
        }
        left -= len - pos;
        if on {
            cur.push(b);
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
    for seg in dash_polyline(&raw, DASH, GAP) {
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
}

