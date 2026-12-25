//! La scena della prova, senza wgpu: 200 mesh da 500 triangoli e un corpo da 80.000 con pelle a 21 giunti.
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::TAU;

pub const GIUNTI: usize = 21;
pub const MESH: usize = 200;
const PASSO: f32 = 0.17;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertice {
    pub p: [f32; 3],
    pub n: [f32; 3],
    pub giunti: [u8; 4],
    pub pesi: [u8; 4],
}

/// Griglia chiusa `giri` × `spicchi` (2 triangoli a cella) da una funzione posizione; normali per differenze.
fn griglia(giri: u32, spicchi: u32, f: impl Fn(f32, f32) -> Vec3) -> (Vec<Vertice>, Vec<u32>) {
    let (mut v, mut i) = (vec![], vec![]);
    for a in 0..=giri {
        for b in 0..=spicchi {
            let (s, t) = (a as f32 / giri as f32, b as f32 / spicchi as f32);
            let e = 1e-3;
            let n = (f(s, t + e) - f(s, t - e)).cross(f(s + e, t) - f(s - e, t)).normalize_or(Vec3::Y);
            v.push(Vertice { p: f(s, t).into(), n: n.into(), giunti: [0; 4], pesi: [255, 0, 0, 0] });
        }
    }
    for a in 0..giri {
        for b in 0..spicchi {
            let k = a * (spicchi + 1) + b;
            let g = k + spicchi + 1;
            i.extend([k, g, k + 1, k + 1, g, g + 1]);
        }
    }
    (v, i)
}

/// Toro: 10 × 25 × 2 = 500 triangoli, forma diversa per ogni `k` (geometria propria, non istanze).
pub fn mesh(k: usize) -> (Vec<Vertice>, Vec<u32>) {
    let r = 0.10 + 0.06 * ((k * 7 % 11) as f32 / 10.0);
    griglia(25, 10, move |s, t| {
        let (a, b) = (s * TAU, t * TAU);
        let d = 0.24 + r * b.cos();
        vec3(d * a.cos(), r * b.sin(), d * a.sin())
    })
}

/// Corpo: 200 × 200 × 2 = 80.000 triangoli, quattro influenze per vertice (B-spline cubica fra i giunti).
pub fn corpo() -> (Vec<Vertice>, Vec<u32>) {
    let (mut v, i) = griglia(200, 200, |s, t| {
        let y = s * PASSO * (GIUNTI - 1) as f32;
        let r = (0.02 + 0.42 * (s * 3.1).sin().max(0.0).powf(0.6)) * (1.0 + 0.18 * (s * 26.0).sin() + 0.05 * (t * TAU * 8.0).cos());
        let a = -t * TAU;
        vec3(r * a.cos(), y, r * a.sin())
    });
    for q in &mut v {
        let x = q.p[1] / PASSO;
        let base = x.floor();
        let f = x - base;
        let w = [(1. - f).powi(3), 3. * f.powi(3) - 6. * f * f + 4., -3. * f.powi(3) + 3. * f * f + 3. * f + 1., f.powi(3)];
        let mut resto = 255;
        for n in [0, 2, 3, 1] {
            q.giunti[n] = (base as i32 + n as i32 - 1).clamp(0, GIUNTI as i32 - 1) as u8;
            q.pesi[n] = if n == 1 { resto } else { (w[n] / 6. * 255.) as u8 };
            resto -= q.pesi[n].min(resto);
        }
    }
    (v, i)
}

pub fn colore(k: usize) -> [f32; 4] {
    let h = (k as f32 * 0.618).fract() * TAU;
    [0.45 + 0.3 * h.cos(), 0.45 + 0.3 * (h - 2.1).cos(), 0.45 + 0.3 * (h + 2.1).cos(), 1.0]
}

pub fn posa(k: usize, t: f32) -> (Vec3, Quat) {
    let anello = 1.4 + (k / 40) as f32 * 0.85;
    let a = (k % 40) as f32 / 40.0 * TAU + (k / 40) as f32 * 0.08 + t * 0.1;
    let y = 0.5 + 0.25 * (t * 2.0 + k as f32).sin();
    (vec3(anello * a.cos(), y, anello * a.sin()), Quat::from_rotation_x(t + k as f32) * Quat::from_rotation_z(k as f32))
}

/// Rotazione locale di un giunto; periodo `PERIODO` secondi, uguale per tutti.
pub const PERIODO: f32 = TAU / 1.5;
pub fn giunto(g: usize, t: f32) -> Quat {
    let f = 1.5 * t + g as f32 * 0.35;
    Quat::from_rotation_z(0.11 * f.sin()) * Quat::from_rotation_x(0.07 * f.cos())
}
pub fn passo(g: usize) -> Vec3 {
    if g == 0 { Vec3::ZERO } else { vec3(0., PASSO, 0.) }
}
pub fn palette(t: f32) -> [[[f32; 4]; 4]; GIUNTI] {
    let mut m = Mat4::IDENTITY;
    std::array::from_fn(|g| {
        m *= Mat4::from_rotation_translation(giunto(g, t), passo(g));
        (m * Mat4::from_translation(vec3(0., -PASSO * g as f32, 0.))).to_cols_array_2d()
    })
}

pub const OCCHIO: Vec3 = vec3(4.6, 4.2, 6.6);
pub const MIRA: Vec3 = vec3(0., 1.2, 0.);
pub const FOV: f32 = 0.75;
/// Direzione verso cui va la luce.
pub const LUCE: Vec3 = vec3(-0.55, -1.0, -0.35);
