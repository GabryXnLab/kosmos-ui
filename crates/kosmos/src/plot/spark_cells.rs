//! Varianti a celle della sparkline: `SparkBars` (n barre, es. 7 giornaliere) e `SparkStrip` (n celle sì/no o a
//! intensità, es. 14 giorni). Stesse regole di `Sparkline`: nessun asse, colore dal tono o dalla serie, usabili nello
//! `slot` di `MetricTile` o con `trend_bars`/`trend_strip`. Disegnano quadrati arrotondati: nessun percorso, nessuna
//! allocazione per fotogramma.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, Palette, Tone};

/// Altezza minima di una barra: un valore piccolo o nullo si vede comunque.
const MIN_BAR: f32 = 4.;
/// Opacità delle barre non evidenziate e delle celle accese ma non l'ultima.
const DIM_BAR: f32 = 0.62;
const DIM_CELL: f32 = 0.72;

/// Spazio fra le celle: quello di riferimento, ristretto se la larghezza è poca.
fn gap_for(width: f32, n: usize, wanted: f32) -> f32 {
    if n < 2 { 0. } else { wanted.min(width / (n as f32 * 3.)) }
}

/// Altezze delle barre in px: proporzionali al valore sul massimo, mai sotto `MIN_BAR`; un valore ignoto (NaN) è una barra
/// minima «da venire».
pub fn bar_heights(values: &[f64], max_h: f32) -> Vec<f32> {
    let mx = values.iter().copied().filter(|v| v.is_finite()).fold(0f64, |a, v| a.max(v.abs()));
    values.iter().map(|v| if v.is_finite() && mx > 0. { ((max_h as f64 * v.abs() / mx) as f32).max(MIN_BAR) } else { MIN_BAR }).collect()
}

/// Indice della barra evidenziata di base: l'ultimo valore noto.
fn last_known(values: &[f64]) -> Option<usize> {
    values.iter().rposition(|v| v.is_finite())
}

/// Opacità di una cella accesa con intensità `v` (0-1); l'ultima, se evidenziata, è piena.
pub fn cell_opacity(v: f64, last: bool) -> f32 {
    if last { 1. } else { 0.35 + (DIM_CELL - 0.35) * v.clamp(0., 1.) as f32 }
}

fn tint(tone: Tone, series: Option<usize>, p: &Palette) -> Hsla {
    series.map_or_else(|| tone.color(p), |i| p.series(i))
}

/// Barre affiancate, una per valore: `SparkBars::new(Arc::from([2., 5., 3.]))`. `f64::NAN` = giorno che deve ancora
/// venire (barra minima neutra).
#[derive(IntoElement)]
pub struct SparkBars {
    values: Arc<[f64]>,
    tone: Tone,
    series: Option<usize>,
    height: Pixels,
    highlight: Option<usize>,
}

impl SparkBars {
    pub fn new(values: Arc<[f64]>) -> Self {
        Self { values, tone: Tone::Accent, series: None, height: px(46.), highlight: None }
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Tinta `series(i)` della palette al posto del tono.
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    pub fn height(mut self, h: Pixels) -> Self {
        self.height = h;
        self
    }

    /// Barra a piena opacità (le altre al 62 %); senza, l'ultima con un valore noto («oggi»).
    pub fn highlight(mut self, i: usize) -> Self {
        self.highlight = Some(i);
        self
    }
}

impl RenderOnce for SparkBars {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let color = tint(self.tone, self.series, &p);
        let hi = self.highlight.or_else(|| last_known(&self.values));
        let values = self.values;
        let r = k.theme.shape.r_xs * 0.45;
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let n = values.len();
                if n == 0 {
                    return;
                }
                let gap = gap_for(f32::from(b.size.width), n, 5.);
                let bw = (f32::from(b.size.width) - gap * (n - 1) as f32) / n as f32;
                let heights = bar_heights(&values, f32::from(b.size.height) - 6.);
                for (i, (v, h)) in values.iter().zip(heights).enumerate() {
                    let known = v.is_finite();
                    let fill_color = if !known { p.press } else if Some(i) == hi { color } else { color.opacity(DIM_BAR) };
                    let x = f32::from(b.origin.x) + i as f32 * (bw + gap);
                    let y = f32::from(b.origin.y + b.size.height) - h;
                    w.paint_quad(fill(Bounds::new(point(px(x), px(y)), size(px(bw), px(h))), fill_color).corner_radii(r.min(px(bw / 2.)).min(px(h / 2.))));
                }
            },
        )
        .w_full()
        .h(self.height)
    }
}

/// Striscia di celle, una per valore (0 = spenta, tratteggiata; fino a 1 = intensità): `SparkStrip::new(giorni)`.
#[derive(IntoElement)]
pub struct SparkStrip {
    values: Arc<[f64]>,
    tone: Tone,
    series: Option<usize>,
    height: Pixels,
    highlight_last: bool,
}

impl SparkStrip {
    pub fn new(values: Arc<[f64]>) -> Self {
        Self { values, tone: Tone::Accent, series: None, height: px(46.), highlight_last: true }
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    /// Altezza del riquadro; le celle ne occupano la parte centrale (altezza meno 20 px).
    pub fn height(mut self, h: Pixels) -> Self {
        self.height = h;
        self
    }

    /// L'ultima cella, se accesa, a piena opacità («oggi»); di base sì.
    pub fn highlight_last(mut self, on: bool) -> Self {
        self.highlight_last = on;
        self
    }
}

impl RenderOnce for SparkStrip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let color = tint(self.tone, self.series, &p);
        let (values, last_full) = (self.values, self.highlight_last);
        let r = k.theme.shape.r_xs * 0.55;
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let n = values.len();
                if n == 0 {
                    return;
                }
                let gap = gap_for(f32::from(b.size.width), n, 4.);
                let cw = (f32::from(b.size.width) - gap * (n - 1) as f32) / n as f32;
                let ch = (f32::from(b.size.height) - 20.).max(8.);
                let y = f32::from(b.origin.y) + (f32::from(b.size.height) - ch) / 2.;
                for (i, v) in values.iter().enumerate() {
                    let on = v.is_finite() && *v > 0.;
                    let bounds = Bounds::new(point(px(f32::from(b.origin.x) + i as f32 * (cw + gap)), px(y)), size(px(cw), px(ch)));
                    let radius = r.min(px(cw / 2.));
                    if on {
                        w.paint_quad(fill(bounds, color.opacity(cell_opacity(*v, last_full && i == n - 1))).corner_radii(radius));
                    } else {
                        w.paint_quad(quad(bounds, radius, p.raised, px(1.), p.line_strong, BorderStyle::Dashed));
                    }
                }
            },
        )
        .w_full()
        .h(self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::{bar_heights, cell_opacity, gap_for, last_known};

    #[test]
    fn bars_scale_to_the_maximum_with_a_floor() {
        let h = bar_heights(&[0., 5., 10., f64::NAN], 40.);
        assert_eq!(h, vec![4., 20., 40., 4.]);
        assert_eq!(bar_heights(&[0., 0.], 40.), vec![4., 4.]);
        assert!(bar_heights(&[], 40.).is_empty());
    }

    #[test]
    fn highlight_defaults_to_the_last_known_value() {
        assert_eq!(last_known(&[1., 2., f64::NAN, f64::NAN]), Some(1));
        assert_eq!(last_known(&[f64::NAN]), None);
    }

    #[test]
    fn cells_dim_with_intensity_and_last_is_full() {
        assert_eq!(cell_opacity(1., true), 1.);
        assert!((cell_opacity(1., false) - 0.72).abs() < 1e-6);
        assert!(cell_opacity(0.2, false) < cell_opacity(0.8, false));
        assert!((0.35..=0.72).contains(&cell_opacity(0., false)) && (0.35..=0.72).contains(&cell_opacity(9., false)));
    }

    #[test]
    fn gap_shrinks_in_narrow_boxes() {
        assert_eq!(gap_for(300., 7, 5.), 5.);
        assert!(gap_for(30., 14, 4.) < 1.);
        assert_eq!(gap_for(30., 1, 4.), 0.);
    }
}
