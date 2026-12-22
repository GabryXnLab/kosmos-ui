//! Misura (D32) della decimazione: `cargo run --release --features examples --example misura_plot`. Obiettivo: < 2 ms per 1e5 punti.

use std::time::Instant;

use kosmos::decimate_minmax;

fn main() {
    for n in [100_000usize, 1_000_000] {
        let xs: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let ys: Vec<f64> = xs.iter().map(|x| (x * 0.001).sin() + (x * 0.37).sin() * 0.1).collect();
        let range = (0., n as f64);
        let mut best = f64::MAX;
        let mut len = 0;
        for _ in 0..50 {
            let t = Instant::now();
            len = std::hint::black_box(decimate_minmax(std::hint::black_box(&xs), std::hint::black_box(&ys), range, 1200)).len();
            best = best.min(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("{n:>8} punti -> {len} punti, migliore di 50: {best:.3} ms");
    }
}
