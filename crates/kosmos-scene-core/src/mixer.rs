//! Clips mixed into the pose of one instant, as `AnimationMixer` of three.js 0.188 does it: weighted base clips with
//! crossfades, additive overlays on top, and overlays that take some nodes over.

use std::{collections::BTreeMap, sync::Arc};

use glam::DQuat;

use crate::{Clip, NodeId, Pose, PoseFrame, Scene, SceneError, TrackValues, anim::slerp};

mod action;

use action::Action;

const IDENTITY_ROTATION: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

/// How a clip is started.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Playback {
    /// Seconds of the fade in, and of the fade out of the base clip it replaces.
    pub fade_s: f32,
    pub speed: f32,
    /// A base clip that does not loop stays on its last key; an overlay ends there, and what is below comes back.
    pub looped: bool,
}

impl Default for Playback {
    fn default() -> Self {
        Self { fade_s: 0.25, speed: 1.0, looped: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Property {
    Position,
    Rotation,
    Scale,
    Morph,
}

/// One property of one node that some clip drives, and its place in the flat buffers.
#[derive(Debug)]
struct Binding {
    property: Property,
    /// In `rest_poses`, or in `morphs` for weights.
    slot: usize,
    at: usize,
    width: usize,
}

#[derive(Debug)]
struct Overlay {
    action: Action,
    /// For each track of the clip, one after the other: what is taken away from its value (for a rotation, the
    /// conjugate of the reference).
    reference: Vec<f64>,
    /// Which tracks replace the value instead of adding to it.
    taken: Vec<bool>,
}

/// Plays the clips of a model. [`Mixer::advance`] gives the pose of every node any clip drives, so that the frames of
/// a mixer are complete ones ([`PoseFrame`]): a property no playing clip drives is back at the pose it had when the
/// mixer was made.
#[derive(Debug)]
pub struct Mixer {
    clips: Arc<[Clip]>,
    /// For each track of each clip; `None` for a node that is not in the scene or a track whose lengths do not agree.
    targets: Vec<Vec<Option<usize>>>,
    bindings: Vec<Binding>,
    rest_poses: Vec<(NodeId, Pose)>,
    morphs: Vec<NodeId>,
    rest: Vec<f64>,
    mixed: Vec<f64>,
    added: Vec<f64>,
    sample: Vec<f64>,
    /// Per binding: the sum of the base weights, and whether some overlay added to it.
    state: Vec<(f64, bool)>,
    /// In the order they were first played, which is the order they are mixed in.
    base: Vec<Action>,
    current: Option<usize>,
    overlays: Vec<Overlay>,
    time_s: f64,
}

impl Mixer {
    /// Takes the present pose and weights of the nodes of `scene` as the rest ones. Tracks of nodes that are not
    /// there, or whose lengths do not agree, are ignored.
    pub fn new(scene: &Scene, clips: impl Into<Arc<[Clip]>>) -> Self {
        let clips: Arc<[Clip]> = clips.into();
        let mut widths = BTreeMap::new();
        let key = |track: &crate::Track| {
            let property = match track.values {
                TrackValues::Position(_) => 0,
                TrackValues::Rotation(_) => 1,
                TrackValues::Scale(_) => 2,
                TrackValues::Morph { .. } => 3,
            };
            (track.node, property)
        };
        let usable = |track: &&crate::Track| track.is_valid() && scene.node(track.node).is_some();
        for track in clips.iter().flat_map(|c| &c.tracks).filter(usable) {
            let width = widths.entry(key(track)).or_insert(0);
            *width = track.width().max(*width);
        }
        let (mut bindings, mut rest) = (Vec::new(), Vec::new());
        let (mut rest_poses, mut morphs) = (Vec::<(NodeId, Pose)>::new(), Vec::new());
        let mut index = BTreeMap::new();
        for ((id, number), mut width) in widths {
            let Some(node) = scene.node(id) else { continue };
            let property = [Property::Position, Property::Rotation, Property::Scale, Property::Morph][number];
            let at = rest.len();
            let slot = if property == Property::Morph {
                width = width.max(node.morph_weights.len());
                rest.extend((0..width).map(|i| node.morph_weights.get(i).map_or(0.0, |&w| f64::from(w))));
                morphs.push(id);
                morphs.len() - 1
            } else {
                match property {
                    Property::Position => rest.extend(node.pose.position),
                    Property::Rotation => rest.extend(node.pose.rotation),
                    _ => rest.extend(node.pose.scale),
                }
                if rest_poses.last().is_none_or(|(last, _)| *last != id) {
                    rest_poses.push((id, node.pose));
                }
                rest_poses.len() - 1
            };
            index.insert((id, number), bindings.len());
            bindings.push(Binding { property, slot, at, width });
        }
        let targets = clips
            .iter()
            .map(|c| c.tracks.iter().map(|t| index.get(&key(t)).copied().filter(|_| t.is_valid())).collect())
            .collect();
        let widest = bindings.iter().map(|b| b.width).max().unwrap_or(0);
        Self {
            targets,
            mixed: rest.clone(),
            added: rest.clone(),
            sample: vec![0.0; widest],
            state: vec![(0.0, false); bindings.len()],
            clips,
            bindings,
            rest_poses,
            morphs,
            rest,
            base: Vec::new(),
            current: None,
            overlays: Vec::new(),
            time_s: 0.0,
        }
    }

    /// Makes `clip` the base one, from its start, fading from the previous one (from the rest pose for the first).
    /// Asking again for the looped clip already playing only changes its speed.
    pub fn play(&mut self, clip: &str, playback: Playback) -> Result<(), SceneError> {
        let clip = self.clip(clip)?;
        let fade = fade_of(playback)?;
        let previous = self.current.map(|i| self.base[i].clip);
        let known = self.base.iter().position(|a| a.clip == clip);
        if let Some(index) = known
            && previous == Some(clip)
            && playback.looped
            && self.base[index].looped
        {
            self.base[index].speed = f64::from(playback.speed);
            return Ok(());
        }
        let mut action = Action::new(clip, 1.0, playback.speed, playback.looped, true);
        match self.current {
            Some(old) if previous != Some(clip) => {
                if fade > 0.0 {
                    self.base[old].fade(fade, 1.0, 0.0);
                    action.fade(fade, 0.0, 1.0);
                } else {
                    self.base[old].enabled = false;
                }
            }
            None if fade > 0.0 => action.fade(fade, 0.0, 1.0),
            _ => {}
        }
        let index = match known {
            Some(index) => {
                self.base[index] = action;
                index
            }
            None => {
                self.base.push(action);
                self.base.len() - 1
            }
        };
        self.current = Some(index);
        Ok(())
    }

    /// Adds `clip`, from its start, on top of the base ones: what counts is its difference from the first key of
    /// `rest` (of itself without one; a property `rest` does not drive is added as it is). The nodes in `takes` are not
    /// added to but replaced, by `weight` from 0 to 1: a limb cannot make two gestures at once. Calling it again for
    /// the same clip restarts it with the new arguments.
    pub fn overlay(
        &mut self,
        clip: &str,
        rest: Option<&str>,
        takes: &[NodeId],
        weight: f32,
        playback: Playback,
    ) -> Result<(), SceneError> {
        let clip = self.clip(clip)?;
        let rest = rest.map(|name| self.clip(name)).transpose()?.unwrap_or(clip);
        let fade = fade_of(playback)?;
        if !weight.is_finite() {
            return Err(SceneError::NotFinite("overlay weight"));
        }
        let mut action = Action::new(clip, f64::from(weight), playback.speed, playback.looped, false);
        if fade > 0.0 {
            action.fade(fade, 0.0, 1.0);
        }
        let mut reference = Vec::new();
        for &target in &self.targets[clip] {
            let at = reference.len();
            let Some(binding) = target.map(|b| &self.bindings[b]) else { continue };
            reference.resize(at + binding.width, 0.0);
            let found = self.clips[rest].tracks.iter().zip(&self.targets[rest]).find(|(_, t)| **t == target);
            match found {
                Some((found, _)) => found.sample_into(0.0, &mut reference[at..]),
                None if binding.property == Property::Rotation => reference[at..].copy_from_slice(&IDENTITY_ROTATION),
                None => {}
            }
            if binding.property == Property::Rotation {
                let inverse = DQuat::from_slice(&reference[at..]).normalize().conjugate();
                reference[at..].copy_from_slice(&inverse.to_array());
            }
        }
        let taken = self.clips[clip].tracks.iter().map(|t| takes.contains(&t.node)).collect();
        let overlay = Overlay { action, reference, taken };
        match self.overlays.iter_mut().find(|o| o.action.clip == clip) {
            Some(old) => *old = overlay,
            None => self.overlays.push(overlay),
        }
        Ok(())
    }

    /// Fades an overlay out and then drops its effect; nothing happens for a clip that is not overlaid.
    pub fn stop_overlay(&mut self, clip: &str, fade_s: f32) {
        if let Some(action) = self.overlay_action(clip) {
            if fade_s > 0.0 && fade_s.is_finite() {
                action.fade(fade_s, 1.0, 0.0);
            } else {
                (action.enabled, action.fade) = (false, None);
            }
        }
    }

    /// Ends a fade in; a fade out goes on from the new weight. A weight that is not finite is ignored.
    pub fn set_overlay_weight(&mut self, clip: &str, weight: f32) {
        if let Some(action) = self.overlay_action(clip).filter(|_| weight.is_finite()) {
            action.weight = f64::from(weight);
            action.fade = action.fade.filter(|f| f.to == 0.0);
        }
    }

    /// Moves time on by `dt_s` (a negative or non finite one counts as zero) and writes the pose into `out`, reusing
    /// its vectors; [`PoseFrame::time_s`] is the sum of the steps. `false`: the pose just written will stay, so no
    /// other frame is needed until something is asked of the mixer.
    pub fn advance(&mut self, dt_s: f32, out: &mut PoseFrame) -> bool {
        let dt = if dt_s.is_finite() && dt_s > 0.0 { f64::from(dt_s) } else { 0.0 };
        self.time_s += dt;
        self.mix_base(dt);
        self.mix_overlays(dt);
        self.write(out);
        let base = self.base.iter();
        let overlays = self.overlays.iter().map(|o| &o.action);
        base.chain(overlays).any(|a| a.is_moving(duration(&self.clips[a.clip])))
    }

    fn mix_base(&mut self, dt: f64) {
        self.state.fill((0.0, false));
        for action in &mut self.base {
            let clip = &self.clips[action.clip];
            action.step(dt, duration(clip));
            let weight = action.effective;
            if weight <= 0.0 {
                continue;
            }
            for (track, &target) in clip.tracks.iter().zip(&self.targets[action.clip]) {
                let Some(target) = target else { continue };
                let binding = &self.bindings[target];
                let range = binding.at..binding.at + binding.width;
                let sample = &mut self.sample[..binding.width];
                sample.copy_from_slice(&self.rest[range.clone()]);
                track.sample_into(action.time, sample);
                let sum = &mut self.state[target].0;
                if *sum == 0.0 {
                    self.mixed[range].copy_from_slice(sample);
                    *sum = weight;
                } else {
                    *sum += weight;
                    mix(binding.property, &mut self.mixed[range], sample, weight / *sum);
                }
            }
        }
        for (binding, &(sum, _)) in self.bindings.iter().zip(&self.state) {
            let range = binding.at..binding.at + binding.width;
            if sum == 0.0 {
                self.mixed[range.clone()].copy_from_slice(&self.rest[range]);
            } else if sum < 1.0 {
                mix(binding.property, &mut self.mixed[range.clone()], &self.rest[range], 1.0 - sum);
            }
        }
    }

    fn mix_overlays(&mut self, dt: f64) {
        for overlay in &mut self.overlays {
            let clip = &self.clips[overlay.action.clip];
            overlay.action.step(dt, duration(clip));
            let weight = overlay.action.effective;
            if weight <= 0.0 {
                continue;
            }
            let mut at = 0;
            for ((track, &target), &taken) in clip.tracks.iter().zip(&self.targets[overlay.action.clip]).zip(&overlay.taken) {
                let Some(target) = target else { continue };
                let binding = &self.bindings[target];
                let range = binding.at..binding.at + binding.width;
                let reference = &overlay.reference[at..at + binding.width];
                at += binding.width;
                if taken {
                    continue;
                }
                let sample = &mut self.sample[..binding.width];
                sample.fill(0.0);
                track.sample_into(overlay.action.time, sample);
                let added = &mut self.added[range];
                let first = !std::mem::replace(&mut self.state[target].1, true);
                if binding.property == Property::Rotation {
                    let sum = if first { IDENTITY_ROTATION } else { quat(added) };
                    let delta = DQuat::from_slice(reference) * DQuat::from_slice(sample);
                    let next = (DQuat::from_array(sum) * delta).to_array();
                    added.copy_from_slice(&slerp(sum, next, weight));
                } else {
                    if first {
                        added.fill(0.0);
                    }
                    // A narrower weights track says nothing about the targets past its own.
                    for i in 0..track.width() {
                        added[i] += (sample[i] - reference[i]) * weight;
                    }
                }
            }
        }
        for (binding, &(_, added)) in self.bindings.iter().zip(&self.state) {
            if !added {
                continue;
            }
            let range = binding.at..binding.at + binding.width;
            let (mixed, added) = (&mut self.mixed[range.clone()], &self.added[range]);
            if binding.property == Property::Rotation {
                let product = DQuat::from_slice(mixed) * DQuat::from_slice(added);
                mixed.copy_from_slice(&product.to_array());
            } else {
                mixed.iter_mut().zip(added).for_each(|(m, a)| *m += a);
            }
        }
        // The taken nodes come last, over everything else.
        for overlay in &self.overlays {
            let weight = overlay.action.effective.min(1.0);
            if weight <= 0.0 {
                continue;
            }
            let clip = overlay.action.clip;
            let tracks = self.clips[clip].tracks.iter().zip(&self.targets[clip]).zip(&overlay.taken);
            for ((track, &target), _) in tracks.filter(|(_, taken)| **taken) {
                let Some(target) = target else { continue };
                let binding = &self.bindings[target];
                let mixed = &mut self.mixed[binding.at..binding.at + binding.width];
                let sample = &mut self.sample[..binding.width];
                sample.copy_from_slice(mixed);
                track.sample_into(overlay.action.time, sample);
                mix(binding.property, mixed, sample, weight);
            }
        }
    }

    fn write(&self, out: &mut PoseFrame) {
        out.time_s = self.time_s;
        out.poses.clone_from(&self.rest_poses);
        out.morphs.resize_with(self.morphs.len(), || (NodeId(0), Vec::new()));
        for binding in &self.bindings {
            let value = &self.mixed[binding.at..binding.at + binding.width];
            let three = || [value[0], value[1], value[2]];
            match binding.property {
                Property::Position => out.poses[binding.slot].1.position = three(),
                Property::Rotation => out.poses[binding.slot].1.rotation = quat(value),
                Property::Scale => out.poses[binding.slot].1.scale = three(),
                Property::Morph => {
                    let (node, weights) = &mut out.morphs[binding.slot];
                    *node = self.morphs[binding.slot];
                    weights.clear();
                    weights.extend(value.iter().map(|&w| w as f32));
                }
            }
        }
    }

    fn clip(&self, name: &str) -> Result<usize, SceneError> {
        self.clips.iter().position(|c| c.name == name).ok_or_else(|| SceneError::UnknownClip(name.to_owned()))
    }

    fn overlay_action(&mut self, clip: &str) -> Option<&mut Action> {
        let clips = &self.clips;
        self.overlays.iter_mut().map(|o| &mut o.action).find(|a| clips[a.clip].name == clip)
    }
}

fn duration(clip: &Clip) -> f64 {
    if clip.duration_s.is_finite() { f64::from(clip.duration_s) } else { 0.0 }
}

fn fade_of(playback: Playback) -> Result<f32, SceneError> {
    if playback.fade_s.is_finite() && playback.speed.is_finite() {
        Ok(playback.fade_s.max(0.0))
    } else {
        Err(SceneError::NotFinite("playback"))
    }
}

fn quat(value: &[f64]) -> [f64; 4] {
    [value[0], value[1], value[2], value[3]]
}

/// Moves `into` towards `from` by `t`.
fn mix(property: Property, into: &mut [f64], from: &[f64], t: f64) {
    if property == Property::Rotation {
        into.copy_from_slice(&slerp(quat(into), quat(from), t));
    } else {
        into.iter_mut().zip(from).for_each(|(a, b)| *a = *a * (1.0 - t) + b * t);
    }
}
