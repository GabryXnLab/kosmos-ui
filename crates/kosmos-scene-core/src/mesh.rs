use glam::Vec3;

use crate::{Aabb, SceneError};

/// Triangles in the space of their node. Checked once, when it enters the scene.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    /// Without them the scene computes smooth ones ([`Mesh::smooth_normals`]).
    pub normals: Option<Vec<[f32; 3]>>,
    /// Three per triangle, counter-clockwise seen from outside.
    pub indices: Vec<u32>,
    pub uvs: Option<Vec<[f32; 2]>>,
    /// sRGB and straight alpha, multiplied by the material: a scalar field becomes colors here.
    pub colors: Option<Vec<[u8; 4]>>,
    pub skin: Option<SkinWeights>,
    pub morphs: Vec<MorphTarget>,
}

/// Four influences per vertex, on the joints of the node's skin.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SkinWeights {
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
}

/// Displacements of a few vertices: `vertices[i]` moves by `positions[i]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MorphTarget {
    pub name: String,
    pub vertices: Vec<u32>,
    pub positions: Vec<[f32; 3]>,
    pub normals: Option<Vec<[f32; 3]>>,
}

impl Mesh {
    /// Box with flat faces.
    pub fn cuboid(center: [f32; 3], size: [f32; 3]) -> Self {
        let mut mesh = Self { normals: Some(Vec::with_capacity(24)), ..Self::default() };
        for axis in 0..3 {
            // (u, v, axis) is right-handed, so the corners below turn counter-clockwise around +axis.
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for side in [-0.5_f32, 0.5] {
                let first = mesh.positions.len() as u32;
                let mut normal = [0.0; 3];
                normal[axis] = side.signum();
                for (du, dv) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                    let mut p = center;
                    p[axis] += side * size[axis];
                    p[u] += du * size[u];
                    p[v] += dv * size[v];
                    mesh.positions.push(p);
                    mesh.normals.get_or_insert_default().push(normal);
                }
                let quad = if side > 0.0 { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
                mesh.indices.extend(quad.map(|i| first + i));
            }
        }
        mesh
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// `None` without vertices.
    pub fn bounds(&self) -> Option<Aabb> {
        Aabb::from_points(self.positions.iter().map(|p| p.map(f64::from)))
    }

    /// One normal per vertex, the mean of its faces weighted by area. A vertex without area gets +Z.
    pub fn smooth_normals(&self) -> Vec<[f32; 3]> {
        let mut sums = vec![Vec3::ZERO; self.positions.len()];
        for t in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(self.positions[i as usize]));
            let face = (b - a).cross(c - a);
            for i in t {
                sums[*i as usize] += face;
            }
        }
        sums.into_iter().map(|n| n.normalize_or(Vec3::Z).to_array()).collect()
    }

    pub(crate) fn check(&self) -> Result<(), SceneError> {
        let vertices = self.positions.len();
        let same = |attribute, found, expected| {
            if found == expected { Ok(()) } else { Err(SceneError::LengthMismatch { attribute, found, expected }) }
        };
        let in_range = |indices: &[u32]| match indices.iter().find(|i| **i as usize >= vertices) {
            Some(&index) => Err(SceneError::IndexOutOfRange { index, vertices }),
            None => Ok(()),
        };
        let finite = |name, values: &[[f32; 3]]| {
            if values.iter().flatten().all(|v| v.is_finite()) { Ok(()) } else { Err(SceneError::NotFinite(name)) }
        };
        if !self.indices.len().is_multiple_of(3) {
            return Err(SceneError::PartialTriangle(self.indices.len()));
        }
        in_range(&self.indices)?;
        finite("positions", &self.positions)?;
        if let Some(normals) = &self.normals {
            same("normals", normals.len(), vertices)?;
            finite("normals", normals)?;
        }
        if let Some(uvs) = &self.uvs {
            same("uvs", uvs.len(), vertices)?;
        }
        if let Some(colors) = &self.colors {
            same("colors", colors.len(), vertices)?;
        }
        if let Some(skin) = &self.skin {
            same("skin joints", skin.joints.len(), vertices)?;
            same("skin weights", skin.weights.len(), vertices)?;
            if !skin.weights.iter().flatten().all(|w| w.is_finite()) {
                return Err(SceneError::NotFinite("skin weights"));
            }
        }
        for morph in &self.morphs {
            in_range(&morph.vertices)?;
            same("morph positions", morph.positions.len(), morph.vertices.len())?;
            finite("morph positions", &morph.positions)?;
            if let Some(normals) = &morph.normals {
                same("morph normals", normals.len(), morph.vertices.len())?;
                finite("morph normals", normals)?;
            }
        }
        Ok(())
    }
}
