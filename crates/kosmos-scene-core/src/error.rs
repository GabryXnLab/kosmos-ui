use crate::{ImageId, LabelId, MaterialId, MeshId, NodeId, SkinId};

/// Why the scene refused a value. The scene is unchanged when one is returned.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SceneError {
    #[error("node {0:?} is not in this scene")]
    UnknownNode(NodeId),
    #[error("mesh {0:?} is not in this scene")]
    UnknownMesh(MeshId),
    #[error("material {0:?} is not in this scene")]
    UnknownMaterial(MaterialId),
    #[error("image {0:?} is not in this scene")]
    UnknownImage(ImageId),
    #[error("label {0:?} is not in this scene")]
    UnknownLabel(LabelId),
    #[error("skin {0:?} is not in this scene")]
    UnknownSkin(SkinId),
    #[error("there is no clip named {0:?}")]
    UnknownClip(String),
    /// A glTF file that is broken or asks for something not supported; the text says which.
    #[error("glTF: {0}")]
    Gltf(String),
    #[error("mesh {0:?} is still used by node {1:?}")]
    MeshInUse(MeshId, NodeId),
    #[error("mesh index count {0} is not a multiple of 3")]
    PartialTriangle(usize),
    #[error("mesh index {index} is out of range: {vertices} vertices")]
    IndexOutOfRange { index: u32, vertices: usize },
    #[error("{attribute}: {found} values, {expected} expected")]
    LengthMismatch { attribute: &'static str, found: usize, expected: usize },
    #[error("{0} is not finite")]
    NotFinite(&'static str),
    #[error("{0} must be greater than zero")]
    NotPositive(&'static str),
}
