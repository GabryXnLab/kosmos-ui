//! sRGB <-> OKLab <-> OKLCH (formule di Björn Ottosson): la luminosità si sposta senza cambiare tinta. Serve alla
//! derivazione dei temi e dell'accento; i componenti non lo usano.

// I coefficienti restano scritti come nella fonte.
#![allow(clippy::excessive_precision)]

use gpui_kit::{Hsla, Rgba};

/// Colore in OKLCH: luminosità percepita 0-1, croma (0 = grigio, sRGB arriva a ~0,32) e tinta in gradi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
}

fn to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn from_linear(v: f32) -> f32 {
    if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1. / 2.4) - 0.055 }
}

impl Oklch {
    /// La tinta di un colore (l'alfa si ignora).
    pub fn of(color: Hsla) -> Self {
        let rgb = color.to_rgb();
        let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(to_linear);
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        let a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
        let bb = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
        Self { l: 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, c: a.hypot(bb), h: bb.atan2(a).to_degrees().rem_euclid(360.) }
    }

    fn linear(self) -> [f32; 3] {
        let (sin, cos) = self.h.to_radians().sin_cos();
        let (a, b) = (self.c * cos, self.c * sin);
        let l = (self.l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
        let m = (self.l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
        let s = (self.l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
        [
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        ]
    }

    /// Il colore sRGB opaco: fuori gamut si riduce la croma, tenendo luminosità e tinta.
    pub fn color(self) -> Hsla {
        let fits = |v: [f32; 3]| v.iter().all(|x| (-1e-4..=1. + 1e-4).contains(x));
        let at = Self { l: self.l.clamp(0., 1.), ..self };
        let mut v = at.linear();
        if !fits(v) {
            let (mut lo, mut hi) = (0., at.c);
            for _ in 0..20 {
                let mid = (lo + hi) / 2.;
                if fits(Self { c: mid, ..at }.linear()) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            v = Self { c: lo, ..at }.linear();
        }
        let [r, g, b] = v.map(|x| from_linear(x.clamp(0., 1.)));
        Rgba { r, g, b, a: 1. }.into()
    }
}

/// Il primo punto del percorso `at(0..=1)`, in `steps` passi, che passa `ok`; in mancanza la fine del percorso.
pub(crate) fn ensure(steps: u16, at: impl Fn(f32) -> Hsla, ok: impl Fn(Hsla) -> bool) -> Hsla {
    (0..=steps).map(|i| at(f32::from(i) / f32::from(steps))).find(|c| ok(*c)).unwrap_or_else(|| at(1.))
}

#[cfg(test)]
mod tests {
    use super::Oklch;
    use crate::tokens::hex;

    fn channels(c: gpui_kit::Hsla) -> [u8; 3] {
        let c = c.to_rgb();
        [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8)
    }

    /// Valori di riferimento di bianco, nero, primari e di un grigio.
    #[test]
    fn known_values() {
        for (rgb, l, c, h) in [
            (0xFFFFFF, 1., 0., None),
            (0x000000, 0., 0., None),
            (0x808080, 0.5999, 0., None),
            (0xFF0000, 0.6280, 0.2577, Some(29.23)),
            (0x00FF00, 0.8664, 0.2948, Some(142.50)),
            (0x0000FF, 0.4520, 0.3132, Some(264.05)),
        ] {
            let o = Oklch::of(hex(rgb));
            assert!((o.l - l).abs() < 1e-3 && (o.c - c).abs() < 1e-3, "{rgb:06X}: {o:?}");
            if let Some(h) = h {
                assert!((o.h - h).abs() < 0.1, "{rgb:06X}: {o:?}");
            }
        }
    }

    #[test]
    fn round_trip() {
        for r in (0..=255u32).step_by(51) {
            for g in (0..=255u32).step_by(51) {
                for b in (0..=255u32).step_by(51) {
                    let c = hex(r << 16 | g << 8 | b);
                    assert_eq!(channels(Oklch::of(c).color()), channels(c), "{r} {g} {b}");
                }
            }
        }
    }

    /// Fuori gamut si perde croma, non tinta né luminosità.
    #[test]
    fn out_of_gamut_keeps_lightness_and_hue() {
        for h in (0..360).step_by(15) {
            for l in [0.2, 0.5, 0.8] {
                let o = Oklch::of(Oklch { l, c: 0.4, h: h as f32 }.color());
                assert!((o.l - l).abs() < 0.01 && o.c < 0.4, "{h} {l}: {o:?}");
                let d = (o.h - h as f32).rem_euclid(360.);
                assert!(d.min(360. - d) < 2., "{h} {l}: {o:?}");
            }
        }
    }
}
