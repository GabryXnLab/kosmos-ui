//! Fasce delle misure mancanti e asse x in tempo di `Chart`: funzioni pure.

use super::geom::ticks_every;
use crate::plot::series::Range;

/// Intervalli x in cui la serie non ha misura (y non finito), da ultimo punto noto al successivo; a inizio o fine serie
/// dal primo o fino all'ultimo x. Un buco non si disegna mai come zero: il grafico ne fa una fascia.
pub(crate) fn gap_spans(xs: &[f64], ys: &[f64]) -> Vec<(f64, f64)> {
    gap_spans_of(xs.iter().copied().zip(ys.iter().copied()))
}

/// Come [`gap_spans`] su coppie `(x, y)`, senza collezionarle.
pub(crate) fn gap_spans_of(points: impl Iterator<Item = (f64, f64)>) -> Vec<(f64, f64)> {
    let (mut out, mut start, mut known, mut last) = (Vec::new(), None, None, None);
    for (x, y) in points.filter(|p| p.0.is_finite()) {
        last = Some(x);
        if y.is_finite() {
            if let Some(a) = start.take() {
                out.push((a, x));
            }
            known = Some(x);
        } else if start.is_none() {
            start = Some(known.unwrap_or(x));
        }
    }
    if let (Some(a), Some(b)) = (start, last) {
        out.push((a, b));
    }
    out
}

/// Opacità (su `fg3`) della fascia di una misura mancante.
pub(crate) const GAP_ALPHA: f32 = 0.16;

/// Passi «belli» di un asse in secondi: minuti, ore, giorni.
const STEPS: [f64; 14] = [60., 300., 600., 900., 1800., 3600., 7200., 10800., 21600., 43200., 86400., 172800., 604800., 2592000.];

/// Tacche di un asse in secondi allineate a minuti, ore o giorni (non a 1-2-5), al più `max` tacche.
pub(crate) fn time_ticks(r: Range, max: usize) -> Vec<f64> {
    let span = r.1 - r.0;
    match STEPS.iter().find(|s| span / **s <= max.max(1) as f64) {
        Some(&s) => ticks_every(r, s),
        // Oltre: multipli dell'ultimo passo, quanti ne servono per restare in `max`.
        None => {
            let last = STEPS[STEPS.len() - 1];
            ticks_every(r, last * (span / last / max.max(1) as f64).ceil())
        }
    }
}

/// «HH:MM» del secondo del giorno di `v` (secondi da una mezzanotte scelta dal chiamante, anche negativi).
pub(crate) fn time_label(v: f64) -> String {
    let m = (v.rem_euclid(86400.) / 60.).round() as i64 % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_run_between_known_neighbours() {
        let n = f64::NAN;
        let xs = [0., 1., 2., 3., 4., 5.];
        assert_eq!(gap_spans(&xs, &[1., n, n, 4., 5., 6.]), vec![(0., 3.)]);
        assert_eq!(gap_spans(&xs, &[n, n, 3., 4., n, n]), vec![(0., 2.), (3., 5.)]);
        assert_eq!(gap_spans(&xs, &[n; 6]), vec![(0., 5.)]);
        assert!(gap_spans(&xs, &[1.; 6]).is_empty());
    }

    #[test]
    fn time_ticks_align_to_clock() {
        let t = time_ticks((0., 6. * 3600.), 7);
        assert_eq!(t.len(), 7);
        assert_eq!(t[1], 3600.);
        let t = time_ticks((1000., 1000. + 24. * 3600.), 6);
        assert!(t.iter().all(|v| v % 3600. == 0. || v % 1800. == 0.) && t.len() <= 6, "{t:?}");
        let day = 86400.;
        let t = time_ticks((0., 3650. * day), 8);
        assert!((2..=9).contains(&t.len()) && t.iter().all(|v| v % (30. * day) == 0.), "{}", t.len());
        assert_eq!(time_label(3600. * 13. + 60. * 5.), "13:05");
        assert_eq!(time_label(-60.), "23:59");
    }
}
