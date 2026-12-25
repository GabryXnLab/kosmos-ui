//! Calcolo puro dei grafici ad aree e a linee: scale dati→pixel, dominio «bello», aggancio del mirino, curva monotona.

use super::super::decimate::decimate_minmax;
use super::super::series::{Range, Series};
use super::super::ticks::{nice_ticks, step_decimals, tick_step};

/// Mappa lineare fra un intervallo di dati e un intervallo di pixel (anche invertito: l'asse y cresce verso l'alto).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub data: Range,
    pub px: (f32, f32),
}

impl Scale {
    pub fn to_px(&self, v: f64) -> f32 {
        // Un valore ignoto resta ignoto (riferimenti, non va disegnato a metà asse). Per tutto il resto il risultato è
        // finito, perché il tracciatore va in panico su un punto che non lo è: le serie filtrano già i loro NaN.
        if v.is_nan() {
            return f32::NAN;
        }
        let t = fraction_of(v, self.data);
        if t.is_nan() {
            return (self.px.0 + self.px.1) * 0.5;
        }
        self.px.0 + t.clamp(-1e30, 1e30) as f32 * (self.px.1 - self.px.0)
    }

    pub fn to_data(&self, p: f32) -> f64 {
        let span = self.px.1 - self.px.0;
        if span == 0. {
            return self.data.0;
        }
        self.data.0 + f64::from((p - self.px.0) / span) * (self.data.1 - self.data.0)
    }
}

/// Dove sta `v` in `[lo, hi]`, 0 e 1 agli estremi; NaN se l'intervallo è nullo o non finito. A metà valore: l'ampiezza di
/// due estremi enormi e opposti supererebbe `f64`.
pub(crate) fn fraction_of(v: f64, (lo, hi): Range) -> f64 {
    if hi == lo || !lo.is_finite() || !hi.is_finite() {
        return f64::NAN;
    }
    if (hi - lo).is_finite() { (v - lo) / (hi - lo) } else { (v * 0.5 - lo * 0.5) / (hi * 0.5 - lo * 0.5) }
}

/// Estremi esterni «belli» di `[lo, hi]`: multipli del passo 1-2-5 delle tacche, così il primo e l'ultimo valore
/// dell'asse sono tacche. Intervallo degenere o non finito: un margine attorno al valore.
pub fn nice_domain(lo: f64, hi: f64, max_ticks: usize) -> (Range, f64) {
    if !lo.is_finite() || !hi.is_finite() {
        return ((0., 1.), 0.);
    }
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
    let step = tick_step(&nice_ticks(lo, hi, max_ticks));
    if step <= 0. || !step.is_finite() {
        let pad = if hi == lo { lo.abs().max(1.) * 0.5 } else { (hi - lo) * 0.5 };
        return (((lo - pad).max(f64::MIN), (hi + pad).min(f64::MAX)), 0.);
    }
    let tol = step * 1e-9;
    let (a, b) = (((lo + tol) / step).floor() * step, ((hi - tol) / step).ceil() * step);
    ((a.max(f64::MIN), b.min(f64::MAX)), step)
}

const MAX_TICKS: f64 = 1000.;

/// Tacche a multipli di `step` dentro `[lo, hi]` (il passo del dominio «bello», che è un multiplo del passo 1-2-5).
pub fn ticks_every((lo, hi): Range, step: f64) -> Vec<f64> {
    if step <= 0. || !step.is_finite() || !(hi - lo).is_finite() {
        return Vec::new();
    }
    // Un passo imposto troppo fitto per il dominio (giorni su un asse in secondi) si dirada a un suo multiplo.
    let step = step * ((hi - lo) / step / MAX_TICKS).ceil().max(1.);
    let tol = step * 1e-9;
    let scale = 10f64.powi(step_decimals(step));
    // A ridosso di ±`f64::MAX` la tolleranza darebbe un infinito, cioè miliardi di miliardi di tacche.
    let (first, last) = (((lo - tol).max(f64::MIN) / step).ceil() as i64, ((hi + tol).min(f64::MAX) / step).floor() as i64);
    (first..=last).map(|k| (k as f64 * step * scale).round() / scale + 0.).collect()
}

/// Estremi dei valori finiti di una serie di coordinate, `None` se non ce n'è nessuno.
pub fn extent(values: impl Iterator<Item = f64>) -> Option<Range> {
    values.filter(|v| v.is_finite()).fold(None, |a, v| match a {
        None => Some((v, v)),
        Some((lo, hi)) => Some((lo.min(v), hi.max(v))),
    })
}

/// La x di un punto dei dati più vicina a `x`, fra tutte le serie date (ognuna con `xs` crescenti).
pub fn snap_x(all_xs: &[&[f64]], x: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for xs in all_xs {
        let i = xs.partition_point(|&v| v < x);
        for j in [i.checked_sub(1), Some(i)].into_iter().flatten() {
            if let Some(&v) = xs.get(j).filter(|v| v.is_finite())
                && best.is_none_or(|b| (v - x).abs() < (b - x).abs())
            {
                best = Some(v);
            }
        }
    }
    best
}

/// Valore della serie in `x`: il punto se c'è, altrimenti interpolazione fra i vicini; `None` fuori dai dati o su un
/// punto ignoto (NaN: interruzione della linea).
pub fn value_at(xs: &[f64], ys: &[f64], x: f64) -> Option<f64> {
    let n = xs.len().min(ys.len());
    let i = xs[..n].partition_point(|&v| v < x);
    let at = |j: usize| (xs[j], ys[j]);
    if i < n && xs[i] == x {
        return Some(ys[i]).filter(|v| v.is_finite());
    }
    if i == 0 || i == n {
        return None;
    }
    let ((xa, ya), (xb, yb)) = (at(i - 1), at(i));
    if !ya.is_finite() || !yb.is_finite() {
        return None;
    }
    Some(ya + (yb - ya) * (x - xa) / (xb - xa))
}

/// Tratti continui di una serie in pixel locali all'area: ogni NaN interrompe il tratto. Oltre due punti per colonna
/// di pixel la serie si decima (minimo e massimo per colonna), quindi il costo dipende dalla larghezza, non dai dati.
pub fn runs(s: &Series, x: &Scale, y: &Scale, columns: usize) -> Vec<Vec<(f32, f32)>> {
    let mut out: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut run: Vec<(f32, f32)> = Vec::new();
    for (px, py) in decimate_minmax(&s.xs, &s.ys, x.data, columns) {
        if py.is_finite() && px.is_finite() {
            run.push((x.to_px(px), y.to_px(py)));
        } else if !run.is_empty() {
            out.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        out.push(run);
    }
    out
}

/// Punti di controllo delle curve cubiche monotone (Fritsch-Carlson) che passano per `pts`: la curva non supera mai
/// i valori dei punti, quindi non inventa picchi fra due misure. Un elemento per segmento: `[c1, c2]`.
pub fn monotone_controls(pts: &[(f32, f32)]) -> Vec<[(f32, f32); 2]> {
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let dx: Vec<f32> = pts.windows(2).map(|w| w[1].0 - w[0].0).collect();
    let slope: Vec<f32> = pts.windows(2).zip(&dx).map(|(w, d)| if *d == 0. { 0. } else { (w[1].1 - w[0].1) / d }).collect();
    let mut m = vec![0f32; n];
    m[0] = slope[0];
    m[n - 1] = slope[n - 2];
    for i in 1..n - 1 {
        m[i] = if slope[i - 1] * slope[i] <= 0. { 0. } else { (slope[i - 1] + slope[i]) * 0.5 };
    }
    for i in 0..n - 1 {
        if slope[i] == 0. {
            (m[i], m[i + 1]) = (0., 0.);
            continue;
        }
        let (a, b) = (m[i] / slope[i], m[i + 1] / slope[i]);
        let h = a.hypot(b);
        if h > 3. {
            let t = 3. / h;
            (m[i], m[i + 1]) = (t * a * slope[i], t * b * slope[i]);
        }
    }
    (0..n - 1)
        .map(|i| {
            let d = dx[i] / 3.;
            [(pts[i].0 + d, pts[i].1 + m[i] * d), (pts[i + 1].0 - d, pts[i + 1].1 - m[i + 1] * d)]
        })
        .collect()
}

/// Allineamento dell'etichetta di una tacca x: la prima a sinistra e l'ultima a destra del bordo, le altre al centro
/// (restano dentro il riquadro del grafico).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSide {
    Start,
    Middle,
    End,
}

pub fn tick_side(v: f64, (lo, hi): Range) -> TickSide {
    let tol = (hi - lo).abs() * 1e-9;
    if (v - lo).abs() <= tol {
        TickSide::Start
    } else if (v - hi).abs() <= tol {
        TickSide::End
    } else {
        TickSide::Middle
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_value_stays_unknown() {
        // Riferimenti e barre passano da qui: un NaN non deve diventare un valore a metà asse.
        assert!(Scale { data: (0., 100.), px: (200., 0.) }.to_px(f64::NAN).is_nan());
    }

    #[test]
    fn unknown_stays_unknown_on_degenerate_domains_too() {
        for data in [(3., 3.), (f64::NAN, 1.), (0., f64::INFINITY), (0., 1.)] {
            assert!(Scale { data, px: (0., 10.) }.to_px(f64::NAN).is_nan(), "{data:?}");
        }
        for data in [(f64::NAN, 1.), (0., f64::INFINITY), (f64::NEG_INFINITY, 0.), (2., 2.)] {
            assert!(fraction_of(1., data).is_nan(), "{data:?}");
        }
    }

    #[test]
    fn scale_maps_both_ways_with_inverted_pixels() {
        let y = Scale { data: (0., 100.), px: (200., 0.) };
        assert_eq!(y.to_px(0.), 200.);
        assert_eq!(y.to_px(100.), 0.);
        assert_eq!(y.to_px(25.), 150.);
        assert!((y.to_data(150.) - 25.).abs() < 1e-9);
        assert_eq!(Scale { data: (3., 3.), px: (0., 10.) }.to_px(3.), 5.);
    }

    #[test]
    fn nice_domain_ends_on_ticks() {
        assert_eq!(nice_domain(3., 97., 5).0, (0., 100.));
        assert_eq!(nice_domain(0., 100., 5).0, (0., 100.));
        let ((lo, hi), step) = nice_domain(12.3, 47.9, 5);
        assert!(lo <= 12.3 && hi >= 47.9 && lo % 10. == 0. && hi % 10. == 0. && step == 10., "{lo} {hi}");
        let ((lo, hi), step) = nice_domain(5., 5., 5);
        assert!(lo < 5. && hi > 5. && step == 0.);
        assert_eq!(nice_domain(f64::NAN, 1., 5), ((0., 1.), 0.));
        let ((lo, hi), step) = nice_domain(38., 118., 5);
        assert_eq!(ticks_every((lo, hi), step).len(), ((hi - lo) / step) as usize + 1);
    }

    #[test]
    fn nice_domain_stays_finite_near_the_limits_of_f64() {
        let m = f64::MAX;
        for (lo, hi) in [(-m, m), (0., m), (-m, 0.), (m, m), (-m, -m), (m * 0.9, m)] {
            let ((a, b), step) = nice_domain(lo, hi, 5);
            assert!(a.is_finite() && b.is_finite() && a <= lo && b >= hi, "{lo} {hi} → {a} {b} {step}");
            let t = ticks_every((a, b), step);
            assert!(t.len() < 20 && t.iter().all(|v| (a..=b).contains(v)), "{lo} {hi} → {t:?}");
        }
    }

    #[test]
    fn ticks_every_covers_domain_on_multiples() {
        assert_eq!(ticks_every((20., 120.), 20.), vec![20., 40., 60., 80., 100., 120.]);
        assert_eq!(ticks_every((0., 0.5), 0.1), vec![0., 0.1, 0.2, 0.3, 0.4, 0.5]);
        assert!(ticks_every((0., 1.), 0.).is_empty());
    }

    #[test]
    fn ticks_every_is_bounded_and_keeps_tiny_steps() {
        let t = ticks_every((0., 1e6), 1.);
        assert!(t.len() <= 1001 && t.iter().all(|v| v % 1. == 0.), "{}", t.len());
        let ((lo, hi), step) = nice_domain(0., 5e-13, 5);
        let t = ticks_every((lo, hi), step);
        assert!(t.len() >= 3 && t.windows(2).all(|w| w[1] > w[0]), "{t:?}");
    }

    #[test]
    fn snap_picks_nearest_x_across_series() {
        let a = [0., 10., 20.];
        let b = [4., 16.];
        assert_eq!(snap_x(&[&a, &b], 3.), Some(4.));
        assert_eq!(snap_x(&[&a, &b], 14.), Some(16.));
        assert_eq!(snap_x(&[&a, &b], -50.), Some(0.));
        assert_eq!(snap_x(&[&a, &b], 99.), Some(20.));
        assert_eq!(snap_x(&[], 1.), None);
    }

    #[test]
    fn value_at_interpolates_and_respects_gaps() {
        let (xs, ys) = ([0., 10., 20.], [0., 100., f64::NAN]);
        assert_eq!(value_at(&xs, &ys, 10.), Some(100.));
        assert_eq!(value_at(&xs, &ys, 5.), Some(50.));
        assert_eq!(value_at(&xs, &ys, 15.), None, "fra un valore e un ignoto");
        assert_eq!(value_at(&xs, &ys, 20.), None);
        assert_eq!(value_at(&xs, &ys, -1.), None);
    }

    #[test]
    fn runs_split_on_nan_and_decimate_large_series() {
        let s = Series::new("a", vec![0., 1., 2., 3.], vec![1., f64::NAN, 2., 3.]);
        let (x, y) = (Scale { data: (0., 3.), px: (0., 30.) }, Scale { data: (0., 4.), px: (40., 0.) });
        let r = runs(&s, &x, &y, 30);
        assert_eq!(r.len(), 2);
        assert_eq!(r[1][0], (20., 20.));
        let n = 10_000;
        let big = Series::new("b", (0..n).map(f64::from).collect::<Vec<_>>(), (0..n).map(|i| f64::from(i).sin()).collect::<Vec<_>>());
        let r = runs(&big, &Scale { data: (0., f64::from(n)), px: (0., 500.) }, &y, 500);
        assert!(r[0].len() <= 2 * 500 + 4, "{}", r[0].len());
    }

    #[test]
    fn monotone_curve_does_not_overshoot() {
        let pts = [(0., 0.), (10., 0.), (20., 50.), (30., 50.), (40., 10.)];
        for ([c1, c2], w) in monotone_controls(&pts).iter().zip(pts.windows(2)) {
            let (lo, hi) = (w[0].1.min(w[1].1), w[0].1.max(w[1].1));
            assert!(c1.1 >= lo - 1e-4 && c1.1 <= hi + 1e-4 && c2.1 >= lo - 1e-4 && c2.1 <= hi + 1e-4, "{c1:?} {c2:?}");
        }
        assert!(monotone_controls(&pts[..1]).is_empty());
    }

    #[test]
    fn tick_sides_keep_labels_inside() {
        assert_eq!(tick_side(0., (0., 56.)), TickSide::Start);
        assert_eq!(tick_side(56., (0., 56.)), TickSide::End);
        assert_eq!(tick_side(28., (0., 56.)), TickSide::Middle);
    }
}
