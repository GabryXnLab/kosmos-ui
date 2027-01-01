//! Pixel calcolati una volta in Rust per ciò che a schermo sta fermo: la GPU riceve una sola immagine per superficie,
//! già sfocata, tinta, ritagliata e con la sua ombra. Nessuna dipendenza da finestra: si prova coi soli numeri.

use std::sync::Arc;

use gpui_kit::{Hsla, RenderImage, Rgba};
use image::{Frame, ImageBuffer};

use crate::tokens::glass::{Drop, GlassStyle};

pub(super) type Rgb = [f32; 3];

pub(super) fn split(c: Hsla) -> (Rgb, f32) {
    let r = Rgba::from(c);
    ([r.r, r.g, r.b], r.a)
}

fn over(under: Rgb, (c, a): (Rgb, f32)) -> Rgb {
    [0, 1, 2].map(|i| under[i] + (c[i] - under[i]) * a)
}

/// Pixel opachi o con alfa diritto, componenti 0-1.
#[derive(Clone)]
pub(super) struct Buf {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

impl Buf {
    pub fn from_fn(w: usize, h: usize, mut f: impl FnMut(usize, usize) -> [f32; 4]) -> Self {
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                px.push(f(x, y));
            }
        }
        Self { w, h, px }
    }

    /// Dai byte BGRA di un'immagine già decodificata; `None` se è vuota.
    pub fn from_image(image: &RenderImage) -> Option<Self> {
        let size = image.size(0);
        let (w, h) = (usize::try_from(size.width.0).ok()?, usize::try_from(size.height.0).ok()?);
        let px: Vec<[f32; 4]> = image.as_bytes(0)?.as_chunks::<4>().0.iter().map(|b| [b[2], b[1], b[0], b[3]].map(|v| f32::from(v) / 255.)).collect();
        (w > 0 && h > 0 && px.len() == w * h).then_some(Self { w, h, px })
    }

    /// Bilineare; `x` e `y` in pixel, coi centri a metà.
    pub fn sample(&self, x: f32, y: f32) -> [f32; 4] {
        let (x, y) = ((x - 0.5).clamp(0., (self.w - 1) as f32), (y - 0.5).clamp(0., (self.h - 1) as f32));
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (tx, ty) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize| self.px[y * self.w + x];
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        std::array::from_fn(|i| {
            let top = a[i] + (b[i] - a[i]) * tx;
            top + (c[i] + (d[i] - c[i]) * tx - top) * ty
        })
    }

    fn halved(&self) -> Self {
        Self::from_fn((self.w / 2).max(1), (self.h / 2).max(1), |x, y| self.sample((x * 2 + 1) as f32, (y * 2 + 1) as f32))
    }

    /// Riempie `w`×`h` centrando e tagliando ciò che avanza.
    pub fn cover(&self, w: usize, h: usize) -> Self {
        let ratio = |b: &Self| (b.w as f32 / w as f32).min(b.h as f32 / h as f32);
        if ratio(self) >= 2. {
            return self.halved().cover(w, h);
        }
        let k = ratio(self);
        let (ox, oy) = ((self.w as f32 - w as f32 * k) / 2., (self.h as f32 - h as f32 * k) / 2.);
        Self::from_fn(w, h, |x, y| self.sample(ox + (x as f32 + 0.5) * k, oy + (y as f32 + 0.5) * k))
    }

    /// Tre passate di media mobile per asse: il costo non dipende da `sigma`.
    pub fn blur(&mut self, sigma: f32) {
        // Varianza di tre box di lato 2r+1: 3·((2r+1)²−1)/12.
        let r = (((4. * sigma * sigma + 1.).sqrt() - 1.) / 2.).round() as usize;
        for _ in 0..2 {
            for _ in 0..3 {
                self.px = box_rows(&self.px, self.w, r);
            }
            *self = Self::from_fn(self.h, self.w, |x, y| self.px[x * self.w + y]);
        }
    }

    pub fn saturate(&mut self, k: f32) {
        for p in &mut self.px {
            let luma = 0.213 * p[0] + 0.715 * p[1] + 0.072 * p[2];
            (0..3).for_each(|i| p[i] = (luma + (p[i] - luma) * k).clamp(0., 1.));
        }
    }

    /// Stende `c` su ogni pixel.
    pub fn veil(&mut self, c: (Rgb, f32)) {
        for p in &mut self.px {
            let v = over([p[0], p[1], p[2]], c);
            *p = [v[0], v[1], v[2], p[3]];
        }
    }

    /// BGRA8 ad alfa diritto, con mezzo livello di rumore fisso: niente bande nei gradienti lunghi.
    pub fn to_image(&self) -> Arc<RenderImage> {
        let mut raw = Vec::with_capacity(self.px.len() * 4);
        for (i, p) in self.px.iter().enumerate() {
            let mut n = (i as u32).wrapping_mul(0x9e37_79b9);
            n = (n ^ (n >> 15)).wrapping_mul(0x85eb_ca6b);
            let d = ((n >> 13) & 0xffff) as f32 / 65_535. - 0.5;
            let q = |v: f32| (v * 255. + d).round().clamp(0., 255.) as u8;
            raw.extend_from_slice(&[q(p[2]), q(p[1]), q(p[0]), (p[3] * 255.).round().clamp(0., 255.) as u8]);
        }
        let buffer = ImageBuffer::from_raw(self.w as u32, self.h as u32, raw).unwrap_or_default();
        Arc::new(RenderImage::new(vec![Frame::new(buffer)]))
    }
}

fn box_rows(src: &[[f32; 4]], w: usize, r: usize) -> Vec<[f32; 4]> {
    let mut out = Vec::with_capacity(src.len());
    let inv = 1. / (2 * r + 1) as f32;
    for row in src.chunks_exact(w) {
        let at = |i: isize| row[i.clamp(0, w as isize - 1) as usize];
        let mut acc = [0.; 4];
        for i in -(r as isize)..=r as isize {
            (0..4).for_each(|c| acc[c] += at(i)[c]);
        }
        for x in 0..w as isize {
            out.push(acc.map(|v| v * inv));
            let (add, sub) = (at(x + r as isize + 1), at(x - r as isize));
            (0..4).for_each(|c| acc[c] += add[c] - sub[c]);
        }
    }
    out
}

/// Rettangolo `w`×`h` con gli angoli a superellisse.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    half: (f32, f32),
    radius: f32,
    curve: f32,
}

impl Shape {
    pub fn new(w: f32, h: f32, radius: f32, curve: f32) -> Self {
        Self { half: (w / 2., h / 2.), radius: radius.min(w / 2.).min(h / 2.).max(0.001), curve }
    }

    /// Distanza (circa) dal bordo del punto `x`, `y` misurato dall'angolo in alto a sinistra: negativa dentro.
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let r = self.radius;
        let (qx, qy) = ((x - self.half.0).abs() - self.half.0 + r, (y - self.half.1).abs() - self.half.1 + r);
        if qx <= 0. || qy <= 0. {
            return qx.max(qy) - r;
        }
        let n = self.curve;
        let (u, v) = (qx / r, qy / r);
        let f = (u.powf(n) + v.powf(n)).powf(1. / n);
        let slope = ((u / f).powf(n - 1.)).hypot((v / f).powf(n - 1.));
        (f - 1.) * r / slope.max(0.001)
    }
}

/// Margine attorno alla sagoma che contiene la sua ombra.
pub(super) fn margin(drop: Drop, scale: f32) -> usize {
    if drop.alpha <= 0. { 0 } else { ((drop.dy + 3.0 * drop.sigma - drop.shrink).max(0.) * scale).ceil() as usize }
}

/// Ombra gaussiana di un rettangolo lungo un asse: quota coperta, per pixel.
fn shade(len: usize, from: f32, to: f32, sigma: f32) -> Vec<f32> {
    // Integrale della gaussiana, approssimazione logistica (errore sotto l'1%).
    let cdf = |v: f32| 1. / (1. + (-1.702 * v).exp());
    (0..len).map(|i| i as f32 + 0.5).map(|p| (cdf((p - from) / sigma) - cdf((p - to) / sigma)).max(0.)).collect()
}

/// Compone una sagoma `w`×`h` con la sua ombra: `fill` dà colore e opacità nel punto e riceve la distanza dal bordo.
pub(super) fn compose(w: usize, h: usize, shape: Shape, drop: Drop, scale: f32, fill: impl Fn(f32, f32, f32) -> (Rgb, f32)) -> Buf {
    let m = margin(drop, scale);
    let (tw, th) = (w + 2 * m, h + 2 * m);
    let (s, inset, dy) = ((drop.sigma * scale).max(0.1), drop.shrink * scale, drop.dy * scale);
    let (mf, wf, hf) = (m as f32, w as f32, h as f32);
    let cols = shade(tw, mf + inset, mf + wf - inset, s);
    let rows = shade(th, mf + inset + dy, mf + hf - inset + dy, s);
    Buf::from_fn(tw, th, |px, py| {
        let (x, y) = (px as f32 + 0.5 - mf, py as f32 + 0.5 - mf);
        let d = shape.distance(x, y);
        let cover = (0.5 - d).clamp(0., 1.);
        let shadow = (1. - cover) * drop.alpha * cols[px] * rows[py];
        if cover <= 0. {
            return [0., 0., 0., shadow];
        }
        let (c, own) = fill(x, y, d);
        let a = cover * own + shadow;
        let c = c.map(|v| v * cover * own / a.max(f32::EPSILON));
        [c[0], c[1], c[2], a]
    })
}

/// Stende `top` su `under`, tutti e due con la loro opacità.
pub(super) fn stack((c, a): (Rgb, f32), top: (Rgb, f32)) -> (Rgb, f32) {
    let out = top.1 + a * (1. - top.1);
    if out <= 0. {
        return (c, 0.);
    }
    ([0, 1, 2].map(|i| (top.0[i] * top.1 + c[i] * a * (1. - top.1)) / out), out)
}

/// Superficie traslucida: `under` dà lo sfondo già sfocato nel punto della sagoma. Senza, resta ciò che gli si stende
/// sopra (tinta, luce, bordo) e l'ombra: vale in ogni posto, ed è ciò che si mostra mentre la superficie si muove.
pub(super) fn glass(w: usize, h: usize, st: &GlassStyle, scale: f32, under: Option<&dyn Fn(f32, f32) -> Rgb>) -> Buf {
    let shape = Shape::new(w as f32, h as f32, st.radius * scale, st.curve);
    let (tint, border, rim) = (split(st.tint), split(st.border), split(st.rim));
    let line = scale.max(1.);
    compose(w, h, shape, st.drop, scale, |x, y, d| {
        let c = under.map_or(([0.; 3], 0.), |f| (f(x, y), 1.));
        // All'interno, quasi tutta la superficie, luce e bordo valgono zero (`distance` cambia al più di `line` su `line` pixel).
        if d < -(2. * line + 1.) {
            return stack(c, tint);
        }
        // Luce dall'alto: la stessa sagoma scesa di un filo, dove non copre più.
        let lit = (shape.distance(x, y - line) + line + 0.5).clamp(0., 1.);
        let edge = (d + line + 0.5).clamp(0., 1.);
        stack(stack(stack(c, tint), (rim.0, rim.1 * lit)), (border.0, border.1 * edge))
    })
}

#[cfg(test)]
#[path = "raster_tests.rs"]
mod tests;
