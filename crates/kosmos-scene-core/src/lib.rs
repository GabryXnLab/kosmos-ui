//! The part of a Kosmos 3D scene that needs neither a GPU nor GPUI: data, camera and geometry.
//!
//! Conventions: right-handed space, the up axis is chosen by the scene ([`UpAxis`]), lengths in the unit of the app,
//! angles in radians, quaternions `x y z w`, triangles counter-clockwise seen from outside. Poses are `f64`, vertices
//! `f32`. *Data space* is what the app writes; *display space* is data space times [`Scene::axis_scale`], the one the
//! camera lives in (they coincide until a scale is set).

mod anim;
mod bounds;
mod camera;
mod error;
#[cfg(feature = "gltf")]
mod gltf;
mod mailbox;
mod material;
mod mesh;
mod mixer;
mod pick;
mod pose;
mod rig;
mod scene;

pub use glam;

#[cfg(feature = "gltf")]
pub use self::gltf::{Model, load_glb};
pub use anim::{Clip, Interpolation, Track, TrackValues};
pub use bounds::Aabb;
pub use camera::{Camera, Projected, Projection, Ray};
pub use error::SceneError;
pub use mailbox::{PoseFrame, PoseReceiver, PoseSender, pose_channel};
pub use material::{Image, Material, SceneToken, Tint};
pub use mesh::{Mesh, MorphTarget, SkinWeights};
pub use mixer::{Mixer, Playback};
pub use pick::Hit;
pub use pose::{Pose, UpAxis};
pub use rig::{CameraMode, CameraRig, StandardView};
pub use scene::{Anchor, Arrow, ImageId, Label, LabelId, Layer, Line, MaterialId, MeshId, Node, NodeId, Points, Scene, Skin, SkinId};
