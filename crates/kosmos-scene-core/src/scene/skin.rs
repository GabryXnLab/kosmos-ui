use super::{NodeId, Scene, SkinId, last_index};
use crate::SceneError;

/// The joints that deform the meshes of the nodes using it. A skinned vertex goes where
/// `Σ weight · world(joint) · inverse_bind` puts it: the pose of the node carrying the mesh plays no part (glTF rule).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skin {
    pub joints: Vec<NodeId>,
    /// One per joint, as columns: from the space of the mesh to the one of the joint.
    pub inverse_bind: Vec<[[f32; 4]; 4]>,
}

impl Scene {
    /// The joints must already be there. A joint removed later keeps its id in the skin, and [`Scene::node`] gives
    /// `None` for it.
    pub fn add_skin(&mut self, skin: Skin) -> Result<SkinId, SceneError> {
        if skin.inverse_bind.len() != skin.joints.len() {
            return Err(SceneError::LengthMismatch {
                attribute: "inverse bind matrices",
                found: skin.inverse_bind.len(),
                expected: skin.joints.len(),
            });
        }
        for joint in &skin.joints {
            self.known_node(*joint)?;
        }
        if !skin.inverse_bind.iter().flatten().flatten().all(|v| v.is_finite()) {
            return Err(SceneError::NotFinite("inverse bind matrices"));
        }
        self.skins.push(skin);
        self.revision += 1;
        Ok(SkinId(last_index(self.skins.len())))
    }

    pub fn skin(&self, id: SkinId) -> Option<&Skin> {
        self.skins.get(id.index())
    }

    /// For nodes that must be there before their skin: the joints come first.
    pub fn set_node_skin(&mut self, id: NodeId, skin: Option<SkinId>) -> Result<(), SceneError> {
        if let Some(skin) = skin {
            self.skin(skin).ok_or(SceneError::UnknownSkin(skin))?;
        }
        self.change_node(id, |n| &mut n.skin, skin)
    }
}
