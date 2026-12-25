use glam::{DMat4, DVec3, DVec4};

/// Where a frame is seen from: the immutable result of a [`crate::CameraRig`], sent to the renderer with the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    eye: DVec3,
    right: DVec3,
    up: DVec3,
    forward: DVec3,
    projection: Projection,
    /// Length used to place the clip planes: about the distance of what is being looked at.
    reach: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    /// Vertical field of view, radians.
    Perspective { fov_y: f64 },
    /// Height of the visible volume, in units of the scene.
    Orthographic { height: f64 },
}

impl Default for Projection {
    fn default() -> Self {
        Self::Perspective { fov_y: 40_f64.to_radians() }
    }
}

/// Half line in display space; `direction` has length 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub origin: [f64; 3],
    pub direction: [f64; 3],
}

impl Ray {
    pub fn at(&self, distance: f64) -> [f64; 3] {
        (DVec3::from(self.origin) + DVec3::from(self.direction) * distance).to_array()
    }
}

/// A point on the viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Projected {
    /// From the top left corner, in the unit of the viewport passed in. May lie outside of it.
    pub position: [f64; 2],
    /// Distance along the view direction.
    pub depth: f64,
}

/// Near plane of the perspective, as a fraction of `reach`.
const NEAR: f64 = 1e-3;
/// Half depth of the orthographic volume, in multiples of `reach`.
const ORTHO_DEPTH: f64 = 100.0;

impl Camera {
    /// Looks from `eye` to `target`. `None` if they coincide or `up` is parallel to the view.
    pub fn look_at(eye: [f64; 3], target: [f64; 3], up: [f64; 3], projection: Projection) -> Option<Self> {
        let (eye, view) = (DVec3::from(eye), DVec3::from(target) - DVec3::from(eye));
        let forward = view.try_normalize()?;
        let right = forward.cross(DVec3::from(up).try_normalize()?);
        if right.length_squared() < 1e-18 {
            return None;
        }
        Some(Self::from_axes(eye, forward, right.normalize().cross(forward), projection, view.length()))
    }

    /// `forward` and `up` of length 1 and perpendicular.
    pub(crate) fn from_axes(eye: DVec3, forward: DVec3, up: DVec3, projection: Projection, reach: f64) -> Self {
        Self { eye, right: forward.cross(up), up, forward, projection, reach }
    }

    pub fn eye(&self) -> [f64; 3] {
        self.eye.to_array()
    }

    pub fn right(&self) -> [f64; 3] {
        self.right.to_array()
    }

    pub fn up(&self) -> [f64; 3] {
        self.up.to_array()
    }

    pub fn forward(&self) -> [f64; 3] {
        self.forward.to_array()
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    /// Display space to view space: x right, y up, looking along −z. Multiply by the node matrix **before** going to
    /// `f32`, so an object far from the origin does not tremble.
    pub fn view_matrix(&self) -> DMat4 {
        DMat4::from_cols(
            DVec4::new(self.right.x, self.up.x, -self.forward.x, 0.0),
            DVec4::new(self.right.y, self.up.y, -self.forward.y, 0.0),
            DVec4::new(self.right.z, self.up.z, -self.forward.z, 0.0),
            DVec4::new(-self.right.dot(self.eye), -self.up.dot(self.eye), self.forward.dot(self.eye), 1.0),
        )
    }

    /// View space to clip space, depth 0..1 **reversed** (near = 1, clear to 0, compare `Greater`) and without a far
    /// plane in perspective: the precision of `f32` stays even at every distance, so no clip distance needs tuning.
    pub fn projection_matrix(&self, aspect: f64) -> DMat4 {
        match self.projection {
            Projection::Perspective { fov_y } => {
                let f = 1.0 / (fov_y / 2.0).tan();
                DMat4::from_cols(
                    DVec4::new(f / aspect, 0.0, 0.0, 0.0),
                    DVec4::new(0.0, f, 0.0, 0.0),
                    DVec4::new(0.0, 0.0, 0.0, -1.0),
                    DVec4::new(0.0, 0.0, self.near(), 0.0),
                )
            }
            Projection::Orthographic { height } => {
                let far = self.reach * ORTHO_DEPTH;
                DMat4::from_cols(
                    DVec4::new(2.0 / (height * aspect), 0.0, 0.0, 0.0),
                    DVec4::new(0.0, 2.0 / height, 0.0, 0.0),
                    DVec4::new(0.0, 0.0, 0.5 / far, 0.0),
                    DVec4::new(0.0, 0.0, 0.5, 1.0),
                )
            }
        }
    }

    /// `None` when the point is not in front of the near plane.
    pub fn project(&self, point: [f64; 3], viewport: [f64; 2]) -> Option<Projected> {
        let local = DVec3::from(point) - self.eye;
        let depth = local.dot(self.forward);
        if depth < self.near() {
            return None;
        }
        let half = self.half_height(depth);
        let scale = viewport[1] / (2.0 * half);
        Some(Projected {
            position: [viewport[0] / 2.0 + local.dot(self.right) * scale, viewport[1] / 2.0 - local.dot(self.up) * scale],
            depth,
        })
    }

    /// The half line under a viewport position, inverse of [`Camera::project`].
    pub fn ray(&self, position: [f64; 2], viewport: [f64; 2]) -> Ray {
        let x = (2.0 * position[0] - viewport[0]) / viewport[1];
        let y = 1.0 - 2.0 * position[1] / viewport[1];
        let (origin, direction) = match self.projection {
            Projection::Perspective { .. } => {
                let half = self.half_height(1.0);
                (self.eye, (self.forward + (self.right * x + self.up * y) * half).normalize())
            }
            Projection::Orthographic { height } => {
                let start = self.eye + self.forward * self.near();
                (start + (self.right * x + self.up * y) * (height / 2.0), self.forward)
            }
        };
        Ray { origin: origin.to_array(), direction: direction.to_array() }
    }

    /// Length in the scene of one viewport unit at that depth: keeps strokes and handles at a constant size.
    pub fn units_per_pixel(&self, depth: f64, viewport_height: f64) -> f64 {
        2.0 * self.half_height(depth) / viewport_height
    }

    fn half_height(&self, depth: f64) -> f64 {
        match self.projection {
            Projection::Perspective { fov_y } => depth * (fov_y / 2.0).tan(),
            Projection::Orthographic { height } => height / 2.0,
        }
    }

    fn near(&self) -> f64 {
        match self.projection {
            Projection::Perspective { .. } => self.reach * NEAR,
            Projection::Orthographic { .. } => -self.reach * ORTHO_DEPTH,
        }
    }
}
