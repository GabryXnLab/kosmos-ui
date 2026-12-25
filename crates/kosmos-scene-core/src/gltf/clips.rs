//! Animations.

use ::gltf::json::{
    animation::{Interpolation as Source, Property},
    validation::Checked,
};

use crate::{Clip, Interpolation, NodeId, SceneError, Track, TrackValues};

use super::{Loader, accessor::Kind, invalid, item};

impl Loader<'_> {
    /// A morph track of a mesh split into several nodes is repeated for each of them.
    pub(super) fn clips(&mut self) -> Result<Vec<Clip>, SceneError> {
        let root = self.root;
        let mut clips = Vec::with_capacity(root.animations.len());
        for (number, animation) in root.animations.iter().enumerate() {
            let mut tracks = Vec::with_capacity(animation.channels.len());
            for channel in &animation.channels {
                let target = channel.target.node.value();
                item(&root.nodes, target, "node")?;
                // A node outside the loaded scene has nothing to move.
                let Some(node) = self.nodes[target] else { continue };
                let sampler = item(&animation.samplers, channel.sampler.value(), "sampler")?;
                let interpolation = match sampler.interpolation {
                    Checked::Valid(Source::Linear) => Interpolation::Linear,
                    Checked::Valid(Source::Step) => Interpolation::Step,
                    Checked::Valid(Source::CubicSpline) => Interpolation::CubicSpline,
                    Checked::Invalid => return Err(invalid("unknown interpolation")),
                };
                let times = self.buffer.floats(sampler.input.value(), Kind::Scalar)?;
                if times.is_empty() || times[0] < 0.0 || !times.windows(2).all(|t| t[0] < t[1]) {
                    return Err(invalid("key times must be positive and increasing"));
                }
                let per_time = if interpolation == Interpolation::CubicSpline { 3 } else { 1 };
                let values = times.len() * per_time;
                let output = sampler.output.value();
                let Checked::Valid(path) = channel.target.path else { return Err(invalid("unknown target path")) };
                let mut add = |node: NodeId, values: TrackValues| {
                    tracks.push(Track { node, times: times.clone(), interpolation, values });
                };
                match path {
                    Property::Translation => {
                        add(node, TrackValues::Position(exactly(self.buffer.arrays(output, Kind::Vec3)?, values)?));
                    }
                    Property::Rotation => {
                        add(node, TrackValues::Rotation(exactly(self.buffer.arrays(output, Kind::Vec4)?, values)?));
                    }
                    Property::Scale => {
                        add(node, TrackValues::Scale(exactly(self.buffer.arrays(output, Kind::Vec3)?, values)?));
                    }
                    Property::MorphTargetWeights => {
                        let mesh = root.nodes[target].mesh.and_then(|m| root.meshes.get(m.value()));
                        let per_key = mesh.and_then(|m| m.primitives.first()?.targets.as_ref()).map_or(0, Vec::len);
                        if per_key == 0 {
                            return Err(invalid("morph weights animated on a node without morph targets"));
                        }
                        let weights = self.buffer.floats(output, Kind::Scalar)?;
                        let weights = exactly(weights, values.saturating_mul(per_key))?;
                        for &carrier in &self.carriers[target] {
                            // `add` copies the times too.
                            self.buffer.budget.spend(size_of::<Track>() + size_of_val(times.as_slice()))?;
                            let weights = self.buffer.budget.copy(&weights)?;
                            add(carrier, TrackValues::Morph { per_key, weights });
                        }
                    }
                }
            }
            let duration_s = tracks.iter().filter_map(|t| t.times.last()).fold(0.0, |a: f32, &b| a.max(b));
            let name = animation.name.clone().unwrap_or_else(|| format!("animation_{number}"));
            clips.push(Clip { name, duration_s, tracks });
        }
        Ok(clips)
    }
}

fn exactly<T>(values: Vec<T>, expected: usize) -> Result<Vec<T>, SceneError> {
    if values.len() == expected {
        Ok(values)
    } else {
        Err(SceneError::LengthMismatch { attribute: "animation values", found: values.len(), expected })
    }
}
