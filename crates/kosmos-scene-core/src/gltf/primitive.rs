//! Primitives: one [`Mesh`] each.

use ::gltf::json::{self, mesh::Semantic, validation::Checked};

use crate::{MaterialId, Mesh, MeshId, MorphTarget, SceneError, SkinWeights};

use super::{Loader, accessor::Kind, invalid, item, material::srgb};

/// Vertices and their displacements, by increasing index.
type Moves = Vec<(u32, [f32; 3])>;

/// What a node needs to draw one primitive.
pub(super) struct Primitive {
    pub mesh: MeshId,
    pub material: Option<MaterialId>,
    pub morph_weights: Vec<f32>,
}

impl Loader<'_> {
    /// The primitives of a mesh as `node` shows them; a mesh shared by many nodes is read once.
    pub(super) fn primitives(&mut self, index: usize, node: &json::Node) -> Result<Vec<Primitive>, SceneError> {
        let mesh = item(&self.root.meshes, index, "mesh")?;
        // Read once, by the first node that shows the mesh.
        let mut names = None;
        let targets = mesh.primitives.first().and_then(|p| p.targets.as_ref()).map_or(0, Vec::len);
        let weights = node.weights.as_deref().or(mesh.weights.as_deref()).unwrap_or_default();
        if !weights.is_empty() && weights.len() != targets {
            return Err(invalid("as many morph weights as morph targets are needed"));
        }
        let mut out = Vec::with_capacity(mesh.primitives.len());
        for (number, primitive) in mesh.primitives.iter().enumerate() {
            if primitive.targets.as_ref().map_or(0, Vec::len) != targets {
                return Err(invalid("the primitives of a mesh have different morph targets"));
            }
            let material = primitive.material.map(|m| self.material(m.value())).transpose()?;
            let id = match self.meshes.get(&(index, number)) {
                Some(&id) => id,
                None => {
                    let data = self.mesh(primitive, names.get_or_insert_with(|| target_names(mesh)))?;
                    let id = self.scene.add_mesh(data)?;
                    self.meshes.insert((index, number), id);
                    id
                }
            };
            let morph_weights = self.buffer.budget.copy(weights)?;
            out.push(Primitive { mesh: id, material, morph_weights });
        }
        Ok(out)
    }

    fn mesh(&mut self, source: &json::mesh::Primitive, names: &[String]) -> Result<Mesh, SceneError> {
        if source.mode != Checked::Valid(json::mesh::Mode::Triangles) {
            return Err(invalid("only triangle primitives are supported"));
        }
        let find = |semantic: Semantic| source.attributes.get(&Checked::Valid(semantic)).map(|a| a.value());
        let position = find(Semantic::Positions).ok_or_else(|| invalid("a primitive has no positions"))?;
        // The base positions must be real bytes: their count bounds the work of everything else.
        if item(&self.root.accessors, position, "accessor")?.buffer_view.is_none() {
            return Err(invalid("positions without a buffer view"));
        }
        let vertices = self.buffer.count(position)?;
        let mut mesh = Mesh { positions: self.buffer.arrays::<3>(position, Kind::Vec3)?, ..Mesh::default() };
        mesh.normals = match find(Semantic::Normals) {
            Some(a) => Some(self.per_vertex::<3>(a, Kind::Vec3, vertices)?),
            None => None,
        };
        mesh.indices = match source.indices {
            Some(a) => self.buffer.unsigned(a.value(), Kind::Scalar)?,
            None => (0..u32::try_from(vertices).map_err(|_| invalid("too many vertices"))?).collect(),
        };
        let texcoord = source.material.map(|m| item(&self.root.materials, m.value(), "material")).transpose()?;
        let texcoord = texcoord.and_then(|m| m.pbr_metallic_roughness.base_color_texture.as_ref());
        mesh.uvs = match find(Semantic::TexCoords(texcoord.map_or(0, |t| t.tex_coord))) {
            Some(a) => Some(self.per_vertex::<2>(a, Kind::Vec2, vertices)?),
            None => None,
        };
        mesh.colors = find(Semantic::Colors(0)).map(|a| self.colors(a, vertices)).transpose()?;
        mesh.skin = match (find(Semantic::Joints(0)), find(Semantic::Weights(0))) {
            (Some(joints), Some(weights)) => Some(self.skin_weights(joints, weights, vertices)?),
            (None, None) => None,
            _ => return Err(invalid("joints and weights go together")),
        };
        for (i, target) in source.targets.iter().flatten().enumerate() {
            let name = names.get(i).map_or("", String::as_str);
            self.buffer.budget.spend(size_of::<MorphTarget>() + name.len())?;
            let positions = target.positions.map(|a| self.displacements(a.value(), vertices)).transpose()?;
            let normals = target.normals.map(|a| self.displacements(a.value(), vertices)).transpose()?;
            mesh.morphs.push(morph(name.to_owned(), positions, normals));
        }
        Ok(mesh)
    }

    /// Checked before reading: a count that does not match costs nothing.
    fn same_length(&self, accessor: usize, vertices: usize) -> Result<(), SceneError> {
        if self.buffer.count(accessor)? != vertices {
            return Err(invalid("an attribute or morph target has not one value per vertex"));
        }
        Ok(())
    }

    fn per_vertex<const N: usize>(
        &mut self,
        accessor: usize,
        kind: Kind,
        vertices: usize,
    ) -> Result<Vec<[f32; N]>, SceneError> {
        self.same_length(accessor, vertices)?;
        self.buffer.arrays::<N>(accessor, kind)
    }

    fn displacements(&mut self, accessor: usize, vertices: usize) -> Result<Moves, SceneError> {
        self.same_length(accessor, vertices)?;
        self.buffer.displacements(accessor)
    }

    /// `COLOR_0` is linear and may have no alpha.
    fn colors(&mut self, accessor: usize, vertices: usize) -> Result<Vec<[u8; 4]>, SceneError> {
        self.same_length(accessor, vertices)?;
        let kind = match item(&self.root.accessors, accessor, "accessor")?.type_ {
            Checked::Valid(json::accessor::Type::Vec3) => Kind::Vec3,
            _ => Kind::Vec4,
        };
        let width = if kind == Kind::Vec3 { 3 } else { 4 };
        let values = self.buffer.floats(accessor, kind)?;
        Ok(values.chunks_exact(width).map(|c| srgb([c[0], c[1], c[2], c.get(3).copied().unwrap_or(1.0)])).collect())
    }

    /// Weights that add up to 1; an influence without weight points at joint 0.
    fn skin_weights(&mut self, joints: usize, weights: usize, vertices: usize) -> Result<SkinWeights, SceneError> {
        self.same_length(joints, vertices)?;
        let mut joints: Vec<[u16; 4]> = {
            let values = self.buffer.unsigned(joints, Kind::Vec4)?;
            // A `u32` joint is not in the standard: saturating makes it fail the range check of the skin.
            let narrow = |j: u32| u16::try_from(j).unwrap_or(u16::MAX);
            values.as_chunks::<4>().0.iter().map(|j| j.map(narrow)).collect()
        };
        let mut weights = self.per_vertex::<4>(weights, Kind::Vec4, vertices)?;
        for (joints, weights) in joints.iter_mut().zip(&mut weights) {
            let mut clamped = weights.map(|w| f64::from(w.max(0.0)));
            let mut sum: f64 = clamped.iter().sum();
            if sum <= 0.0 {
                (clamped, sum) = ([1.0, 0.0, 0.0, 0.0], 1.0);
            }
            *weights = clamped.map(|w| (w / sum) as f32);
            for (joint, weight) in joints.iter_mut().zip(weights) {
                if *weight == 0.0 {
                    *joint = 0;
                }
            }
        }
        Ok(SkinWeights { joints, weights })
    }
}

/// The vertices that move in position or in normal: the union of two lists by increasing index.
fn morph(name: String, positions: Option<Moves>, normals: Option<Moves>) -> MorphTarget {
    let mut out = MorphTarget { name, normals: normals.is_some().then(Vec::new), ..MorphTarget::default() };
    let (positions, normals) = (positions.unwrap_or_default(), normals.unwrap_or_default());
    let (mut p, mut n) = (positions.iter().peekable(), normals.iter().peekable());
    while let Some(vertex) = p.peek().into_iter().chain(n.peek()).map(|m| m.0).min() {
        out.vertices.push(vertex);
        out.positions.push(p.next_if(|m| m.0 == vertex).map_or([0.0; 3], |m| m.1));
        if let Some(list) = &mut out.normals {
            list.push(n.next_if(|m| m.0 == vertex).map_or([0.0; 3], |m| m.1));
        }
    }
    out
}

/// `mesh.extras.targetNames`, the common convention for the names of the morph targets.
fn target_names(mesh: &json::Mesh) -> Vec<String> {
    let extras = mesh.extras.as_ref().and_then(|e| json::deserialize::from_str::<json::Value>(e.get()).ok());
    let names = extras.as_ref().and_then(|e| e.get("targetNames")).and_then(json::Value::as_array);
    names.into_iter().flatten().map(|n| n.as_str().unwrap_or_default().to_owned()).collect()
}
