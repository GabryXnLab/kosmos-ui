//! Le sei carte dello spike e lo sfondo, costruiti dai token della palette; usati dalla finestra e dal banco di misura.

use std::sync::Arc;
use std::time::Instant;

use gpui_kit::RenderImage;
use kosmos::Palette;

use crate::fx::{self, Blob, Buf, Px};

pub const NAMES: [&str; 6] = ["radiale", "conico", "rumore", "maschera", "vetro gauss", "vetro box×3"];

pub struct Made {
    pub image: Arc<RenderImage>,
    pub ms: f64,
    pub bytes: usize,
}

fn timed(f: impl FnOnce() -> Buf) -> Made {
    let t = Instant::now();
    let b = f();
    let image = b.to_image();
    Made { image, ms: t.elapsed().as_secs_f64() * 1e3, bytes: b.image_bytes() }
}

pub fn scene(p: &Palette, w: usize, h: usize, scale: f32) -> Buf {
    let blobs = [
        Blob { center: (0.18, 0.2), radius: 0.35, color: fx::with_alpha(fx::px(p.primary), 0.9) },
        Blob { center: (0.8, 0.3), radius: 0.3, color: fx::with_alpha(fx::px(p.accent), 0.8) },
        Blob { center: (0.55, 0.85), radius: 0.4, color: fx::with_alpha(fx::px(p.series[2]), 0.75) },
    ];
    fx::scene(w, h, fx::px(p.desk), &blobs, fx::with_alpha(fx::px(p.line_strong), 0.3), 6. * scale)
}

/// Carta `i` di `NAMES` a `w`×`h` pixel fisici; `under` è la porzione di sfondo sotto la carta (per il vetro).
pub fn card(i: usize, p: &Palette, w: usize, h: usize, scale: f32, under: impl FnOnce() -> Buf) -> Made {
    let surface = fx::px(p.surface);
    match i {
        0 => timed(|| fx::radial(w, h, (0.3, 0.25), 0.9, fx::px(p.primary), surface)),
        1 => timed(|| {
            let stops: Vec<Px> = p.series[..5].iter().map(|c| fx::px(*c)).collect();
            fx::conic(w, h, (0.5, 0.5), 0., &stops)
        }),
        2 => timed(|| fx::noise(w, h, 48. * scale, surface, fx::px(p.accent), 0.06, 11)),
        3 => timed(|| {
            let mut b = fx::radial(w, h, (0.5, 0.0), 1.0, fx::px(p.accent), fx::px(p.primary));
            fx::feather(&mut b, 16. * scale, 28. * scale, 0.55);
            b
        }),
        _ => timed(|| {
            let mut b = under();
            if i == 4 { fx::blur_gauss(&mut b, 18. * scale) } else { fx::blur_box3(&mut b, 18. * scale) }
            fx::tint(&mut b, fx::with_alpha(surface, 0.35));
            b
        }),
    }
}
