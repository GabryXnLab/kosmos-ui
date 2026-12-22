//! Funzioni pure dell'ispettore: lettura del testo, aggancio al passo, mappa slider ⇄ valore, formato.

/// Come il valore percorre lo slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Scale {
    #[default]
    Linear,
    Log,
}

/// Il log vale solo su un intervallo strettamente positivo; altrimenti ricade sul lineare.
fn is_log(min: f64, max: f64, scale: Scale) -> bool {
    scale == Scale::Log && min > 0. && max > min
}

/// Legge un numero scritto a mano: virgola o punto decimale, spazi ignorati, segno, `1e-3`
/// e un prefisso SI finale (`k M m µ u n`). Testo vuoto, non numerico o non finito = `None`.
pub fn parse_number(text: &str) -> Option<f64> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).map(|c| if c == ',' { '.' } else { c }).collect();
    let last = t.chars().last()?;
    let (body, up, div) = match last {
        'k' => (&t[..t.len() - 1], 1e3, 1.),
        'M' => (&t[..t.len() - 1], 1e6, 1.),
        'm' => (&t[..t.len() - 1], 1., 1e3),
        'n' => (&t[..t.len() - 1], 1., 1e9),
        'u' => (&t[..t.len() - 1], 1., 1e6),
        'µ' | 'μ' => (&t[..t.len() - last.len_utf8()], 1., 1e6),
        _ => (t.as_str(), 1., 1.),
    };
    let v: f64 = body.parse().ok()?;
    let v = v * up / div;
    v.is_finite().then_some(v)
}

/// Porta `value` nell'intervallo e, con un passo, al suo multiplo più vicino a partire da `min`.
pub fn snap(value: f64, min: f64, max: f64, step: Option<f64>) -> f64 {
    // `clamp` va in panico con estremi invertiti o NaN.
    if value.is_nan() || min.is_nan() || max.is_nan() || min > max {
        return min;
    }
    let v = value.clamp(min, max);
    match step {
        Some(s) if s > 0. => (min + ((v - min) / s).round() * s).clamp(min, max),
        _ => v,
    }
}

/// Posizione normalizzata in 0..=1 (f64: da qui si ricava l'inversa esatta).
pub(crate) fn unit_pos(value: f64, min: f64, max: f64, scale: Scale) -> f64 {
    if max <= min || min.is_nan() || max.is_nan() {
        return 0.;
    }
    let v = value.clamp(min, max);
    let t = if is_log(min, max, scale) { (v / min).ln() / (max / min).ln() } else { (v - min) / (max - min) };
    t.clamp(0., 1.)
}

/// Posizione dello slider (0..=1) per un valore.
pub fn to_slider(value: f64, min: f64, max: f64, scale: Scale) -> f32 {
    unit_pos(value, min, max, scale) as f32
}

/// Valore per una posizione dello slider; inversa di [`to_slider`].
pub fn from_slider(t: f64, min: f64, max: f64, scale: Scale) -> f64 {
    let t = t.clamp(0., 1.);
    if is_log(min, max, scale) { min * (max / min).powf(t) } else { min + t * (max - min) }
}

/// Testo di un valore: con un passo, tante cifre quante ne ha il passo; senza, al più 6 decimali
/// senza zeri in coda, e notazione scientifica per ordini di grandezza estremi.
pub fn format_param(value: f64, step: Option<f64>) -> String {
    if !value.is_finite() {
        return "—".into();
    }
    let s = match step.filter(|s| *s > 0. && s.is_finite()) {
        Some(st) => {
            let mut d = 0usize;
            while d < 9 && ((st * 10f64.powi(d as i32)).round() - st * 10f64.powi(d as i32)).abs() > 1e-9 * (1. + st.abs()) {
                d += 1;
            }
            format!("{value:.d$}")
        }
        None if value != 0. && (value.abs() >= 1e9 || value.abs() < 1e-4) => format!("{value:e}"),
        None => {
            let f = format!("{value:.6}");
            f.trim_end_matches('0').trim_end_matches('.').to_string()
        }
    };
    if s.parse::<f64>().is_ok_and(|v| v == 0.) { s.trim_start_matches('-').to_string() } else { s }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * (1. + b.abs())
    }

    #[test]
    fn parse_accepts_comma_dot_spaces_and_sign() {
        assert_eq!(parse_number("3.5"), Some(3.5));
        assert_eq!(parse_number(" 3,5 "), Some(3.5));
        assert_eq!(parse_number("-2"), Some(-2.));
        assert_eq!(parse_number("+ 1 000"), Some(1000.));
    }

    #[test]
    fn parse_scientific_and_si_prefixes() {
        assert!(near(parse_number("1e-3").unwrap(), 1e-3));
        assert!(near(parse_number("2.5E3").unwrap(), 2500.));
        assert!(near(parse_number("4k").unwrap(), 4000.));
        assert!(near(parse_number("2M").unwrap(), 2e6));
        assert!(near(parse_number("5m").unwrap(), 5e-3));
        assert!(near(parse_number("3µ").unwrap(), 3e-6));
        assert!(near(parse_number("3u").unwrap(), 3e-6));
        assert!(near(parse_number("7n").unwrap(), 7e-9));
    }

    #[test]
    fn parse_rejects_garbage() {
        for t in ["", "  ", "abc", "1.2.3", "k", "inf", "nan", "1e", "--1", "1kk"] {
            assert_eq!(parse_number(t), None, "{t:?}");
        }
    }

    #[test]
    fn snap_clamps_and_rounds_to_step() {
        assert_eq!(snap(12., 0., 10., None), 10.);
        assert_eq!(snap(-1., 0., 10., Some(1.)), 0.);
        assert_eq!(snap(3.4, 0., 10., Some(1.)), 3.);
        assert!(near(snap(0.26, 0., 1., Some(0.25)), 0.25));
        assert_eq!(snap(f64::NAN, 2., 10., None), 2.);
    }

    #[test]
    fn snap_steps_start_from_min() {
        assert_eq!(snap(5.4, 1., 10., Some(2.)), 5.);
        assert_eq!(snap(9.9, 1., 10., Some(2.)), 9.);
    }

    #[test]
    fn linear_slider_maps_ends_and_middle() {
        assert_eq!(to_slider(0., 0., 10., Scale::Linear), 0.);
        assert_eq!(to_slider(10., 0., 10., Scale::Linear), 1.);
        assert_eq!(to_slider(5., 0., 10., Scale::Linear), 0.5);
        assert_eq!(from_slider(0.5, 0., 10., Scale::Linear), 5.);
        assert_eq!(to_slider(99., 0., 10., Scale::Linear), 1.);
    }

    #[test]
    fn log_slider_is_exact_inverse() {
        for v in [0.01, 0.5, 1., 37.2, 900., 1000.] {
            let t = unit_pos(v, 0.01, 1000., Scale::Log);
            let back = from_slider(t, 0.01, 1000., Scale::Log);
            assert!(((back - v) / v).abs() < 1e-9, "{v} -> {back}");
        }
        assert!((to_slider(1., 0.01, 100., Scale::Log) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn log_with_nonpositive_min_falls_back_to_linear() {
        assert_eq!(to_slider(5., 0., 10., Scale::Log), 0.5);
        assert_eq!(from_slider(0.5, -10., 10., Scale::Log), 0.);
    }

    #[test]
    fn degenerate_interval_gives_zero() {
        assert_eq!(to_slider(3., 5., 5., Scale::Linear), 0.);
    }

    #[test]
    fn format_follows_step_decimals() {
        assert_eq!(format_param(2., Some(0.01)), "2.00");
        assert_eq!(format_param(2.345, Some(0.1)), "2.3");
        assert_eq!(format_param(7., Some(1.)), "7");
        assert_eq!(format_param(-0.001, Some(0.1)), "0.0");
    }

    #[test]
    fn format_without_step_trims_and_uses_scientific_for_extremes() {
        assert_eq!(format_param(1.5, None), "1.5");
        assert_eq!(format_param(3., None), "3");
        assert_eq!(format_param(0., None), "0");
        assert_eq!(format_param(1e-6, None), "1e-6");
        assert_eq!(format_param(f64::NAN, None), "—");
    }

    #[test]
    fn format_roundtrips_through_parse() {
        for v in [0.25, 12.5, 1e-6, 4200.] {
            assert!(near(parse_number(&format_param(v, None)).unwrap(), v));
        }
    }

    #[test]
    fn snap_with_an_impossible_range_does_not_panic() {
        assert_eq!(snap(3., 5., 1., Some(1.)), 5.);
        assert!(snap(3., f64::NAN, 1., None).is_nan());
    }
}
