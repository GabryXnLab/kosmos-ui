//! Meshes from a fixed seed, for the tests and for `examples/misura_pick.rs`.

use kosmos_scene_core::{Mesh, glam::DVec3};

/// SplitMix64 with a fixed seed: the same rays at every run.
pub struct Random(pub u64);

impl Random {
    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.unit() * (hi - lo)
    }

    pub fn point(&mut self, half: f64) -> DVec3 {
        DVec3::new(self.between(-half, half), self.between(-half, half), self.between(-half, half))
    }
}

/// A lumpy sphere, counter-clockwise seen from outside.
pub fn blob(random: &mut Random, rings: u32, segments: u32) -> Mesh {
    let mut mesh = Mesh::default();
    for ring in 0..=rings {
        let polar = std::f64::consts::PI * f64::from(ring) / f64::from(rings);
        for segment in 0..segments {
            let around = std::f64::consts::TAU * f64::from(segment) / f64::from(segments);
            let radius = random.between(0.6, 1.4);
            let p = DVec3::new(polar.sin() * around.cos(), polar.sin() * around.sin(), polar.cos()) * radius;
            mesh.positions.push(p.as_vec3().to_array());
        }
    }
    for ring in 0..rings {
        for segment in 0..segments {
            let a = ring * segments + segment;
            let b = ring * segments + (segment + 1) % segments;
            let (c, d) = (a + segments, b + segments);
            mesh.indices.extend([a, c, d, a, d, b]);
        }
    }
    mesh
}

/// Loose triangles of very different sizes.
pub fn soup(random: &mut Random, triangles: u32) -> Mesh {
    let mut mesh = Mesh::default();
    for i in 0..triangles {
        let center = random.point(1.0);
        let size = if i % 20 == 0 { 0.8 } else { 0.15 };
        for _ in 0..3 {
            mesh.positions.push((center + random.point(size)).as_vec3().to_array());
        }
        mesh.indices.extend([3 * i, 3 * i + 1, 3 * i + 2]);
    }
    mesh
}
