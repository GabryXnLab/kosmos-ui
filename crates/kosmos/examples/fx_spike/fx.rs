//! Strada A dello spike S-10: effetti calcolati in CPU su un buffer RGBA f32 ad alfa diritto, poi convertiti una volta
//! in `RenderImage` BGRA (il formato che gpui carica nell'atlante) e dipinti come immagine in cache.
//! I colori arrivano dal chiamante (token del tema): qui non ce n'è nessuno scritto.

use std::sync::Arc;

use gpui_kit::{Hsla, RenderImage, Rgba};
use image::{Frame, ImageBuffer};

pub type Px = [f32; 4];

pub fn px(c: Hsla) -> Px {
    let r = Rgba::from(c);
    [r.r, r.g, r.b, r.a]
}

pub fn with_alpha(c: Px, a: f32) -> Px {
    [c[0], c[1], c[2], a]
}

fn mix(a: Px, b: Px, t: f32) -> Px {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Hash intero → [0, 1): rumore senza tabelle, deterministico.
fn hash(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 16_777_216.
}

pub struct Buf {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
}

impl Buf {
    fn from_fn(w: usize, h: usize, f: impl Fn(usize, usize) -> Px) -> Self {
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                px.push(f(x, y));
            }
        }
        Self { w, h, px }
    }

    /// Byte dell'immagine BGRA8 che ne esce (la stessa quantità va nell'atlante della GPU).
    pub fn image_bytes(&self) -> usize {
        self.w * self.h * 4
    }

    pub fn crop(&self, x: usize, y: usize, w: usize, h: usize) -> Buf {
        Buf::from_fn(w, h, |cx, cy| self.px[(y + cy).min(self.h - 1) * self.w + (x + cx).min(self.w - 1)])
    }

    /// BGRA8 ad alfa diritto con dithering di ±½ livello (niente bande nei gradienti lunghi).
    pub fn to_image(&self) -> Arc<RenderImage> {
        let mut raw = Vec::with_capacity(self.image_bytes());
        for (i, p) in self.px.iter().enumerate() {
            let d = hash((i % self.w) as u32, (i / self.w) as u32, 7) - 0.5;
            let q = |v: f32| (v * 255. + d).round().clamp(0., 255.) as u8;
            raw.extend_from_slice(&[q(p[2]), q(p[1]), q(p[0]), (p[3] * 255.).round().clamp(0., 255.) as u8]);
        }
        let buffer = ImageBuffer::from_raw(self.w as u32, self.h as u32, raw).expect("dimensioni coerenti col buffer");
        Arc::new(RenderImage::new(vec![Frame::new(buffer)]))
    }
}

/// Gradiente radiale: `center` e `radius` relativi (radius rispetto al lato maggiore), caduta smoothstep.
pub fn radial(w: usize, h: usize, center: (f32, f32), radius: f32, inner: Px, outer: Px) -> Buf {
    let (cx, cy, r) = (center.0 * w as f32, center.1 * h as f32, radius * w.max(h) as f32);
    Buf::from_fn(w, h, |x, y| {
        let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / r;
        mix(inner, outer, smoothstep(0., 1., d))
    })
}

/// Gradiente conico: fermate equidistanti sul giro, chiuso sulla prima.
pub fn conic(w: usize, h: usize, center: (f32, f32), start_turn: f32, stops: &[Px]) -> Buf {
    let (cx, cy, n) = (center.0 * w as f32, center.1 * h as f32, stops.len());
    Buf::from_fn(w, h, |x, y| {
        let a = (y as f32 - cy).atan2(x as f32 - cx) / std::f32::consts::TAU + 0.5 + start_turn;
        let t = a.rem_euclid(1.) * n as f32;
        let i = t as usize % n;
        mix(stops[i], stops[(i + 1) % n], t.fract())
    })
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (smoothstep(0., 1., x - ix), smoothstep(0., 1., y - iy));
    let (ix, iy) = (ix as i32 as u32, iy as i32 as u32);
    let a = hash(ix, iy, seed) + (hash(ix.wrapping_add(1), iy, seed) - hash(ix, iy, seed)) * fx;
    let b = hash(ix, iy.wrapping_add(1), seed) + (hash(ix.wrapping_add(1), iy.wrapping_add(1), seed) - hash(ix, iy.wrapping_add(1), seed)) * fx;
    a + (b - a) * fy
}

/// Rumore: fbm di value noise a 3 ottave (cella `cell` pixel) fra due colori, più grana per pixel.
pub fn noise(w: usize, h: usize, cell: f32, a: Px, b: Px, grain: f32, seed: u32) -> Buf {
    Buf::from_fn(w, h, |x, y| {
        let (u, v) = (x as f32 / cell, y as f32 / cell);
        let n = 0.57 * value_noise(u, v, seed) + 0.29 * value_noise(u * 2., v * 2., seed + 1) + 0.14 * value_noise(u * 4., v * 4., seed + 2);
        let g = (hash(x as u32, y as u32, seed + 3) - 0.5) * grain;
        let c = mix(a, b, smoothstep(0.25, 0.75, n));
        [c[0] + g, c[1] + g, c[2] + g, c[3]]
    })
}

/// Maschera sfumata: alfa moltiplicato per un rettangolo arrotondato (raggio `radius`) con bordo morbido largo
/// `feather` pixel, più una dissolvenza verso il basso dall'altezza relativa `fade_from`.
pub fn feather(buf: &mut Buf, radius: f32, feather: f32, fade_from: f32) {
    let (hw, hh) = (buf.w as f32 / 2., buf.h as f32 / 2.);
    let (w, h) = (buf.w, buf.h);
    for y in 0..h {
        let fade = 1. - smoothstep(fade_from, 1., y as f32 / h as f32);
        for x in 0..w {
            let (qx, qy) = ((x as f32 + 0.5 - hw).abs() - (hw - radius - feather), (y as f32 + 0.5 - hh).abs() - (hh - radius - feather));
            let d = qx.max(0.).hypot(qy.max(0.)) + qx.max(qy).min(0.) - radius;
            buf.px[y * w + x][3] *= (1. - smoothstep(-feather, 0., d)) * fade;
        }
    }
}

/// Velo: mescola il colore verso `c.rgb` in misura `c.a`, alfa invariato.
pub fn tint(buf: &mut Buf, c: Px) {
    for p in &mut buf.px {
        let a = p[3];
        *p = mix(*p, with_alpha(c, a), c[3]);
    }
}

fn transpose(src: &[Px], w: usize, h: usize) -> Vec<Px> {
    let mut out = vec![[0.; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            out[x * h + y] = src[y * w + x];
        }
    }
    out
}

/// Sfocatura gaussiana separabile vera: nucleo di raggio 3σ, bordo ripetuto. Costo ∝ pixel × σ.
pub fn blur_gauss(buf: &mut Buf, sigma: f32) {
    let r = (3. * sigma).ceil() as i32;
    let mut k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2. * sigma * sigma)).exp()).collect();
    let s: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= s);
    let pass = |src: &[Px], w: usize, h: usize| -> Vec<Px> {
        let mut out = vec![[0.; 4]; w * h];
        for y in 0..h {
            let row = &src[y * w..(y + 1) * w];
            for x in 0..w {
                let mut acc = [0.; 4];
                for (j, kv) in k.iter().enumerate() {
                    let p = row[(x as i32 + j as i32 - r).clamp(0, w as i32 - 1) as usize];
                    for c in 0..4 {
                        acc[c] += p[c] * kv;
                    }
                }
                out[y * w + x] = acc;
            }
        }
        out
    };
    // Righe, trasposta, righe, trasposta: entrambe le passate leggono memoria contigua.
    let t = transpose(&pass(&buf.px, buf.w, buf.h), buf.w, buf.h);
    buf.px = transpose(&pass(&t, buf.h, buf.w), buf.h, buf.w);
}

/// Larghezze di 3 box che approssimano una gaussiana di deviazione `sigma` (W. Jarosz / I. Kutskir).
fn box_radii(sigma: f32) -> [usize; 3] {
    let ideal = (12. * sigma * sigma / 3. + 1.).sqrt();
    let wl = { let w = ideal.floor() as i32; if w % 2 == 0 { w - 1 } else { w } };
    let m = ((12. * sigma * sigma - 3. * (wl * wl) as f32 - 12. * wl as f32 - 9.) / (-4. * wl as f32 - 4.)).round() as i32;
    let size = |i: i32| if i < m { wl } else { wl + 2 };
    [0, 1, 2].map(|i| ((size(i) - 1) / 2).max(0) as usize)
}

fn box_rows(src: &[Px], w: usize, h: usize, r: usize) -> Vec<Px> {
    let mut out = vec![[0.; 4]; w * h];
    let inv = 1. / (2 * r + 1) as f32;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let at = |i: isize| row[i.clamp(0, w as isize - 1) as usize];
        let mut acc = [0.; 4];
        for i in -(r as isize)..=r as isize {
            let p = at(i);
            (0..4).for_each(|c| acc[c] += p[c]);
        }
        for x in 0..w {
            out[y * w + x] = acc.map(|v| v * inv);
            let (add, sub) = (at(x as isize + r as isize + 1), at(x as isize - r as isize));
            (0..4).for_each(|c| acc[c] += add[c] - sub[c]);
        }
    }
    out
}

/// Sfocatura approssimata con 3 box per asse (somme correnti): costo ∝ pixel, indipendente da σ.
pub fn blur_box3(buf: &mut Buf, sigma: f32) {
    let radii = box_radii(sigma);
    let mut px = std::mem::take(&mut buf.px);
    for r in radii {
        px = box_rows(&px, buf.w, buf.h, r);
    }
    px = transpose(&px, buf.w, buf.h);
    for r in radii {
        px = box_rows(&px, buf.h, buf.w, r);
    }
    buf.px = transpose(&px, buf.h, buf.w);
}

/// Sfondo noto e statico: base, macchie radiali e righe diagonali nette (perché la sfocatura si veda).
pub struct Blob {
    pub center: (f32, f32),
    pub radius: f32,
    pub color: Px,
}

pub fn scene(w: usize, h: usize, base: Px, blobs: &[Blob], stripe: Px, stripe_px: f32) -> Buf {
    let m = w.max(h) as f32;
    Buf::from_fn(w, h, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let mut c = base;
        for b in blobs {
            let d = ((fx - b.center.0 * w as f32).powi(2) + (fy - b.center.1 * h as f32).powi(2)).sqrt() / (b.radius * m);
            c = mix(c, with_alpha(b.color, 1.), b.color[3] * (1. - smoothstep(0., 1., d)));
        }
        if ((fx + fy) / stripe_px) as i32 % 6 == 0 {
            c = mix(c, with_alpha(stripe, 1.), stripe[3]);
        }
        c
    })
}
