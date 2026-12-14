//! `KOSMOS_FX_BENCH=1`: ms di generazione (effetto + conversione BGRA) per carta 400×240 e pannello 1280×800, a 1x e 2x,
//! mediana di 5 ripetizioni; senza finestra. Stampa righe di tabella Markdown.

use std::time::Instant;

use kosmos::presets;

use crate::effects;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

pub fn run() {
    let theme = presets::athena();
    let p = theme.palette(true);
    println!("| effetto | dimensione | scala | pixel | ms (mediana di 5) | byte immagine |");
    println!("|---|---|---|---|---|---|");
    for (lw, lh) in [(400usize, 240usize), (1280, 800)] {
        for scale in [1usize, 2] {
            let (w, h) = (lw * scale, lh * scale);
            let s = scale as f32;
            let row = |name: &str, ms: f64, bytes: usize| println!("| {name} | {lw}×{lh} | {scale}x | {w}×{h} | {ms:.1} | {bytes} |");
            let ms = median((0..5).map(|_| { let t = Instant::now(); let b = effects::scene(p, w, h, s); let _ = b.to_image(); t.elapsed().as_secs_f64() * 1e3 }).collect());
            row("sfondo (scena)", ms, w * h * 4);
            let under = effects::scene(p, w, h, s);
            for (i, name) in effects::NAMES.iter().enumerate() {
                let runs: Vec<_> = (0..5).map(|_| effects::card(i, p, w, h, s, || under.crop(0, 0, w, h))).collect();
                let bytes = runs[0].bytes;
                row(name, median(runs.into_iter().map(|m| m.ms).collect()), bytes);
            }
        }
    }
    let t = Instant::now();
    let b = effects::scene(p, 2560, 1600, 2.);
    let conv = { let t = Instant::now(); let _ = b.to_image(); t.elapsed().as_secs_f64() * 1e3 };
    println!("\nsola conversione f32→BGRA8 a 2560×1600: {conv:.1} ms (scena + conversione {:.1} ms)", t.elapsed().as_secs_f64() * 1e3);
}
