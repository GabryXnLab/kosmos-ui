use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::DVec3;

use crate::{Aabb, Camera, NodeId, Projection, UpAxis};

/// How gestures move the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CameraMode {
    /// Around a point.
    #[default]
    Orbit,
    /// Around a node that moves ([`CameraRig::track`]).
    Follow(NodeId),
    /// The eye stays, the look turns ([`CameraRig::turn`], [`CameraRig::walk`]).
    FirstPerson,
}

/// Named directions. The front view looks at the front of the model: along −Z with Y up, along +Y with Z up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardView {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    Isometric,
}

/// The camera as gestures see it: a target, two angles and a distance. Switching mode never moves the eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraRig {
    pub mode: CameraMode,
    up: UpAxis,
    target: DVec3,
    /// Of the eye around the target, radians.
    azimuth: f64,
    elevation: f64,
    distance: f64,
    projection: Projection,
}

/// Approach speed of [`CameraRig::track`], 1/s: 95% of the gap closes in 0.3 s.
const FOLLOW_RATE: f64 = 10.0;
/// Room left around the content by [`CameraRig::frame`].
const FRAME_MARGIN: f64 = 1.1;

impl CameraRig {
    pub fn new(up: UpAxis) -> Self {
        let mut rig = Self {
            mode: CameraMode::default(),
            up,
            target: DVec3::ZERO,
            azimuth: 0.0,
            elevation: 0.0,
            distance: 5.0,
            projection: Projection::default(),
        };
        rig.set_view(StandardView::Isometric);
        rig
    }

    pub fn camera(&self) -> Camera {
        let (outward, up) = self.directions();
        let eye = self.target + outward * self.distance;
        // The two directions are perpendicular by construction, straight down included.
        Camera::from_axes(eye, -outward, up, self.projection, self.distance)
    }

    pub fn target(&self) -> [f64; 3] {
        self.target.to_array()
    }

    pub fn set_target(&mut self, target: [f64; 3]) {
        self.target = target.into();
    }

    /// Azimuth and elevation of the eye around the target, radians.
    pub fn angles(&self) -> [f64; 2] {
        [self.azimuth, self.elevation]
    }

    /// The elevation stops at the poles.
    pub fn set_angles(&mut self, azimuth: f64, elevation: f64) {
        self.azimuth = azimuth;
        self.elevation = elevation.clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    pub fn distance(&self) -> f64 {
        self.distance
    }

    pub fn set_distance(&mut self, distance: f64) {
        self.distance = distance.max(f64::MIN_POSITIVE);
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    /// Changes the projection keeping the size of what is at the target.
    pub fn set_projection(&mut self, projection: Projection) {
        let height = self.target_height();
        self.projection = projection;
        match &mut self.projection {
            Projection::Perspective { fov_y } => self.distance = height / (2.0 * (*fov_y / 2.0).tan()),
            Projection::Orthographic { height: own } => *own = height,
        }
    }

    pub fn set_view(&mut self, view: StandardView) {
        let front = match self.up {
            UpAxis::Y => 0.0,
            UpAxis::Z => -FRAC_PI_2,
        };
        let (azimuth, elevation) = match view {
            StandardView::Front => (0.0, 0.0),
            StandardView::Right => (FRAC_PI_2, 0.0),
            StandardView::Back => (PI, 0.0),
            StandardView::Left => (-FRAC_PI_2, 0.0),
            StandardView::Top => (0.0, FRAC_PI_2),
            StandardView::Bottom => (0.0, -FRAC_PI_2),
            StandardView::Isometric => (PI / 4.0, (0.5_f64).sqrt().atan()),
        };
        self.set_angles(front + azimuth, elevation);
    }

    /// Turns the eye around the target.
    pub fn orbit(&mut self, azimuth: f64, elevation: f64) {
        self.set_angles(self.azimuth + azimuth, self.elevation + elevation);
    }

    /// Turns the look around the eye: positive `azimuth` to the left, positive `elevation` upwards.
    pub fn turn(&mut self, azimuth: f64, elevation: f64) {
        let eye = self.target + self.directions().0 * self.distance;
        self.set_angles(self.azimuth + azimuth, self.elevation - elevation);
        self.target = eye - self.directions().0 * self.distance;
    }

    /// Drags the content by a viewport offset (y down): the point at the target stays under the pointer.
    pub fn pan(&mut self, offset: [f64; 2], viewport_height: f64) {
        let camera = self.camera();
        let unit = camera.units_per_pixel(self.distance, viewport_height);
        self.target += (DVec3::from(camera.up()) * offset[1] - DVec3::from(camera.right()) * offset[0]) * unit;
    }

    /// Moves eye and target together along the ground: forward, right, and up.
    pub fn walk(&mut self, forward: f64, right: f64, up: f64) {
        let axis = self.up.vector();
        let camera = self.camera();
        let side = DVec3::from(camera.right());
        self.target += axis.cross(side) * forward + side * right + axis * up;
    }

    /// `factor` > 1 comes closer. The perspective moves the eye, the orthographic view enlarges.
    pub fn zoom(&mut self, factor: f64) {
        match &mut self.projection {
            Projection::Perspective { .. } => self.set_distance(self.distance / factor),
            Projection::Orthographic { height } => *height /= factor,
        }
    }

    /// Fits the box in a viewport of that aspect (width / height), keeping the direction of the view.
    pub fn frame(&mut self, bounds: &Aabb, aspect: f64) {
        let camera = self.camera();
        let (right, up, forward) = (DVec3::from(camera.right()), DVec3::from(camera.up()), DVec3::from(camera.forward()));
        let center = DVec3::from(bounds.center());
        // A single point still needs a size: any, since nothing says which.
        let radius = if bounds.diagonal() > 0.0 { bounds.diagonal() / 2.0 } else { 0.5 };
        let corners = bounds.corners().map(|c| DVec3::from(c) - center);
        self.target = center;
        match &mut self.projection {
            Projection::Perspective { fov_y } => {
                let tan = (*fov_y / 2.0).tan();
                let needed = corners.map(|c| (c.dot(up).abs() / tan).max(c.dot(right).abs() / (tan * aspect)) - c.dot(forward));
                self.distance = needed.into_iter().fold(radius, f64::max) * FRAME_MARGIN;
            }
            Projection::Orthographic { height } => {
                let needed = corners.map(|c| 2.0 * c.dot(up).abs().max(c.dot(right).abs() / aspect));
                *height = needed.into_iter().fold(radius * 1e-3, f64::max) * FRAME_MARGIN;
                self.distance = radius * 2.0;
            }
        }
    }

    /// Brings the target towards a moving point, at the same pace whatever the frame rate. `true` while it still moves.
    pub fn track(&mut self, point: [f64; 3], dt_s: f64) -> bool {
        let gap = DVec3::from(point) - self.target;
        if gap.length() <= self.distance * 1e-5 {
            self.target = point.into();
            return false;
        }
        self.target += gap * (1.0 - (-FOLLOW_RATE * dt_s).exp());
        true
    }

    /// Between two rigs, for an animated change of view: `t` from 0 to 1, along the shorter turn. Mode and kind of
    /// projection are those of `to`.
    pub fn between(from: &Self, to: &Self, t: f64) -> Self {
        let mix = |a: f64, b: f64| a + (b - a) * t;
        let turn = (to.azimuth - from.azimuth + PI).rem_euclid(TAU) - PI;
        let projection = match (from.projection, to.projection) {
            (Projection::Perspective { fov_y: a }, Projection::Perspective { fov_y: b }) => {
                Projection::Perspective { fov_y: mix(a, b) }
            }
            (Projection::Orthographic { height: a }, Projection::Orthographic { height: b }) => {
                Projection::Orthographic { height: mix(a, b) }
            }
            (_, other) => other,
        };
        Self {
            target: from.target.lerp(to.target, t),
            azimuth: from.azimuth + turn * t,
            elevation: mix(from.elevation, to.elevation),
            distance: mix(from.distance, to.distance),
            projection,
            ..*to
        }
    }

    /// Height of what is visible at the target.
    fn target_height(&self) -> f64 {
        match self.projection {
            Projection::Perspective { fov_y } => 2.0 * self.distance * (fov_y / 2.0).tan(),
            Projection::Orthographic { height } => height,
        }
    }

    /// From the target to the eye, and the top of the image: the second is the derivative of the first by elevation, so
    /// it exists at the poles too.
    fn directions(&self) -> (DVec3, DVec3) {
        let (a, b) = self.up.ground();
        let around = a * self.azimuth.cos() + b * self.azimuth.sin();
        let (sin, cos) = self.elevation.sin_cos();
        (around * cos + self.up.vector() * sin, self.up.vector() * cos - around * sin)
    }
}
