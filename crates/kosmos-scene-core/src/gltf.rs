//! Binary glTF (`.glb`) into a [`Scene`] and its [`Clip`]s.
//!
//! Only the JSON of the `gltf` crate is used: its readers panic on an accessor that leaves the buffer, so the bytes
//! are read here, with every index and length checked.

mod accessor;
mod budget;
mod clips;
mod material;
mod primitive;

use std::{collections::BTreeMap, collections::HashMap, sync::Arc};

use ::gltf::json;
use glam::{DMat4, DVec3};

use crate::{Clip, ImageId, MaterialId, MeshId, Node, NodeId, Pose, Scene, SceneError, Skin, UpAxis};

use self::accessor::{Buffer, Kind};

/// What a glTF file holds.
#[derive(Debug, Clone)]
pub struct Model {
    /// Y up. One node per glTF node of the default scene; a mesh with more than one primitive gets one child per
    /// primitive, the others sit on the node itself.
    pub scene: Scene,
    pub clips: Vec<Clip>,
    /// Raw JSON of the `extras` of the glTF scene.
    pub extras: Option<String>,
    /// Raw JSON of the `extras` of the nodes that have one.
    pub node_extras: BTreeMap<NodeId, String>,
}

/// Reads a self-contained `.glb`: buffers and images inside the file.
///
/// Supported: triangle primitives, skins (four influences), morph targets (dense or sparse), `LINEAR`, `STEP` and
/// `CUBICSPLINE` clips, PNG and JPEG textures of the base color, `KHR_materials_specular` and `KHR_materials_ior`.
/// Ignored: cameras, tangents, the other texture maps, samplers, alpha modes, a second set of joints.
/// A primitive without a material keeps the default [`Material`](crate::Material) of the scene, not the glTF one.
///
/// A file that asks for much more memory than its size, or whose images exceed 2^27 pixels in all, is refused.
pub fn load_glb(bytes: &[u8]) -> Result<Model, SceneError> {
    let (text, bin) = chunks(bytes)?;
    let root: json::Root = json::deserialize::from_slice(text).map_err(|e| invalid(format!("JSON: {e}")))?;
    let known = ["KHR_materials_specular", "KHR_materials_ior"];
    if let Some(name) = root.extensions_required.iter().find(|e| !known.contains(&e.as_str())) {
        return Err(invalid(format!("required extension {name} is not supported")));
    }
    Loader::new(&root, Buffer::new(&root, bin, bytes.len())?).load()
}

fn invalid(reason: impl Into<String>) -> SceneError {
    SceneError::Gltf(reason.into())
}

fn item<'a, T>(items: &'a [T], index: usize, what: &str) -> Result<&'a T, SceneError> {
    items.get(index).ok_or_else(|| invalid(format!("{what} {index} does not exist")))
}

/// The JSON and BIN chunks.
fn chunks(bytes: &[u8]) -> Result<(&[u8], &[u8]), SceneError> {
    let word = |at: usize| bytes.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if bytes.get(..4) != Some(b"glTF") || word(4) != Some(2) {
        return Err(invalid("not a binary glTF 2 file"));
    }
    let length = word(8).filter(|l| (12..=bytes.len()).contains(l)).ok_or_else(|| invalid("truncated file"))?;
    let (mut at, mut text, mut bin) = (12, None, None);
    while at < length {
        let size = word(at).filter(|s| length.checked_sub(at + 8).is_some_and(|left| *s <= left));
        let size = size.ok_or_else(|| invalid("truncated chunk"))?;
        let data = &bytes[at + 8..at + 8 + size];
        match &bytes[at + 4..at + 8] {
            b"JSON" if at == 12 => text = Some(data),
            b"BIN\0" => bin = bin.or(Some(data)),
            _ => {}
        }
        at += 8 + size;
    }
    Ok((text.ok_or_else(|| invalid("no JSON chunk"))?, bin.unwrap_or_default()))
}

struct Loader<'a> {
    root: &'a json::Root,
    buffer: Buffer<'a>,
    scene: Scene,
    /// glTF node index to scene node; `None` outside the loaded scene.
    nodes: Vec<Option<NodeId>>,
    /// glTF node index to the nodes that carry its primitives.
    carriers: Vec<Vec<NodeId>>,
    meshes: HashMap<(usize, usize), MeshId>,
    materials: HashMap<usize, MaterialId>,
    images: HashMap<usize, ImageId>,
    node_extras: BTreeMap<NodeId, String>,
}

impl<'a> Loader<'a> {
    fn new(root: &'a json::Root, buffer: Buffer<'a>) -> Self {
        Self {
            root,
            buffer,
            scene: Scene::new(UpAxis::Y),
            nodes: vec![None; root.nodes.len()],
            carriers: vec![Vec::new(); root.nodes.len()],
            meshes: HashMap::new(),
            materials: HashMap::new(),
            images: HashMap::new(),
            node_extras: BTreeMap::new(),
        }
    }

    fn load(mut self) -> Result<Model, SceneError> {
        self.pay_images()?;
        let roots = self.roots()?;
        self.add_nodes(&roots)?;
        self.add_skins()?;
        let clips = self.clips()?;
        let extras = self.default_scene()?.and_then(|s| s.extras.as_ref()).map(|e| e.get().to_owned());
        Ok(Model { scene: self.scene, clips, extras, node_extras: self.node_extras })
    }

    fn default_scene(&self) -> Result<Option<&'a json::Scene>, SceneError> {
        match &self.root.scene {
            Some(index) => item(&self.root.scenes, index.value(), "scene").map(Some),
            None => Ok(self.root.scenes.first()),
        }
    }

    /// The nodes to start from, after checking that the whole hierarchy is a forest.
    fn roots(&self) -> Result<Vec<usize>, SceneError> {
        let mut child = vec![false; self.root.nodes.len()];
        for node in &self.root.nodes {
            for index in node.children.iter().flatten() {
                let seen = child.get_mut(index.value()).ok_or_else(|| invalid("child node does not exist"))?;
                if std::mem::replace(seen, true) {
                    return Err(invalid("a node has two parents"));
                }
            }
        }
        let orphans: Vec<usize> = (0..child.len()).filter(|i| !child[*i]).collect();
        // With one parent each, a node that no parentless node reaches is on a cycle.
        let (mut stack, mut reached) = (orphans.clone(), 0);
        while let Some(index) = stack.pop() {
            reached += 1;
            stack.extend(self.root.nodes[index].children.iter().flatten().map(|c| c.value()));
        }
        if reached != child.len() {
            return Err(invalid("the node hierarchy has a cycle"));
        }
        let Some(scene) = self.default_scene()? else { return Ok(orphans) };
        let mut listed = vec![false; child.len()];
        for index in &scene.nodes {
            let index = index.value();
            if child.get(index) != Some(&false) || std::mem::replace(&mut listed[index], true) {
                return Err(invalid("a scene root is missing, repeated or has a parent"));
            }
        }
        Ok(scene.nodes.iter().map(|i| i.value()).collect())
    }

    /// Depth first, so that a parent is added before its children.
    fn add_nodes(&mut self, roots: &[usize]) -> Result<(), SceneError> {
        let mut stack: Vec<(usize, Option<NodeId>)> = roots.iter().rev().map(|&i| (i, None)).collect();
        while let Some((index, parent)) = stack.pop() {
            let source = &self.root.nodes[index];
            let name: Arc<str> = source.name.as_deref().unwrap_or_default().into();
            let primitives = match source.mesh {
                Some(mesh) => self.primitives(mesh.value(), source)?,
                None => Vec::new(),
            };
            let mut node = Node { name: name.clone(), parent, pose: pose(source), ..Node::default() };
            if let [only] = primitives.as_slice() {
                node = Node { mesh: Some(only.mesh), material: only.material, ..node };
                node.morph_weights.clone_from(&only.morph_weights);
            }
            let id = self.scene.add_node(node)?;
            self.nodes[index] = Some(id);
            if let Some(extras) = &source.extras {
                self.node_extras.insert(id, extras.get().to_owned());
            }
            if primitives.len() == 1 {
                self.carriers[index].push(id);
            } else {
                for (i, primitive) in primitives.into_iter().enumerate() {
                    // Many nodes showing a mesh of many primitives grow with the product of the two.
                    self.buffer.budget.spend(size_of::<Node>() + name.len())?;
                    let child = self.scene.add_node(Node {
                        name: format!("{name}_{i}").into(),
                        parent: Some(id),
                        mesh: Some(primitive.mesh),
                        material: primitive.material,
                        morph_weights: primitive.morph_weights,
                        ..Node::default()
                    })?;
                    self.carriers[index].push(child);
                }
            }
            stack.extend(source.children.iter().flatten().rev().map(|c| (c.value(), Some(id))));
        }
        Ok(())
    }

    fn add_skins(&mut self) -> Result<(), SceneError> {
        let mut added = HashMap::new();
        // By mesh: many nodes may show the same one.
        let mut largest = HashMap::new();
        for index in 0..self.root.nodes.len() {
            let Some(skin) = self.root.nodes[index].skin else { continue };
            for carrier in self.carriers[index].clone() {
                let Some(mesh) = self.scene.node(carrier).and_then(|n| n.mesh) else { continue };
                let Some(weights) = self.scene.mesh(mesh).and_then(|m| m.skin.as_ref()) else { continue };
                let max = *largest.entry(mesh).or_insert_with(|| weights.joints.iter().flatten().copied().max());
                let joints = item(&self.root.skins, skin.value(), "skin")?.joints.len();
                if max.is_some_and(|j| usize::from(j) >= joints) {
                    return Err(invalid("a vertex uses a joint that the skin does not have"));
                }
                let id = match added.get(&skin.value()) {
                    Some(&id) => id,
                    None => {
                        let id = self.skin(skin.value())?;
                        added.insert(skin.value(), id);
                        id
                    }
                };
                self.scene.set_node_skin(carrier, Some(id))?;
            }
        }
        Ok(())
    }

    fn skin(&mut self, index: usize) -> Result<crate::SkinId, SceneError> {
        let source = item(&self.root.skins, index, "skin")?;
        let joints: Vec<NodeId> = source
            .joints
            .iter()
            .map(|j| self.nodes.get(j.value()).copied().flatten().ok_or_else(|| invalid("a joint is not a node")))
            .collect::<Result<_, _>>()?;
        let inverse_bind = match source.inverse_bind_matrices {
            None => {
                self.buffer.budget.spend(joints.len().saturating_mul(size_of::<[[f32; 4]; 4]>()))?;
                vec![DMat4::IDENTITY.as_mat4().to_cols_array_2d(); joints.len()]
            }
            Some(accessor) => {
                let values = self.buffer.floats(accessor.value(), Kind::Mat4)?;
                let (matrices, _) = values.as_chunks::<16>();
                let used = matrices.get(..joints.len()).ok_or_else(|| invalid("too few inverse bind matrices"))?;
                used.iter().map(|m| glam::Mat4::from_cols_array(m).to_cols_array_2d()).collect()
            }
        };
        self.scene.add_skin(Skin { joints, inverse_bind })
    }
}

fn pose(node: &json::Node) -> Pose {
    if let Some(matrix) = node.matrix {
        return decompose(DMat4::from_cols_array(&matrix.map(f64::from)));
    }
    Pose {
        position: node.translation.unwrap_or_default().map(f64::from),
        rotation: node.rotation.map_or(Pose::IDENTITY.rotation, |r| r.0.map(f64::from)),
        scale: node.scale.map_or(Pose::IDENTITY.scale, |s| s.map(f64::from)),
    }
}

/// A column of zeros is a scale of zero, a hidden object: it has no direction, so one that completes the rotation
/// stands in for it while the others are read.
fn decompose(mut matrix: DMat4) -> Pose {
    let mut axes = [matrix.x_axis, matrix.y_axis, matrix.z_axis].map(|c| c.truncate());
    let zero = axes.map(|a| a == DVec3::ZERO);
    let kept = (0..3).find(|&i| !zero[i]);
    for i in 0..3 {
        if axes[i] != DVec3::ZERO {
            continue;
        }
        let (next, last) = (axes[(i + 1) % 3], axes[(i + 2) % 3]);
        axes[i] = match kept {
            None => DVec3::AXES[i],
            Some(k) if next == DVec3::ZERO && last == DVec3::ZERO => axes[k].normalize().any_orthonormal_vector(),
            // The other zero column comes later: any direction across the one that is there.
            Some(_) if next == DVec3::ZERO => last.normalize().any_orthonormal_vector(),
            Some(_) if last == DVec3::ZERO => next.normalize().any_orthonormal_vector(),
            Some(_) => next.cross(last).normalize(),
        };
    }
    [matrix.x_axis, matrix.y_axis, matrix.z_axis] =
        [(axes[0], matrix.x_axis.w), (axes[1], matrix.y_axis.w), (axes[2], matrix.z_axis.w)].map(|(a, w)| a.extend(w));
    let (mut scale, rotation, position) = matrix.to_scale_rotation_translation();
    for i in 0..3 {
        if zero[i] {
            scale[i] = 0.0;
        }
    }
    Pose { position: position.to_array(), rotation: rotation.to_array(), scale: scale.to_array() }
}
