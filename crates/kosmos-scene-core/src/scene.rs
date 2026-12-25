use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock},
};

use glam::{DMat4, DVec3};

mod posed;
mod skin;

pub use skin::Skin;

use crate::{Aabb, Image, Material, Mesh, Pose, SceneError, Tint, UpAxis, pick::Bvh};

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),*) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub(crate) u32);

        impl $name {
            /// Position in the order of creation, never reused by the same scene.
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
    )*};
}

ids!(
    /// A node of one scene. Its index is also the one in [`Scene::world_matrices`].
    NodeId,
    MeshId,
    MaterialId,
    ImageId,
    LabelId,
    SkinId
);

/// Something placed in the scene: a mesh, or only a frame its children refer to.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: Arc<str>,
    pub parent: Option<NodeId>,
    pub pose: Pose,
    pub mesh: Option<MeshId>,
    /// `None`: the default [`Material`].
    pub material: Option<MaterialId>,
    /// Hides the children too.
    pub visible: bool,
    /// Answers to the pointer.
    pub pickable: bool,
    /// Moves the vertices of the mesh that have [`Mesh::skin`] weights.
    pub skin: Option<SkinId>,
    /// One per [`Mesh::morphs`], in order; empty: all zero.
    pub morph_weights: Vec<f32>,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            name: "".into(),
            parent: None,
            pose: Pose::IDENTITY,
            mesh: None,
            material: None,
            visible: true,
            pickable: true,
            skin: None,
            morph_weights: Vec::new(),
        }
    }
}

/// Polyline of constant width on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub points: Vec<[f64; 3]>,
    pub width_px: f32,
    pub tint: Tint,
}

/// `vector` is already a length in the scene: the app decides how many units a newton is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arrow {
    pub origin: [f64; 3],
    pub vector: [f64; 3],
    pub width_px: f32,
    pub tint: Tint,
}

/// Dots of constant size on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Points {
    pub positions: Vec<[f64; 3]>,
    pub size_px: f32,
    pub tint: Tint,
}

/// Annotations replaced as a whole ([`Scene::set_layer`]), in data space.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layer {
    pub lines: Vec<Line>,
    pub arrows: Vec<Arrow>,
    pub points: Vec<Points>,
}

impl Layer {
    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.arrows.is_empty() && self.points.is_empty()
    }

    fn positions(&self) -> impl Iterator<Item = [f64; 3]> + '_ {
        let tip = |a: &Arrow| (DVec3::from(a.origin) + DVec3::from(a.vector)).to_array();
        self.lines
            .iter()
            .flat_map(|l| l.points.iter().copied())
            .chain(self.arrows.iter().flat_map(move |a| [a.origin, tip(a)]))
            .chain(self.points.iter().flat_map(|p| p.positions.iter().copied()))
    }
}

/// Where a label is attached.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Anchor {
    /// A point in data space.
    Point([f64; 3]),
    /// A point in the space of a node: follows it.
    Node(NodeId, [f64; 3]),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub anchor: Anchor,
    pub text: Arc<str>,
}

#[derive(Debug, Clone)]
struct MeshEntry {
    mesh: Arc<Mesh>,
    bounds: Option<Aabb>,
    /// Built at the first pick.
    bvh: Arc<OnceLock<Bvh>>,
    /// Built at the first [`Scene::posed_bounds`].
    deformed: Arc<OnceLock<posed::Deformed>>,
}

/// What there is to draw. Cloning it is cheap: meshes and images are shared, so a clone can go to another thread.
#[derive(Debug, Clone)]
pub struct Scene {
    up: UpAxis,
    axis_scale: DVec3,
    // Slots are never reused: an id kept by the app after a removal gives an error, not another object.
    nodes: Vec<Option<Node>>,
    meshes: Vec<Option<MeshEntry>>,
    materials: Vec<Material>,
    images: Vec<Image>,
    skins: Vec<Skin>,
    labels: Vec<Option<Label>>,
    layers: BTreeMap<Arc<str>, Layer>,
    revision: u64,
}

impl Scene {
    pub fn new(up: UpAxis) -> Self {
        Self {
            up,
            axis_scale: DVec3::ONE,
            nodes: Vec::new(),
            meshes: Vec::new(),
            materials: Vec::new(),
            images: Vec::new(),
            skins: Vec::new(),
            labels: Vec::new(),
            layers: BTreeMap::new(),
            revision: 0,
        }
    }

    pub fn up(&self) -> UpAxis {
        self.up
    }

    /// Grows at every change: with the same number, the same camera and the same size there is nothing to draw again.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Adds the smooth normals if the mesh has none.
    pub fn add_mesh(&mut self, mesh: Mesh) -> Result<MeshId, SceneError> {
        let entry = MeshEntry::new(mesh)?;
        self.meshes.push(Some(entry));
        self.revision += 1;
        Ok(MeshId(last_index(self.meshes.len())))
    }

    /// Replaces the triangles under the same id: a surface recomputed while a parameter changes.
    pub fn set_mesh(&mut self, id: MeshId, mesh: Mesh) -> Result<(), SceneError> {
        let entry = MeshEntry::new(mesh)?;
        let slot = self.meshes.get_mut(id.index()).and_then(Option::as_mut).ok_or(SceneError::UnknownMesh(id))?;
        *slot = entry;
        self.revision += 1;
        Ok(())
    }

    /// Refused while a node uses it.
    pub fn remove_mesh(&mut self, id: MeshId) -> Result<(), SceneError> {
        if let Some((node, _)) = self.nodes().find(|(_, n)| n.mesh == Some(id)) {
            return Err(SceneError::MeshInUse(id, node));
        }
        self.meshes.get_mut(id.index()).and_then(Option::take).ok_or(SceneError::UnknownMesh(id))?;
        self.revision += 1;
        Ok(())
    }

    /// Shared, with its normals. Two equal pointers are the same data: the renderer uploads it once.
    pub fn mesh(&self, id: MeshId) -> Option<&Arc<Mesh>> {
        self.mesh_entry(id).map(|e| &e.mesh)
    }

    /// Box of the mesh in its own space, computed once.
    pub fn mesh_bounds(&self, id: MeshId) -> Option<Aabb> {
        self.mesh_entry(id)?.bounds
    }

    pub fn add_image(&mut self, image: Image) -> ImageId {
        self.images.push(image);
        self.revision += 1;
        ImageId(last_index(self.images.len()))
    }

    pub fn image(&self, id: ImageId) -> Option<&Image> {
        self.images.get(id.index())
    }

    pub fn add_material(&mut self, material: Material) -> Result<MaterialId, SceneError> {
        self.check_material(&material)?;
        self.materials.push(material);
        self.revision += 1;
        Ok(MaterialId(last_index(self.materials.len())))
    }

    pub fn set_material(&mut self, id: MaterialId, material: Material) -> Result<(), SceneError> {
        self.check_material(&material)?;
        *self.materials.get_mut(id.index()).ok_or(SceneError::UnknownMaterial(id))? = material;
        self.revision += 1;
        Ok(())
    }

    pub fn material(&self, id: MaterialId) -> Option<&Material> {
        self.materials.get(id.index())
    }

    /// The parent must already be there.
    pub fn add_node(&mut self, node: Node) -> Result<NodeId, SceneError> {
        node.pose.check()?;
        if let Some(parent) = node.parent {
            self.known_node(parent)?;
        }
        if let Some(mesh) = node.mesh {
            self.mesh_entry(mesh).ok_or(SceneError::UnknownMesh(mesh))?;
        }
        if let Some(material) = node.material {
            self.material(material).ok_or(SceneError::UnknownMaterial(material))?;
        }
        if let Some(skin) = node.skin {
            self.skin(skin).ok_or(SceneError::UnknownSkin(skin))?;
        }
        if !node.morph_weights.iter().all(|w| w.is_finite()) {
            return Err(SceneError::NotFinite("morph weights"));
        }
        self.nodes.push(Some(node));
        self.revision += 1;
        Ok(NodeId(last_index(self.nodes.len())))
    }

    /// Takes away the children and the labels attached to them.
    pub fn remove_node(&mut self, id: NodeId) -> Result<(), SceneError> {
        self.known_node(id)?;
        self.nodes[id.index()] = None;
        // A child always comes after its parent.
        for i in id.index() + 1..self.nodes.len() {
            let orphan = self.nodes[i].as_ref().and_then(|n| n.parent).is_some_and(|p| self.nodes[p.index()].is_none());
            if orphan {
                self.nodes[i] = None;
            }
        }
        for label in &mut self.labels {
            if matches!(label, Some(Label { anchor: Anchor::Node(n, _), .. }) if self.nodes[n.index()].is_none()) {
                *label = None;
            }
        }
        self.revision += 1;
        Ok(())
    }

    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.index())?.as_ref()
    }

    /// In order of creation, parents first.
    pub fn nodes(&self) -> impl Iterator<Item = (NodeId, &Node)> {
        self.nodes.iter().enumerate().filter_map(|(i, n)| Some((NodeId(i as u32), n.as_ref()?)))
    }

    pub fn set_pose(&mut self, id: NodeId, pose: Pose) -> Result<(), SceneError> {
        pose.check()?;
        self.change_node(id, |n| &mut n.pose, pose)
    }

    pub fn set_visible(&mut self, id: NodeId, visible: bool) -> Result<(), SceneError> {
        self.change_node(id, |n| &mut n.visible, visible)
    }

    pub fn set_node_material(&mut self, id: NodeId, material: Option<MaterialId>) -> Result<(), SceneError> {
        if let Some(material) = material {
            self.material(material).ok_or(SceneError::UnknownMaterial(material))?;
        }
        self.change_node(id, |n| &mut n.material, material)
    }

    /// Replaces a named layer; an empty one removes it.
    pub fn set_layer(&mut self, name: &str, layer: Layer) -> Result<(), SceneError> {
        if !layer.positions().flatten().all(f64::is_finite) {
            return Err(SceneError::NotFinite("layer"));
        }
        if layer.is_empty() {
            if self.layers.remove(name).is_none() {
                return Ok(());
            }
        } else {
            self.layers.insert(name.into(), layer);
        }
        self.revision += 1;
        Ok(())
    }

    /// In order of name.
    pub fn layers(&self) -> impl Iterator<Item = (&str, &Layer)> {
        self.layers.iter().map(|(name, layer)| (&**name, layer))
    }

    pub fn add_label(&mut self, anchor: Anchor, text: impl Into<Arc<str>>) -> Result<LabelId, SceneError> {
        let (Anchor::Point(p) | Anchor::Node(_, p)) = anchor;
        if !p.iter().all(|v| v.is_finite()) {
            return Err(SceneError::NotFinite("label anchor"));
        }
        if let Anchor::Node(node, _) = anchor {
            self.known_node(node)?;
        }
        self.labels.push(Some(Label { anchor, text: text.into() }));
        self.revision += 1;
        Ok(LabelId(last_index(self.labels.len())))
    }

    pub fn set_label_text(&mut self, id: LabelId, text: impl Into<Arc<str>>) -> Result<(), SceneError> {
        self.labels.get_mut(id.index()).and_then(Option::as_mut).ok_or(SceneError::UnknownLabel(id))?.text = text.into();
        self.revision += 1;
        Ok(())
    }

    pub fn remove_label(&mut self, id: LabelId) -> Result<(), SceneError> {
        self.labels.get_mut(id.index()).and_then(Option::take).ok_or(SceneError::UnknownLabel(id))?;
        self.revision += 1;
        Ok(())
    }

    pub fn labels(&self) -> impl Iterator<Item = (LabelId, &Label)> {
        self.labels.iter().enumerate().filter_map(|(i, l)| Some((LabelId(i as u32), l.as_ref()?)))
    }

    /// Stretches each axis of a plot whose quantities have different ranges.
    pub fn set_axis_scale(&mut self, scale: [f64; 3]) -> Result<(), SceneError> {
        if !scale.iter().all(|s| s.is_finite()) {
            return Err(SceneError::NotFinite("axis scale"));
        }
        if !scale.iter().all(|s| *s > 0.0) {
            return Err(SceneError::NotPositive("axis scale"));
        }
        self.axis_scale = scale.into();
        self.revision += 1;
        Ok(())
    }

    pub fn axis_scale(&self) -> [f64; 3] {
        self.axis_scale.to_array()
    }

    pub fn to_display(&self, data: [f64; 3]) -> [f64; 3] {
        (DVec3::from(data) * self.axis_scale).to_array()
    }

    pub fn to_data(&self, display: [f64; 3]) -> [f64; 3] {
        (DVec3::from(display) / self.axis_scale).to_array()
    }

    /// From each node to display space, indexed by [`NodeId::index`]; `None` where the node is hidden or gone.
    /// Fills `out` so that a frame allocates nothing.
    pub fn world_matrices(&self, out: &mut Vec<Option<DMat4>>) {
        out.clear();
        let root = DMat4::from_scale(self.axis_scale);
        for node in &self.nodes {
            let matrix = node.as_ref().filter(|n| n.visible).and_then(|n| {
                let parent = match n.parent {
                    Some(parent) => out[parent.index()]?,
                    None => root,
                };
                Some(parent * n.pose.matrix())
            });
            out.push(matrix);
        }
    }

    /// Where a label is, in display space. `matrices` come from [`Scene::world_matrices`]; `None` if its node is hidden.
    pub fn anchor_position(&self, anchor: Anchor, matrices: &[Option<DMat4>]) -> Option<[f64; 3]> {
        match anchor {
            Anchor::Point(p) => Some(self.to_display(p)),
            Anchor::Node(node, p) => {
                let matrix = matrices.get(node.index()).copied().flatten()?;
                Some(matrix.transform_point3(p.into()).to_array())
            }
        }
    }

    /// Box of everything visible, layers included, in display space. Meshes count in their rest shape.
    pub fn bounds(&self) -> Option<Aabb> {
        let mut matrices = Vec::with_capacity(self.nodes.len());
        self.world_matrices(&mut matrices);
        let meshes = self.nodes().filter_map(|(id, node)| {
            let local = self.mesh_bounds(node.mesh?)?;
            Some(local.transformed(&matrices[id.index()]?))
        });
        let layers = self.layers.values().filter_map(|l| Aabb::from_points(l.positions().map(|p| self.to_display(p))));
        meshes.chain(layers).reduce(Aabb::union)
    }

    pub(crate) fn accelerated(&self, id: MeshId) -> Option<(&Mesh, &Bvh)> {
        let entry = self.mesh_entry(id)?;
        Some((&entry.mesh, entry.bvh.get_or_init(|| Bvh::new(&entry.mesh))))
    }

    fn mesh_entry(&self, id: MeshId) -> Option<&MeshEntry> {
        self.meshes.get(id.index())?.as_ref()
    }

    fn known_node(&self, id: NodeId) -> Result<(), SceneError> {
        self.node(id).map(|_| ()).ok_or(SceneError::UnknownNode(id))
    }

    fn check_material(&self, material: &Material) -> Result<(), SceneError> {
        match material.texture {
            Some(image) if self.image(image).is_none() => Err(SceneError::UnknownImage(image)),
            _ => Ok(()),
        }
    }

    /// The revision grows only if the value changes: a producer that repeats the same pose costs no frame.
    fn change_node<T: PartialEq>(
        &mut self,
        id: NodeId,
        field: impl FnOnce(&mut Node) -> &mut T,
        value: T,
    ) -> Result<(), SceneError> {
        let node = self.nodes.get_mut(id.index()).and_then(Option::as_mut).ok_or(SceneError::UnknownNode(id))?;
        let slot = field(node);
        if *slot != value {
            *slot = value;
            self.revision += 1;
        }
        Ok(())
    }
}

impl MeshEntry {
    fn new(mut mesh: Mesh) -> Result<Self, SceneError> {
        mesh.check()?;
        if mesh.normals.is_none() {
            mesh.normals = Some(mesh.smooth_normals());
        }
        Ok(Self { bounds: mesh.bounds(), mesh: Arc::new(mesh), bvh: Arc::default(), deformed: Arc::default() })
    }
}

fn last_index(len: usize) -> u32 {
    u32::try_from(len - 1).expect("more than u32::MAX items in a scene")
}
