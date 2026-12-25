use glam::{DMat4, DQuat, DVec3};

use crate::SceneError;

/// Which axis points up. It decides the orbit, the standard views and the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UpAxis {
    /// glTF: +Y up, models face +Z.
    #[default]
    Y,
    /// Robotics, CAD and plots: +Z up, the front view looks along +Y.
    Z,
}

impl UpAxis {
    pub fn vector(self) -> DVec3 {
        match self {
            Self::Y => DVec3::Y,
            Self::Z => DVec3::Z,
        }
    }

    /// Right-handed ground axes `(a, b)` with `a × b = up`: azimuth 0 is on `a`.
    pub(crate) fn ground(self) -> (DVec3, DVec3) {
        match self {
            Self::Y => (DVec3::Z, DVec3::X),
            Self::Z => (DVec3::X, DVec3::Y),
        }
    }
}

/// Position, rotation (quaternion `x y z w`, normalized when used) and scale with respect to the parent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub position: [f64; 3],
    pub rotation: [f64; 4],
    pub scale: [f64; 3],
}

impl Pose {
    pub const IDENTITY: Self = Self { position: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] };

    pub fn at(position: [f64; 3]) -> Self {
        Self { position, ..Self::IDENTITY }
    }

    pub fn matrix(&self) -> DMat4 {
        DMat4::from_scale_rotation_translation(
            self.scale.into(),
            DQuat::from_array(self.rotation).normalize(),
            self.position.into(),
        )
    }

    pub(crate) fn check(&self) -> Result<(), SceneError> {
        let finite = |v: &[f64]| v.iter().all(|x| x.is_finite());
        if !(finite(&self.position) && finite(&self.rotation) && finite(&self.scale)) {
            return Err(SceneError::NotFinite("pose"));
        }
        // Below this the normalization overflows.
        if DQuat::from_array(self.rotation).length_squared() < 1e-24 {
            return Err(SceneError::NotPositive("rotation length"));
        }
        Ok(())
    }
}

impl Default for Pose {
    fn default() -> Self {
        Self::IDENTITY
    }
}
