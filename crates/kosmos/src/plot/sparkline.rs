//! Sparkline: andamento piccolo, senza assi. Di base area tenue piatta sotto la linea; `.area()` la fa a gradiente
//! (.30 → 0) e `.end_dot()` evidenzia l'ultimo punto. Un NaN interrompe la linea. Con molti punti si riduce a
//! minimo e massimo per colonna di pixel (`chart::spark_geom`), quindi il costo dipende dalla larghezza.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::chart::spark_geom::{reduce, smooth};
use crate::{Kosmos, Tone};

/// Opacità del gradiente in cima all'area; in fondo è 0.
const FILL_TOP: f32 = 0.30;
const DOT: f32 = 3.5;

/// `(min, max)` dei valori finiti, `None` se non ce ne sono.
fn finite_extent(values: &[(usize, f64)]) -> Option<(f64, f64)> {
    values.iter().map(|p| p.1).filter(|v| v.is_finite()).fold(None, |a, v| match a {
        None => Some((v, v)),
        Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
    })
}

/// Posizione normalizzata (0 = basso, 1 = alto) di `v` nell'estensione; un andamento piatto sta a metà.
fn level(v: f64, (lo, hi): (f64, f64)) -> f32 {
    if hi > lo { ((v - lo) / (hi - lo)) as f32 } else { 0.5 }
}

#[derive(IntoElement)]
pub struct Sparkline {
    values: Arc<[f64]>,
    tone: Tone,
    series: Option<usize>,
    height: Pixels,
    gradient: bool,
    end_dot: bool,
}

impl Sparkline {
    pub fn new(values: Arc<[f64]>) -> Self {
        Self { values, tone: Tone::Accent, series: None, height: px(36.), gradient: false, end_dot: false }
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Tinta `series(i)` della palette (categoria, serie) al posto del tono.
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    pub fn height(mut self, h: Pixels) -> Self {
        self.height = h;
        self
    }

    /// Area a gradiente (.30 → 0) al posto di quella piatta tenue.
    pub fn area(mut self) -> Self {
        self.gradient = true;
        self
    }

    /// Pallino sull'ultimo punto.
    pub fn end_dot(mut self) -> Self {
        self.end_dot = true;
        self
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let color = self.series.map_or_else(|| self.tone.color(&p), |i| p.series(i));
        let soft = p.soft(color);
        let (values, gradient, end_dot) = (self.values, self.gradient, self.end_dot);
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                // Margine interno: il pallino finale e il tratto non toccano il bordo del riquadro.
                let (pad_x, pad_y) = if end_dot { (px(DOT + 1.5), px(DOT + 1.5)) } else { (px(2.), px(2.)) };
                let (iw, ih) = (b.size.width - pad_x * 2., b.size.height - pad_y * 2.);
                let pts = reduce(&values, f32::from(iw).ceil().max(1.) as usize);
                let Some(ext) = finite_extent(&pts) else { return };
                let n = values.len();
                let at = |i: usize, v: f64| {
                    let fx = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.5 };
                    (f32::from(b.origin.x + pad_x + iw * fx), f32::from(b.origin.y + pad_y + ih * (1. - level(v, ext))))
                };
                // Riempimento fino al fondo del riquadro, sfumato in verticale fino al trasparente.
                let base = f32::from(b.origin.y + b.size.height);
                let fill_paint = if gradient {
                    linear_gradient(180., linear_color_stop(color.opacity(FILL_TOP), 0.), linear_color_stop(color.opacity(0.), 1.))
                } else {
                    soft.into()
                };
                // Pochi punti: curva liscia; tanti (più di uno ogni 3 px) restano com'è, il minimo e il massimo per colonna.
                let per_seg = |run: &[(f32, f32)]| {
                    let span = run.last().map_or(0., |l| l.0 - run[0].0) / run.len().max(2).saturating_sub(1) as f32;
                    ((span / 3.).floor() as usize).clamp(1, 12)
                };
                let mut run: Vec<(f32, f32)> = Vec::new();
                let mut last = None;
                let flush = |run: &mut Vec<(f32, f32)>, w: &mut Window, last: &mut Option<Point<Pixels>>| {
                    let pt = |q: &(f32, f32)| point(px(q.0), px(q.1));
                    if run.len() >= 2 {
                        let curve = smooth(run, per_seg(run));
                        let mut area = PathBuilder::fill();
                        area.move_to(point(px(curve[0].0), px(base)));
                        curve.iter().for_each(|q| area.line_to(pt(q)));
                        area.line_to(point(px(curve[curve.len() - 1].0), px(base)));
                        area.close();
                        if let Ok(path) = area.build() {
                            w.paint_path(path, fill_paint);
                        }
                        let mut line = PathBuilder::stroke(px(2.));
                        line.move_to(pt(&curve[0]));
                        curve[1..].iter().for_each(|q| line.line_to(pt(q)));
                        if let Ok(path) = line.build() {
                            w.paint_path(path, color);
                        }
                    } else if let Some(q) = run.first() {
                        w.paint_quad(fill(Bounds::new(point(px(q.0 - 1.5), px(q.1 - 1.5)), size(px(3.), px(3.))), color));
                    }
                    if let Some(q) = run.last() {
                        *last = Some(pt(q));
                    }
                    run.clear();
                };
                for &(i, v) in &pts {
                    if v.is_finite() {
                        run.push(at(i, v));
                    } else {
                        flush(&mut run, w, &mut last);
                    }
                }
                flush(&mut run, w, &mut last);
                if let (true, Some(q)) = (end_dot, last) {
                    let r = px(DOT);
                    w.paint_quad(quad(Bounds::new(point(q.x - r, q.y - r), size(r * 2., r * 2.)), r, color, px(1.5), p.surface, BorderStyle::default()));
                }
            },
        )
        .w_full()
        .h(self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::{finite_extent, level};

    #[test]
    fn extent_ignores_non_finite() {
        assert_eq!(finite_extent(&[(0, 1.), (1, f64::NAN), (2, 5.), (3, f64::INFINITY), (4, -2.)]), Some((-2., 5.)));
        assert_eq!(finite_extent(&[(0, f64::NAN)]), None);
        assert_eq!(finite_extent(&[]), None);
    }

    #[test]
    fn level_is_normalized_and_flat_is_centered() {
        assert_eq!(level(5., (0., 10.)), 0.5);
        assert_eq!(level(10., (0., 10.)), 1.);
        assert_eq!(level(3., (3., 3.)), 0.5);
    }
}
