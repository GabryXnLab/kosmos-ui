//! Calcolo puro sui dati: decimazione, punto più vicino, zoom, pan, adattamento.

use super::series::{Range, Series};

/// Riduce `xs`/`ys` (xs crescenti) a ≤ 2·`columns` punti dentro `x_range`: per ogni colonna di pixel il minimo e il
/// massimo, in ordine di indice, così i picchi restano. I punti appena fuori dall'intervallo si tengono (la linea esce
/// dal bordo); un NaN in `ys` diventa un'interruzione `(x, NaN)`. Con pochi punti li restituisce tutti.
pub fn decimate_minmax(xs: &[f64], ys: &[f64], x_range: Range, columns: usize) -> Vec<(f64, f64)> {
    let n = xs.len().min(ys.len());
    let (x0, x1) = x_range;
    if n == 0 || columns == 0 || x1.is_nan() || x0.is_nan() || x1 < x0 {
        return Vec::new();
    }
    let xs = &xs[..n];
    let lo = xs.partition_point(|&x| x < x0);
    let hi = xs.partition_point(|&x| x <= x1);
    let from = lo.saturating_sub(1);
    let to = (hi + 1).min(n);
    if hi - lo <= 2 * columns {
        return (from..to).map(|i| (xs[i], ys[i])).collect();
    }
    let mut out = Vec::with_capacity(2 * columns + 4);
    if from < lo {
        out.push((xs[from], ys[from]));
    }
    let width = (x1 - x0) / columns as f64;
    let column_of = |x: f64| if width > 0. { (((x - x0) / width) as usize).min(columns - 1) } else { 0 };
    let mut current: Option<(usize, usize, usize)> = None; // colonna, indice del minimo, del massimo
    let flush = |out: &mut Vec<(f64, f64)>, c: Option<(usize, usize, usize)>| {
        if let Some((_, a, b)) = c {
            let (a, b) = if a <= b { (a, b) } else { (b, a) };
            out.push((xs[a], ys[a]));
            if a != b {
                out.push((xs[b], ys[b]));
            }
        }
    };
    for i in lo..hi {
        let y = ys[i];
        if y.is_nan() || xs[i].is_nan() {
            flush(&mut out, current.take());
            out.push((xs[i], f64::NAN));
            continue;
        }
        let col = column_of(xs[i]);
        match &mut current {
            Some((c, mn, mx)) if *c == col => {
                if y < ys[*mn] {
                    *mn = i;
                }
                if y > ys[*mx] {
                    *mx = i;
                }
            }
            _ => {
                flush(&mut out, current.take());
                current = Some((col, i, i));
            }
        }
    }
    flush(&mut out, current.take());
    if hi < to {
        out.push((xs[hi], ys[hi]));
    }
    out
}

/// Il punto più vicino al bersaglio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    pub series: usize,
    pub index: usize,
    pub x: f64,
    pub y: f64,
}

/// Punto (di una serie non nascosta) più vicino a `target`, con distanza in pixel: `per_px` = unità dati per pixel
/// su (x, y). Oltre `max_px` nessun punto. Cerca a partire dalla posizione di x, fermandosi quando il solo scarto in x
/// supera già il migliore.
pub fn nearest_point(series: &[Series], hidden: &[bool], target: (f64, f64), per_px: (f64, f64), max_px: f64) -> Option<Nearest> {
    let (px_x, px_y) = (per_px.0.max(f64::MIN_POSITIVE), per_px.1.max(f64::MIN_POSITIVE));
    let mut best: Option<(f64, Nearest)> = None;
    let mut limit = max_px * max_px;
    for (si, s) in series.iter().enumerate() {
        if hidden.get(si).copied().unwrap_or(false) {
            continue;
        }
        let n = s.len();
        let start = s.xs[..n].partition_point(|&x| x < target.0);
        let mut visit = |i: usize, limit: &mut f64| {
            let (x, y) = (s.xs[i], s.ys[i]);
            if y.is_nan() || x.is_nan() {
                return;
            }
            let (dx, dy) = ((x - target.0) / px_x, (y - target.1) / px_y);
            let d = dx * dx + dy * dy;
            if d <= *limit {
                *limit = d;
                best = Some((d, Nearest { series: si, index: i, x, y }));
            }
        };
        for i in start..n {
            if ((s.xs[i] - target.0) / px_x).powi(2) > limit {
                break;
            }
            visit(i, &mut limit);
        }
        for i in (0..start).rev() {
            if ((s.xs[i] - target.0) / px_x).powi(2) > limit {
                break;
            }
            visit(i, &mut limit);
        }
    }
    best.map(|(_, p)| p)
}

/// Intervallo scalato di `factor` attorno a `center` (factor < 1 ingrandisce); un fattore o un risultato
/// non utilizzabili lasciano l'intervallo com'è.
pub fn zoom_range(range: Range, center: f64, factor: f64) -> Range {
    if !factor.is_finite() || factor <= 0. || !center.is_finite() {
        return range;
    }
    let out = (center + (range.0 - center) * factor, center + (range.1 - center) * factor);
    let scale = out.0.abs().max(out.1.abs()).max(1e-300);
    if !(out.1 - out.0).is_finite() || out.1 - out.0 <= scale * 1e-12 { range } else { out }
}

pub fn pan_range(range: Range, delta: f64) -> Range {
    if delta.is_finite() { (range.0 + delta, range.1 + delta) } else { range }
}

/// Estremi dei dati finiti delle serie visibili: `(x, y)`, con `pad_y` come frazione dell'altezza.
/// `None` se non c'è alcun punto.
pub fn fit_ranges(series: &[Series], hidden: &[bool], pad_y: f64) -> Option<(Range, Range)> {
    let (mut x, mut y) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));
    for (si, s) in series.iter().enumerate() {
        if hidden.get(si).copied().unwrap_or(false) {
            continue;
        }
        for (&a, &b) in s.xs.iter().zip(s.ys.iter()) {
            if a.is_finite() && b.is_finite() {
                x = (x.0.min(a), x.1.max(a));
                y = (y.0.min(b), y.1.max(b));
            }
        }
    }
    if x.0 > x.1 {
        return None;
    }
    let widen = |r: Range, pad: f64| {
        let span = r.1 - r.0;
        // Su un valore enorme mezza unità non cambia l'`f64`: l'intervallo resterebbe largo zero.
        let half = (r.0.abs() * 1e-14).max(0.5);
        if span > 0. { (r.0 - span * pad, r.1 + span * pad) } else { (r.0 - half, r.1 + half) }
    };
    Some((widen(x, 0.), widen(y, pad_y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(n: usize) -> (Vec<f64>, Vec<f64>) {
        let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let ys = xs.iter().map(|x| (x * 0.01).sin()).collect();
        (xs, ys)
    }

    #[test]
    fn decimate_bounds_output_and_keeps_peaks() {
        let (xs, mut ys) = ramp(100_000);
        ys[54_321] = 9.;
        ys[12_345] = -9.;
        let out = decimate_minmax(&xs, &ys, (0., 99_999.), 800);
        assert!(out.len() <= 2 * 800 + 4, "{}", out.len());
        assert!(out.iter().any(|p| p.1 == 9.) && out.iter().any(|p| p.1 == -9.));
        assert!(out.windows(2).all(|w| w[1].0 >= w[0].0), "x in ordine");
    }

    #[test]
    fn decimate_small_input_is_untouched() {
        let (xs, ys) = ramp(50);
        assert_eq!(decimate_minmax(&xs, &ys, (0., 49.), 100).len(), 50);
    }

    #[test]
    fn decimate_keeps_one_neighbour_outside_the_range() {
        let (xs, ys) = ramp(10);
        let out = decimate_minmax(&xs, &ys, (3.5, 6.5), 100);
        assert_eq!(out.first().map(|p| p.0), Some(3.));
        assert_eq!(out.last().map(|p| p.0), Some(7.));
    }

    #[test]
    fn decimate_preserves_nan_breaks() {
        let (xs, mut ys) = ramp(10_000);
        ys[5_000] = f64::NAN;
        let out = decimate_minmax(&xs, &ys, (0., 9_999.), 100);
        let nan = out.iter().position(|p| p.1.is_nan()).expect("interruzione");
        assert_eq!(out[nan].0, 5_000.);
        assert!(out[..nan].iter().all(|p| p.0 < 5_000.) && out[nan + 1..].iter().all(|p| p.0 > 5_000.));
    }

    #[test]
    fn decimate_empty_and_degenerate() {
        assert!(decimate_minmax(&[], &[], (0., 1.), 10).is_empty());
        let (xs, ys) = ramp(10);
        assert!(decimate_minmax(&xs, &ys, (5., 1.), 10).is_empty());
        assert!(decimate_minmax(&xs, &ys, (0., 9.), 0).is_empty());
        let same = vec![2.; 1000];
        assert!(decimate_minmax(&same, &same, (2., 2.), 10).len() <= 24);
    }

    fn one(xs: &[f64], ys: &[f64]) -> Vec<Series> {
        vec![Series::new("s", xs.to_vec(), ys.to_vec())]
    }

    #[test]
    fn nearest_finds_closest_in_pixels() {
        let s = one(&[0., 1., 2., 3.], &[0., 10., 0., 10.]);
        let n = nearest_point(&s, &[false], (2.1, 1.), (0.1, 0.1), 50.).expect("vicino");
        assert_eq!((n.index, n.y), (2, 0.));
    }

    #[test]
    fn nearest_respects_max_distance_hidden_and_nan() {
        let s = one(&[0., 1.], &[0., f64::NAN]);
        assert!(nearest_point(&s, &[false], (5., 5.), (0.1, 0.1), 10.).is_none());
        assert!(nearest_point(&s, &[true], (0., 0.), (0.1, 0.1), 10.).is_none());
        assert_eq!(nearest_point(&s, &[false], (1., 0.), (0.1, 0.1), 200.).map(|n| n.index), Some(0));
    }

    #[test]
    fn nearest_picks_the_closest_series() {
        let mut s = one(&[0., 1., 2.], &[0., 0., 0.]);
        s.push(Series::new("b", vec![0., 1., 2.], vec![1., 1., 1.]));
        let n = nearest_point(&s, &[false, false], (1., 0.9), (0.01, 0.01), 100.).expect("vicino");
        assert_eq!(n.series, 1);
    }

    #[test]
    fn zoom_keeps_center_fixed() {
        let r = zoom_range((0., 10.), 2., 0.5);
        assert_eq!(r, (1., 6.));
        let back = zoom_range(r, 2., 2.);
        assert!((back.0).abs() < 1e-12 && (back.1 - 10.).abs() < 1e-12);
    }

    #[test]
    fn zoom_rejects_bad_input() {
        assert_eq!(zoom_range((0., 1.), 0.5, 0.), (0., 1.));
        assert_eq!(zoom_range((0., 1.), f64::NAN, 0.5), (0., 1.));
        assert_eq!(zoom_range((0., 1.), 0.5, 1e-30), (0., 1.));
    }

    #[test]
    fn fit_covers_visible_series_and_skips_nan() {
        let mut s = one(&[0., 1., 2.], &[1., f64::NAN, 5.]);
        s.push(Series::new("b", vec![10.], vec![100.]));
        let (x, y) = fit_ranges(&s, &[false, true], 0.1).expect("dati");
        assert_eq!(x, (0., 2.));
        assert!((y.0 - 0.6).abs() < 1e-12 && (y.1 - 5.4).abs() < 1e-12);
        assert!(fit_ranges(&s, &[true, true], 0.1).is_none());
        let flat = fit_ranges(&one(&[1.], &[3.]), &[false], 0.1).expect("dati");
        assert_eq!(flat.1, (2.5, 3.5));
        for v in [1e16, -4e17, 1e300] {
            let (x, y) = fit_ranges(&one(&[v, v], &[v, v]), &[false], 0.1).expect("dati");
            assert!(x.1 > x.0 && y.1 > y.0, "{v}: {x:?} {y:?}");
        }
    }

    #[test]
    fn pan_shifts() {
        assert_eq!(pan_range((0., 1.), 2.), (2., 3.));
        assert_eq!(pan_range((0., 1.), f64::NAN), (0., 1.));
    }
}
