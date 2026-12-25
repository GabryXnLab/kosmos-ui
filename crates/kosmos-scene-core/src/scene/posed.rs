//! A scene in the pose of one instant: applying a frame, the matrices of a skin, the box of a deformed mesh.

use glam::{DMat4, DVec3, Mat4};

use super::{NodeId, Scene, SkinId};
use crate::{Aabb, Mesh, PoseFrame, SceneError};

/// What the box of a deformed mesh is made of, computed at the first request.
#[derive(Debug)]
pub(super) struct Deformed {
    /// All the vertices: for a node without a skin.
    whole: Option<Extent>,
    /// For each joint that moves some vertex, those vertices. `None`: the mesh has no weights.
    joints: Option<Vec<(usize, Extent)>>,
    /// Smallest and largest sum of the weights of a vertex: 1 and 1 when they are normalized.
    sums: (f64, f64),
}

/// The box of some vertices and, for each morph target, the box of their displacements (zero included).
#[derive(Debug, Clone)]
struct Extent {
    rest: Aabb,
    morphs: Vec<(DVec3, DVec3)>,
}

impl Extent {
    fn add(extent: &mut Option<Self>, point: DVec3, morphs: usize) {
        let point = Aabb { min: point.to_array(), max: point.to_array() };
        match extent {
            Some(extent) => extent.rest = extent.rest.union(point),
            None => *extent = Some(Self { rest: point, morphs: vec![(DVec3::ZERO, DVec3::ZERO); morphs] }),
        }
    }

    fn displace(&mut self, morph: usize, delta: DVec3) {
        let (lo, hi) = &mut self.morphs[morph];
        (*lo, *hi) = (lo.min(delta), hi.max(delta));
    }

    fn weighted(&self, weights: &[f32]) -> Aabb {
        let (mut min, mut max) = (DVec3::from(self.rest.min), DVec3::from(self.rest.max));
        for (&(lo, hi), &weight) in self.morphs.iter().zip(weights) {
            let (a, b) = (lo * f64::from(weight), hi * f64::from(weight));
            min += a.min(b);
            max += a.max(b);
        }
        Aabb { min: min.to_array(), max: max.to_array() }
    }
}

impl Deformed {
    fn new(mesh: &Mesh) -> Self {
        let morphs = mesh.morphs.len();
        let at = |vertex: usize| DVec3::from_array(mesh.positions[vertex].map(f64::from));
        let delta = |d: [f32; 3]| DVec3::from_array(d.map(f64::from));
        let mut whole = None;
        for vertex in 0..mesh.positions.len() {
            Extent::add(&mut whole, at(vertex), morphs);
        }
        for (number, morph) in mesh.morphs.iter().enumerate() {
            for &d in &morph.positions {
                if let Some(whole) = &mut whole {
                    whole.displace(number, delta(d));
                }
            }
        }
        let mut sums = (1.0_f64, 1.0_f64);
        let joints = mesh.skin.as_ref().map(|skin| {
            let mut joints: Vec<Option<Extent>> = Vec::new();
            let influences = |vertex: usize| {
                skin.joints[vertex].into_iter().zip(skin.weights[vertex]).filter(|&(_, w)| w != 0.0)
            };
            for vertex in 0..mesh.positions.len() {
                let sum: f64 = influences(vertex).map(|(_, w)| f64::from(w)).sum();
                sums = (sums.0.min(sum), sums.1.max(sum));
                for (joint, _) in influences(vertex) {
                    let joint = usize::from(joint);
                    if joint >= joints.len() {
                        joints.resize(joint + 1, None);
                    }
                    Extent::add(&mut joints[joint], at(vertex), morphs);
                }
            }
            for (number, morph) in mesh.morphs.iter().enumerate() {
                for (&vertex, &d) in morph.vertices.iter().zip(&morph.positions) {
                    for (joint, _) in influences(vertex as usize) {
                        if let Some(extent) = &mut joints[usize::from(joint)] {
                            extent.displace(number, delta(d));
                        }
                    }
                }
            }
            joints.into_iter().enumerate().filter_map(|(joint, extent)| Some((joint, extent?))).collect()
        });
        Self { whole, joints, sums }
    }
}

impl Scene {
    /// Sets the poses and the morph weights of a frame, all or nothing. The revision grows once, and only if something
    /// changes.
    pub fn apply(&mut self, frame: &PoseFrame) -> Result<(), SceneError> {
        for (id, pose) in &frame.poses {
            self.known_node(*id)?;
            pose.check()?;
        }
        for (id, weights) in &frame.morphs {
            self.known_node(*id)?;
            if !weights.iter().all(|w| w.is_finite()) {
                return Err(SceneError::NotFinite("morph weights"));
            }
        }
        let mut changed = false;
        for &(id, pose) in &frame.poses {
            if let Some(node) = &mut self.nodes[id.index()]
                && node.pose != pose
            {
                node.pose = pose;
                changed = true;
            }
        }
        for (id, weights) in &frame.morphs {
            if let Some(node) = &mut self.nodes[id.index()]
                && node.morph_weights != *weights
            {
                node.morph_weights.clone_from(weights);
                changed = true;
            }
        }
        self.revision += u64::from(changed);
        Ok(())
    }

    /// One matrix per joint of the skin, `world(joint) · inverse_bind`, in the order of [`Skin::joints`](crate::Skin):
    /// from the space of the mesh to display space. `world` comes from [`Scene::world_matrices`]. A joint without a
    /// matrix there (removed or hidden) counts as still in its bind pose: it leaves its vertices where the mesh has
    /// them. Fills `out` so that a frame allocates nothing.
    pub fn joint_matrices(&self, skin: SkinId, world: &[Option<DMat4>], out: &mut Vec<Mat4>) -> Result<(), SceneError> {
        let joints = self.skin(skin).ok_or(SceneError::UnknownSkin(skin))?.joints.len();
        out.clear();
        out.extend((0..joints).map(|joint| self.joint_matrix(skin, joint, world).as_mat4()));
        Ok(())
    }

    /// A box, in display space, that holds the mesh of the node as skin and morph weights deform it now. It is the
    /// union of one box per joint, cheap but not tight: the more joints pull the same vertex, the wider it gets (up to
    /// 2.7 times the true diagonal on a test model where four joints of five pull each vertex). `None` if the node is hidden, gone or without vertices. An influence on a joint the skin does not
    /// have counts as one in its bind pose; negative skin weights (not allowed by glTF) are not accounted for.
    pub fn posed_bounds(&self, node: NodeId, world: &[Option<DMat4>]) -> Option<Aabb> {
        let at = world.get(node.index()).copied().flatten()?;
        let node = self.node(node)?;
        let entry = self.mesh_entry(node.mesh?)?;
        let deformed = entry.deformed.get_or_init(|| Deformed::new(&entry.mesh));
        let whole = deformed.whole.as_ref()?;
        let weights = &node.morph_weights;
        let (Some(skin), Some(joints)) = (node.skin, &deformed.joints) else {
            return Some(whole.weighted(weights).transformed(&at));
        };
        let posed = joints
            .iter()
            .map(|(joint, extent)| extent.weighted(weights).transformed(&self.joint_matrix(skin, *joint, world)))
            .reduce(Aabb::union);
        // A vertex without weights goes to the origin.
        let Some(posed) = posed else { return Aabb::from_points([[0.0; 3]]) };
        let (low, high) = deformed.sums;
        if (low, high) == (1.0, 1.0) {
            return Some(posed);
        }
        Aabb::from_points(posed.corners().into_iter().flat_map(|c| [low, high].map(|s| c.map(|v| v * s))))
    }

    fn joint_matrix(&self, skin: SkinId, joint: usize, world: &[Option<DMat4>]) -> DMat4 {
        let bound = self.skin(skin).and_then(|skin| {
            let world = world.get(skin.joints.get(joint)?.index()).copied().flatten()?;
            Some(world * Mat4::from_cols_array_2d(skin.inverse_bind.get(joint)?).as_dmat4())
        });
        bound.unwrap_or_else(|| DMat4::from_scale(self.axis_scale))
    }
}
