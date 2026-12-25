//! Tacche «belle» degli assi e loro formato: funzioni pure.

/// Passo 1/2/5·10^k, il più piccolo che dà al più `max_count` tacche.
fn nice_step(span: f64, max_count: usize) -> f64 {
    let raw = span / max_count.max(1) as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let nice = if norm <= 1. {
        1.
    } else if norm <= 2. {
        2.
    } else if norm <= 5. {
        5.
    } else {
        10.
    };
    nice * mag
}

/// Decimali di un passo: fino a 300, oltre `10^d` non è più un `f64`.
pub(super) fn step_decimals(step: f64) -> i32 {
    (-step.log10().floor()).clamp(0., 300.) as i32
}

fn clean_zero(v: f64) -> f64 {
    if v == 0. { 0. } else { v }
}

/// Tacche incluse in `[min, max]` (anche invertito), al più `max_count`. Intervallo degenere: la sola tacca `min`;
/// valori non finiti o `max_count == 0`: nessuna tacca.
pub fn nice_ticks(min: f64, max: f64, max_count: usize) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max_count == 0 {
        return Vec::new();
    }
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    if hi - lo <= f64::EPSILON * lo.abs().max(hi.abs()) {
        return vec![clean_zero(lo)];
    }
    let span = hi - lo;
    let mut step = nice_step(span, max_count);
    // Ampiezza subnormale o oltre `f64::MAX`: nessun passo rappresentabile.
    if !step.is_normal() {
        return vec![clean_zero(lo)];
    }
    loop {
        let tol = step * 1e-9;
        // La tolleranza non esce da `f64`: a ridosso di ±`f64::MAX` il conteggio traboccherebbe.
        let first = ((lo - tol).max(f64::MIN) / step).ceil() as i64;
        let last = ((hi + tol).min(f64::MAX) / step).floor() as i64;
        if (last - first + 1).max(0) as usize <= max_count {
            // Arrotondato ai decimali del passo: 3·0.1 non deve diventare 0.30000000000000004.
            let scale = 10f64.powi(step_decimals(step));
            return (first..=last).map(|k| clean_zero((k as f64 * step * scale).round() / scale)).collect();
        }
        step = nice_step(step * 1.0001, 1);
    }
}

/// Un testo numerico col punto decimale (`format!("{v:.1}")`) nel separatore `decimal`.
pub fn localize(s: String, decimal: char) -> String {
    if decimal == '.' {
        s
    } else if decimal.is_ascii() {
        // Stessa lunghezza in byte: si sostituisce sul posto, senza una seconda stringa.
        let mut b = s.into_bytes();
        for c in &mut b {
            if *c == b'.' {
                *c = decimal as u8;
            }
        }
        String::from_utf8(b).unwrap_or_default()
    } else {
        s.replace('.', decimal.encode_utf8(&mut [0; 4]))
    }
}

/// [`format_tick`] col separatore decimale `decimal` (`Labels.decimal`).
pub fn format_tick_in(v: f64, step: f64, decimal: char) -> String {
    localize(format_tick(v, step), decimal)
}

/// Testo di una tacca: tante cifre decimali quante il passo ne chiede, mai `-0`; esponenziale agli estremi.
pub fn format_tick(v: f64, step: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    if v != 0. && (v.abs() >= 1e9 || v.abs() < 1e-6) {
        return format!("{v:.2e}");
    }
    let decimals = if step.is_finite() && step > 0. { (-step.log10().floor()).clamp(0., 12.) as usize } else { 0 };
    let s = format!("{v:.decimals$}");
    match s.strip_prefix('-') {
        Some(rest) if rest.bytes().all(|b| b == b'0' || b == b'.') => rest.to_string(),
        _ => s,
    }
}

/// Passo fra due tacche consecutive (0 se ce n'è meno di due).
pub fn tick_step(ticks: &[f64]) -> f64 {
    match ticks {
        [a, b, ..] => b - a,
        _ => 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_1_2_5() {
        assert_eq!(nice_ticks(0., 10., 6), vec![0., 2., 4., 6., 8., 10.]);
        assert_eq!(nice_ticks(0., 1., 11), vec![0., 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.]);
        assert_eq!(nice_ticks(0., 100., 6), vec![0., 20., 40., 60., 80., 100.]);
    }

    #[test]
    fn ticks_stay_inside_and_respect_count() {
        for &(a, b, n) in &[(0.13, 9.7, 6), (-3.3, 4.1, 8), (1e-5, 3e-5, 5), (-1e6, 2.5e6, 7), (0.9, 1.1, 3)] {
            let t = nice_ticks(a, b, n);
            assert!(!t.is_empty() && t.len() <= n, "{a} {b} {n}: {t:?}");
            assert!(t.iter().all(|&v| v >= a - 1e-12 && v <= b + 1e-12), "{t:?}");
            assert!(t.windows(2).all(|w| w[1] > w[0]));
        }
    }

    #[test]
    fn negative_range_and_inverted_bounds() {
        assert_eq!(nice_ticks(-10., -2., 5), vec![-10., -8., -6., -4., -2.]);
        assert_eq!(nice_ticks(10., 0., 6), nice_ticks(0., 10., 6));
    }

    #[test]
    fn degenerate_and_invalid() {
        assert_eq!(nice_ticks(3., 3., 5), vec![3.]);
        assert!(nice_ticks(f64::NAN, 1., 5).is_empty());
        assert!(nice_ticks(0., f64::INFINITY, 5).is_empty());
        assert!(nice_ticks(0., 1., 0).is_empty());
        assert_eq!(nice_ticks(0., 0., 4), vec![0.]);
    }

    #[test]
    fn tiny_ranges_keep_distinct_ticks_and_extremes_never_give_nan() {
        for hi in [5e-13, 3e-15, 7e-20, 2e-100] {
            let t = nice_ticks(0., hi, 6);
            assert!(t.len() >= 3 && t.windows(2).all(|w| w[1] > w[0]) && t.iter().all(|v| (0. ..=hi * (1. + 1e-9)).contains(v)), "{hi}: {t:?}");
        }
        for (lo, hi) in [(0., 5e-324), (-1.7e308, 1.7e308)] {
            let t = nice_ticks(lo, hi, 6);
            assert!(t.len() <= 6 && t.iter().all(|v| v.is_finite()), "{lo} {hi}: {t:?}");
        }
    }

    #[test]
    fn single_tick_allowed() {
        let t = nice_ticks(0.3, 0.7, 1);
        assert!(t.len() <= 1);
    }

    #[test]
    fn crossing_zero_has_clean_zero() {
        let t = nice_ticks(-1., 1., 5);
        assert!(t.contains(&0.) && t.iter().all(|v| !(*v == 0. && v.is_sign_negative())));
    }

    #[test]
    fn format_decimals_follow_step() {
        assert_eq!(format_tick(2., 2.), "2");
        assert_eq!(format_tick(0.5, 0.1), "0.5");
        assert_eq!(format_tick(0.25, 0.05), "0.25");
        assert_eq!(format_tick(1500., 500.), "1500");
        assert_eq!(format_tick(1., 0.001), "1.000");
    }

    #[test]
    fn format_never_negative_zero() {
        assert_eq!(format_tick(-0., 1.), "0");
        assert_eq!(format_tick(-0.0001, 0.5), "0.0");
        assert_eq!(format_tick(-0.4, 0.1), "-0.4");
    }

    #[test]
    fn format_extremes_and_unknown() {
        assert_eq!(format_tick(f64::NAN, 1.), "—");
        assert!(format_tick(3e12, 1e12).contains('e'));
        assert!(format_tick(2e-9, 1e-9).contains('e'));
    }

    #[test]
    fn step_from_ticks() {
        assert_eq!(tick_step(&[0., 2., 4.]), 2.);
        assert_eq!(tick_step(&[1.]), 0.);
    }
}
