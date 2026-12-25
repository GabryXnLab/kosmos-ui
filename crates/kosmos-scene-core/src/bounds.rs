use glam::{DMat4, DVec3};

/// Axis-aligned box, never empty: a scene without geometry has no box (`Option`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    pub fn from_points(points: impl IntoIterator<Item = [f64; 3]>) -> Option<Self> {
        let mut points = points.into_iter().map(DVec3::from_array);
        let first = points.next()?;
        let (min, max) = points.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)));
        Some(Self { min: min.to_array(), max: max.to_array() })
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: DVec3::from(self.min).min(other.min.into()).to_array(),
            max: DVec3::from(self.max).max(other.max.into()).to_array(),
        }
    }

    pub fn center(&self) -> [f64; 3] {
        DVec3::from(self.min).midpoint(self.max.into()).to_array()
    }

    pub fn diagonal(&self) -> f64 {
        DVec3::from(self.min).distance(self.max.into())
    }

    pub fn corners(&self) -> [[f64; 3]; 8] {
        std::array::from_fn(|i| std::array::from_fn(|axis| if i >> axis & 1 == 0 { self.min[axis] } else { self.max[axis] }))
    }

    /// The box of the transformed box: contains the transformed content, not always tightly.
    pub fn transformed(&self, matrix: &DMat4) -> Self {
        let corners = self.corners().map(|c| matrix.transform_point3(c.into()));
        let (min, max) = corners.iter().fold((corners[0], corners[0]), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
        Self { min: min.to_array(), max: max.to_array() }
    }
}
