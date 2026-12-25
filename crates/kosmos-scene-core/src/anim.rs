//! Animation data and its sampling, with the rules of three.js 0.188. Mixing is in [`Mixer`](crate::Mixer).

use crate::NodeId;

/// A named set of tracks played together.
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub name: String,
    /// The last key of all the tracks.
    pub duration_s: f32,
    pub tracks: Vec<Track>,
}

/// One property of one node over time.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub node: NodeId,
    /// Seconds, strictly increasing.
    pub times: Vec<f32>,
    pub interpolation: Interpolation,
    /// One value per time; with [`Interpolation::CubicSpline`] three: in-tangent, value, out-tangent.
    pub values: TrackValues,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Step,
    Linear,
    /// Hermite spline with the glTF meaning: tangents are per second.
    CubicSpline,
}

/// What a track drives, with the meaning of the fields of [`Pose`](crate::Pose) and of
/// [`Node::morph_weights`](crate::Node::morph_weights).
#[derive(Debug, Clone, PartialEq)]
pub enum TrackValues {
    Position(Vec<[f32; 3]>),
    /// Quaternions `x y z w`.
    Rotation(Vec<[f32; 4]>),
    Scale(Vec<[f32; 3]>),
    /// `per_key` weights (one per morph target) for each value, one after the other.
    Morph { per_key: usize, weights: Vec<f32> },
}

impl Clip {
    /// Gives `each` the value of every track at `time_s`: three numbers for a position or a scale, four for a
    /// quaternion, one per morph target for weights. Before the first key and after the last one the value holds.
    /// `buffer` is only scratch space, so nothing is allocated once it has grown; a track whose lengths do not agree
    /// is left out.
    pub fn sample(&self, time_s: f32, buffer: &mut Vec<f64>, mut each: impl FnMut(&Track, &[f64])) {
        for track in self.tracks.iter().filter(|t| t.is_valid()) {
            buffer.clear();
            buffer.resize(track.width(), 0.0);
            track.sample_into(f64::from(time_s), buffer);
            each(track, buffer);
        }
    }
}

impl Track {
    /// Numbers in one value.
    pub(crate) fn width(&self) -> usize {
        match &self.values {
            TrackValues::Position(_) | TrackValues::Scale(_) => 3,
            TrackValues::Rotation(_) => 4,
            TrackValues::Morph { per_key, .. } => *per_key,
        }
    }

    fn data(&self) -> &[f32] {
        match &self.values {
            TrackValues::Position(v) | TrackValues::Scale(v) => v.as_flattened(),
            TrackValues::Rotation(v) => v.as_flattened(),
            TrackValues::Morph { weights, .. } => weights,
        }
    }

    fn per_key(&self) -> usize {
        if self.interpolation == Interpolation::CubicSpline { 3 } else { 1 }
    }

    pub(crate) fn is_valid(&self) -> bool {
        let expected = self.times.len().checked_mul(self.width()).and_then(|n| n.checked_mul(self.per_key()));
        !self.times.is_empty() && self.width() > 0 && expected == Some(self.data().len())
    }

    /// Writes the first [`Track::width`] numbers of `out`. The track must be valid.
    pub(crate) fn sample_into(&self, time: f64, out: &mut [f64]) {
        let (width, per_key, data) = (self.width(), self.per_key(), self.data());
        let out = &mut out[..width];
        // The middle one of the three values of a cubic key.
        let value = |key: usize| &data[(key * per_key + per_key / 2) * width..][..width];
        let next = self.times.partition_point(|&t| f64::from(t) <= time);
        if next == 0 || next == self.times.len() || self.interpolation == Interpolation::Step {
            for (out, v) in out.iter_mut().zip(value(next.saturating_sub(1))) {
                *out = f64::from(*v);
            }
            return;
        }
        let (t0, t1) = (f64::from(self.times[next - 1]), f64::from(self.times[next]));
        let p = (time - t0) / (t1 - t0);
        let (a, b) = (value(next - 1), value(next));
        let rotation = matches!(self.values, TrackValues::Rotation(_));
        match self.interpolation {
            Interpolation::CubicSpline => {
                let (pp, ppp) = (p * p, p * p * p);
                let s2 = -2.0 * ppp + 3.0 * pp;
                let s3 = ppp - pp;
                let (s0, s1) = (1.0 - s2, s3 - pp + p);
                let out_tangent = &data[((next - 1) * 3 + 2) * width..][..width];
                let in_tangent = &data[next * 3 * width..][..width];
                for i in 0..width {
                    let m0 = f64::from(out_tangent[i]) * (t1 - t0);
                    let m1 = f64::from(in_tangent[i]) * (t1 - t0);
                    out[i] = s0 * f64::from(a[i]) + s1 * m0 + s2 * f64::from(b[i]) + s3 * m1;
                }
                if rotation {
                    let length = out.iter().map(|v| v * v).sum::<f64>().sqrt();
                    if length > 0.0 {
                        out.iter_mut().for_each(|v| *v /= length);
                    }
                }
            }
            _ if rotation => {
                let quat = |v: &[f32]| std::array::from_fn(|i| f64::from(v[i]));
                out.copy_from_slice(&slerp(quat(a), quat(b), p));
            }
            _ => {
                for i in 0..width {
                    out[i] = f64::from(a[i]) * (1.0 - p) + f64::from(b[i]) * p;
                }
            }
        }
    }
}

/// `Quaternion.slerpFlat` of three.js: the short way round, a normalized lerp for small angles.
pub(crate) fn slerp(a: [f64; 4], mut b: [f64; 4], t: f64) -> [f64; 4] {
    if a == b {
        return a;
    }
    let mut dot: f64 = a.iter().zip(&b).map(|(a, b)| a * b).sum();
    if dot < 0.0 {
        b = b.map(|v| -v);
        dot = -dot;
    }
    if dot < 0.9995 {
        let theta = dot.acos();
        let (s, t) = (((1.0 - t) * theta).sin() / theta.sin(), (t * theta).sin() / theta.sin());
        std::array::from_fn(|i| a[i] * s + b[i] * t)
    } else {
        let mixed: [f64; 4] = std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * t);
        let length = mixed.iter().map(|v| v * v).sum::<f64>().sqrt();
        mixed.map(|v| v / length)
    }
}
