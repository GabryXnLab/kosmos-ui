//! Riduzione pura di una serie di sparkline: il costo del disegno dipende dalla larghezza, non dal numero di punti.

/// Riduce `values` a ≤ 2·`columns` punti `(indice, valore)`: per ogni colonna di pixel il minimo e il massimo, in ordine
/// d'indice, così i picchi restano. Un non finito diventa l'interruzione `(indice, NaN)`. Con pochi punti li restituisce tutti.
pub fn reduce(values: &[f64], columns: usize) -> Vec<(usize, f64)> {
    let n = values.len();
    if n <= 2 * columns.max(1) {
        return values.iter().copied().enumerate().map(|(i, v)| (i, if v.is_finite() { v } else { f64::NAN })).collect();
    }
    let mut out = Vec::with_capacity(2 * columns + 4);
    let mut current: Option<(usize, usize, usize)> = None; // colonna, indice del minimo, del massimo
    let flush = |out: &mut Vec<(usize, f64)>, c: Option<(usize, usize, usize)>| {
        if let Some((_, a, b)) = c {
            let (a, b) = if a <= b { (a, b) } else { (b, a) };
            out.push((a, values[a]));
            if a != b {
                out.push((b, values[b]));
            }
        }
    };
    for (i, &v) in values.iter().enumerate() {
        if !v.is_finite() {
            flush(&mut out, current.take());
            out.push((i, f64::NAN));
            continue;
        }
        let col = i * columns / n;
        match &mut current {
            Some((c, mn, mx)) if *c == col => {
                if v < values[*mn] {
                    *mn = i;
                }
                if v > values[*mx] {
                    *mx = i;
                }
            }
            _ => {
                flush(&mut out, current.take());
                current = Some((col, i, i));
            }
        }
    }
    flush(&mut out, current);
    out
}

/// Curva liscia che passa per `pts` (x crescenti): interpolazione cubica monotona di Fritsch-Butland, senza
/// scavalcamenti oltre i punti vicini (una serie di conteggi non scende sotto lo zero fra due punti). Ogni tratto è diviso
/// in `per_seg` pezzi; con `per_seg <= 1` o meno di tre punti restituisce i punti stessi.
pub fn smooth(pts: &[(f32, f32)], per_seg: usize) -> Vec<(f32, f32)> {
    let n = pts.len();
    if n < 3 || per_seg <= 1 || pts.windows(2).any(|w| w[1].0 <= w[0].0) {
        return pts.to_vec();
    }
    let h: Vec<f32> = pts.windows(2).map(|w| w[1].0 - w[0].0).collect();
    let d: Vec<f32> = pts.windows(2).zip(&h).map(|(w, h)| (w[1].1 - w[0].1) / h).collect();
    let mut m = vec![0f32; n];
    m[0] = d[0];
    m[n - 1] = d[n - 2];
    for i in 1..n - 1 {
        if d[i - 1] * d[i] > 0. {
            m[i] = 3. * (h[i - 1] + h[i]) / ((2. * h[i] + h[i - 1]) / d[i - 1] + (h[i] + 2. * h[i - 1]) / d[i]);
        }
    }
    let mut out = Vec::with_capacity((n - 1) * per_seg + 1);
    out.push(pts[0]);
    for i in 0..n - 1 {
        for j in 1..=per_seg {
            let t = j as f32 / per_seg as f32;
            let (t2, t3) = (t * t, t * t * t);
            let y = (2. * t3 - 3. * t2 + 1.) * pts[i].1 + (t3 - 2. * t2 + t) * h[i] * m[i] + (-2. * t3 + 3. * t2) * pts[i + 1].1 + (t3 - t2) * h[i] * m[i + 1];
            out.push((pts[i].0 + t * h[i], y));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{reduce, smooth};

    #[test]
    fn few_points_are_kept_and_non_finite_breaks() {
        let r = reduce(&[1., f64::NAN, 3., f64::INFINITY], 10);
        assert_eq!(r.len(), 4);
        assert!(r[1].1.is_nan() && r[3].1.is_nan());
        assert_eq!((r[0], r[2]), ((0, 1.), (2, 3.)));
    }

    #[test]
    fn many_points_reduce_to_columns_and_keep_peaks() {
        let v: Vec<f64> = (0..100_000).map(|i| if i == 54_321 { 1e3 } else { (i as f64 * 0.01).sin() }).collect();
        let r = reduce(&v, 200);
        assert!(r.len() <= 400, "{}", r.len());
        assert!(r.iter().any(|&(i, y)| i == 54_321 && y == 1e3), "il picco si perde");
        assert!(r.windows(2).all(|w| w[0].0 < w[1].0), "indici crescenti");
    }

    #[test]
    fn nan_inside_a_dense_series_is_a_break() {
        let mut v = vec![1.; 5_000];
        v[2_500] = f64::NAN;
        let r = reduce(&v, 100);
        assert_eq!(r.iter().filter(|p| p.1.is_nan()).count(), 1);
    }

    #[test]
    fn smooth_passes_through_points_and_never_overshoots() {
        let pts = [(0., 0.), (10., 0.), (20., 8.), (30., 8.), (40., 3.)];
        let c = smooth(&pts, 6);
        assert_eq!(c.len(), 4 * 6 + 1);
        for (i, p) in pts.iter().enumerate() {
            assert_eq!(c[i * 6], *p);
        }
        let (lo, hi) = (c.iter().map(|p| p.1).fold(f32::MAX, f32::min), c.iter().map(|p| p.1).fold(f32::MIN, f32::max));
        assert!(lo >= -1e-4 && hi <= 8. + 1e-4, "{lo} {hi}");
        // I tratti piatti restano piatti (nessuna onda fra due valori uguali).
        assert!(c[..=6].iter().all(|p| p.1.abs() < 1e-4));
        assert!(c.windows(2).all(|w| w[1].0 > w[0].0));
    }

    #[test]
    fn smooth_keeps_short_or_unsorted_input() {
        assert_eq!(smooth(&[(0., 1.), (1., 2.)], 8), vec![(0., 1.), (1., 2.)]);
        assert_eq!(smooth(&[(0., 1.), (0., 2.), (1., 0.)], 8).len(), 3);
    }
}
