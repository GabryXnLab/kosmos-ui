//! Misura (D32) del costo per fotogramma di `AreaChart`/`LineChart` con 1e4 punti su 800 px: costruire i path a ogni
//! fotogramma (prima) contro clonare quelli in cache (dopo, ciò che fa il disegno).
//! `cargo run --features examples --example misura_grafici` (debug: i tempi assoluti sono più alti, il rapporto è indicativo).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use gpui_kit::{point, px};
use kosmos::Series;
use kosmos::plot::chart::geom::{Scale, runs};
use kosmos::plot::chart::band_geom::band_runs;
use kosmos::plot::chart::heat_geom::{Grid, Metrics, days_from_civil, level_of, quantile_levels};
use kosmos::plot::chart::paths::{band_path, fill_path, line_path};
use kosmos::plot::chart::spark_geom::reduce;

/// Conta le allocazioni: `allocs(|| ..)` dice quante ne fa la chiusura.
struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn allocs<R>(f: impl FnOnce() -> R) -> usize {
    let before = ALLOCS.load(Ordering::Relaxed);
    std::hint::black_box(f());
    ALLOCS.load(Ordering::Relaxed) - before
}

fn best_of<R>(mut f: impl FnMut() -> R) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..30 {
        let t = Instant::now();
        std::hint::black_box(f());
        best = best.min(t.elapsed().as_secs_f64() * 1e3);
    }
    best
}

fn main() {
    let (n, w, h) = (10_000usize, 800f32, 300f32);
    let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|x| 50. + (x * 0.01).sin() * 30. + (x * 0.37).sin() * 3.).collect();
    let s = Series::new("a", xs, ys);
    let (xs, ys) = (Scale { data: (0., n as f64), px: (0., w) }, Scale { data: (0., 100.), px: (h, 0.) });
    let origin = point(px(20.), px(10.));
    let build = || {
        let tracts = runs(&s, &xs, &ys, w as usize);
        let lines: Vec<_> = tracts.iter().filter_map(|r| line_path(r, origin, w, 2.25)).collect();
        let fills: Vec<_> = tracts.iter().filter_map(|r| fill_path(r, origin, w, h)).collect();
        (lines, fills)
    };
    let before = best_of(build);
    let (lines, fills) = build();
    let after = best_of(|| (lines.clone(), fills.clone()));
    println!("{n} punti su {w} px: costruzione per fotogramma {before:.3} ms, clone dalla cache {after:.3} ms ({:.0}x)", before / after);

    measure_k08();
}

/// K-08: `BandChart`, `Sparkline` con 1e5 punti e `CalendarHeatmap` con 5 anni. Il disegno vero (prepaint/paint) richiede
/// una finestra: qui si misura la parte pura che il fotogramma ripete (riduzione) o clona (path in cache).
fn measure_k08() {
    let (n, w, h) = (100_000usize, 800f32, 300f32);
    let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let mid: Vec<f64> = xs.iter().map(|x| 50. + (x * 0.0007).sin() * 30. + (x * 0.37).sin() * 3.).collect();
    let (lo, hi): (Vec<f64>, Vec<f64>) = mid.iter().map(|m| (m - 8., m + 8.)).unzip();
    let (sx, sy) = (Scale { data: (0., n as f64), px: (0., w) }, Scale { data: (0., 100.), px: (h, 0.) });
    let origin = point(px(20.), px(10.));
    let build = || {
        let runs = band_runs(&xs, &mid, &lo, &hi, &sx, &sy, w as usize);
        let fills: Vec<_> = runs.iter().filter_map(|r| band_path(&r.hi, &r.lo, origin, w)).collect();
        let lines: Vec<_> = runs.iter().filter_map(|r| line_path(&r.mid, origin, w, 2.25)).collect();
        (fills, lines)
    };
    let (before, built_allocs) = (best_of(build), allocs(build));
    let cached = build();
    let after = best_of(|| cached.clone());
    println!("BandChart {n} punti: costruzione {before:.2} ms ({built_allocs} alloc, solo al cambio di dati/dimensioni), clone dalla cache {after:.3} ms ({} alloc)", allocs(|| cached.clone()));

    let spark = best_of(|| reduce(&mid, 200));
    println!("Sparkline {n} punti su 200 px: riduzione per fotogramma {spark:.3} ms, {} alloc (un Vec, indipendente da n)", allocs(|| reduce(&mid, 200)));

    let (first, last) = (days_from_civil((2021, 11, 13)), days_from_civil((2026, 11, 12)));
    let values: Vec<f64> = (first..=last).map(|d| ((d * 37) % 11) as f64 * 9.).collect();
    let rects = || {
        let grid = Grid::new(first, last).expect("intervallo");
        let (m, t) = (Metrics::fit(1000., 160., grid.weeks), quantile_levels(values.iter().copied()));
        let mut cells = Vec::with_capacity(values.len());
        for col in 0..grid.weeks {
            for row in 0..7 {
                if let Some(day) = grid.day_at(col, row) {
                    cells.push((m.origin(col, row), day, level_of(values[(day - first) as usize], &t)));
                }
            }
        }
        (cells, grid.month_labels())
    };
    let build = best_of(rects);
    let (cells, _) = rects();
    let frame = best_of(|| cells.iter().filter(|c| c.2 > 0).count());
    println!("CalendarHeatmap {} giorni ({} colonne): costruzione {build:.3} ms (solo al cambio), scorrere le celle per fotogramma {frame:.4} ms, {} alloc", cells.len(), Grid::new(first, last).map_or(0, |g| g.weeks), allocs(|| cells.iter().filter(|c| c.2 > 0).count()));
}
