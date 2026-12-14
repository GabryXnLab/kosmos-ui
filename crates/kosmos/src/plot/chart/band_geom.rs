//! Calcolo puro di `BandChart`: tratti della linea centrale e dei bordi della banda, con NaN come interruzione, e la
//! lettura «valore ± banda» per la scheda.

use super::geom::Scale;

/// Un tratto continuo in pixel locali all'area: linea centrale e bordi, con la stessa x per ogni indice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BandRun {
    pub mid: Vec<(f32, f32)>,
    /// Bordo superiore (`hi`) e inferiore (`lo`) della banda.
    pub hi: Vec<(f32, f32)>,
    pub lo: Vec<(f32, f32)>,
}

fn finite(xs: f64, m: f64, lo: f64, hi: f64) -> bool {
    xs.is_finite() && m.is_finite() && lo.is_finite() && hi.is_finite()
}

/// Tratti della banda. Un punto con x, centro o bordo non finito interrompe il tratto. Oltre due punti per colonna di
/// pixel si riduce: per colonna la media del centro, il minimo di `lo` e il massimo di `hi`, quindi il costo dipende
/// dalla larghezza e la banda non si restringe.
pub fn band_runs(xs: &[f64], mid: &[f64], lo: &[f64], hi: &[f64], x: &Scale, y: &Scale, columns: usize) -> Vec<BandRun> {
    let n = xs.len().min(mid.len()).min(lo.len()).min(hi.len());
    let from = xs[..n].partition_point(|&v| v < x.data.0).saturating_sub(1);
    let to = (xs[..n].partition_point(|&v| v <= x.data.1) + 1).min(n);
    let mut out = Vec::new();
    let mut run = BandRun::default();
    let dense = to.saturating_sub(from) > 2 * columns.max(1);
    // colonna corrente: (colonna, x px, somma centri, n, min lo, max hi)
    let mut col: Option<(usize, f32, f64, usize, f64, f64)> = None;
    let push = |run: &mut BandRun, px: f32, m: f64, l: f64, h: f64| {
        run.mid.push((px, y.to_px(m)));
        run.lo.push((px, y.to_px(l)));
        run.hi.push((px, y.to_px(h)));
    };
    let flush_col = |run: &mut BandRun, col: &mut Option<(usize, f32, f64, usize, f64, f64)>| {
        if let Some((_, px, sum, k, l, h)) = col.take() {
            push(run, px, sum / k as f64, l, h);
        }
    };
    for i in from..to {
        if !finite(xs[i], mid[i], lo[i], hi[i]) {
            flush_col(&mut run, &mut col);
            if !run.mid.is_empty() {
                out.push(std::mem::take(&mut run));
            }
            continue;
        }
        let px = x.to_px(xs[i]);
        if !dense {
            push(&mut run, px, mid[i], lo[i], hi[i]);
            continue;
        }
        let c = (px.max(0.) as usize).min(columns.saturating_sub(1));
        match &mut col {
            Some((cc, _, sum, k, l, h)) if *cc == c => {
                *sum += mid[i];
                *k += 1;
                *l = l.min(lo[i]);
                *h = h.max(hi[i]);
            }
            _ => {
                flush_col(&mut run, &mut col);
                col = Some((c, px, mid[i], 1, lo[i], hi[i]));
            }
        }
    }
    flush_col(&mut run, &mut col);
    if !run.mid.is_empty() {
        out.push(run);
    }
    out
}

/// Come si scrive la banda in una scheda.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spread {
    /// `centro ± metà ampiezza`.
    Symmetric(f64),
    /// Banda asimmetrica: `(basso, alto)`.
    Range(f64, f64),
}

/// Banda simmetrica (entro una tolleranza relativa) → `±`, altrimenti i due bordi.
pub fn spread(mid: f64, lo: f64, hi: f64) -> Spread {
    let (below, above) = (mid - lo, hi - mid);
    if (below - above).abs() <= 1e-6 * below.abs().max(above.abs()).max(1e-12) { Spread::Symmetric(above) } else { Spread::Range(lo, hi) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scales(n: f64) -> (Scale, Scale) {
        (Scale { data: (0., n), px: (0., 100.) }, Scale { data: (0., 100.), px: (100., 0.) })
    }

    #[test]
    fn nan_in_any_column_splits_the_run() {
        let (x, y) = scales(5.);
        let xs = [0., 1., 2., 3., 4., 5.];
        let mid = [50., 50., f64::NAN, 50., 50., 50.];
        let runs = band_runs(&xs, &mid, &[40.; 6], &[60.; 6], &x, &y, 100);
        assert_eq!(runs.len(), 2);
        assert_eq!((runs[0].mid.len(), runs[1].mid.len()), (2, 3));
        let mut lo = [40.; 6];
        lo[3] = f64::NAN;
        assert_eq!(band_runs(&xs, &[50.; 6], &lo, &[60.; 6], &x, &y, 100).len(), 2);
    }

    #[test]
    fn upper_edge_is_above_the_centre_and_the_lower_below() {
        let (x, y) = scales(2.);
        let r = &band_runs(&[0., 1., 2.], &[50.; 3], &[40.; 3], &[65.; 3], &x, &y, 100)[0];
        for i in 0..3 {
            assert!(r.hi[i].1 < r.mid[i].1 && r.mid[i].1 < r.lo[i].1, "y cresce verso il basso");
            assert_eq!((r.hi[i].0, r.lo[i].0), (r.mid[i].0, r.mid[i].0));
        }
    }

    #[test]
    fn dense_series_reduce_to_columns_keeping_the_band_width() {
        let n = 100_000usize;
        let (x, y) = scales(n as f64);
        let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let mid = vec![50.; n];
        let (mut lo, mut hi) = (vec![45.; n], vec![55.; n]);
        lo[12_345] = 10.;
        hi[77_777] = 95.;
        let runs = band_runs(&xs, &mid, &lo, &hi, &x, &y, 100);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].mid.len() <= 100, "{}", runs[0].mid.len());
        assert!(runs[0].lo.iter().any(|p| (p.1 - 90.).abs() < 1e-3), "il minimo di lo si perde");
        assert!(runs[0].hi.iter().any(|p| (p.1 - 5.).abs() < 1e-3), "il massimo di hi si perde");
    }

    #[test]
    fn spread_is_symmetric_or_a_range() {
        assert_eq!(spread(71., 62., 80.), Spread::Symmetric(9.));
        assert_eq!(spread(71., 60., 80.), Spread::Range(60., 80.));
    }
}
