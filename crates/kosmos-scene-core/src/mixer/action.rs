//! The clock and the weight of one playing clip, as `AnimationAction` of three.js moves them.

#[derive(Debug, Clone, Copy)]
pub(super) struct Fade {
    elapsed: f64,
    length: f64,
    from: f64,
    pub(super) to: f64,
}

#[derive(Debug)]
pub(super) struct Action {
    pub(super) clip: usize,
    pub(super) time: f64,
    pub(super) speed: f64,
    pub(super) looped: bool,
    /// At the end of a clip that does not loop: stay on the last key, or count no more.
    holds: bool,
    paused: bool,
    pub(super) enabled: bool,
    pub(super) weight: f64,
    pub(super) fade: Option<Fade>,
    /// Weight of the last step, fade included.
    pub(super) effective: f64,
}

impl Action {
    pub(super) fn new(clip: usize, weight: f64, speed: f32, looped: bool, holds: bool) -> Self {
        let speed = f64::from(speed);
        Self { clip, time: 0.0, speed, looped, holds, paused: false, enabled: true, weight, fade: None, effective: 0.0 }
    }

    pub(super) fn fade(&mut self, seconds: f32, from: f64, to: f64) {
        self.fade = Some(Fade { elapsed: 0.0, length: f64::from(seconds), from, to });
    }

    pub(super) fn step(&mut self, dt: f64, duration: f64) {
        self.effective = 0.0;
        if !self.enabled {
            return;
        }
        let delta = if self.paused { 0.0 } else { dt * self.speed };
        if delta != 0.0 {
            let time = self.time + delta;
            if duration <= 0.0 {
                (self.time, self.paused) = (0.0, true);
            } else if self.looped {
                self.time = if (0.0..duration).contains(&time) { time } else { time.rem_euclid(duration) };
            } else {
                self.time = time.clamp(0.0, duration);
                self.paused = time >= duration || time < 0.0;
            }
            if self.paused && !self.looped && !self.holds {
                self.enabled = false;
                return;
            }
        }
        self.effective = self.weight;
        if let Some(fade) = &mut self.fade {
            fade.elapsed += dt;
            let done = fade.elapsed >= fade.length;
            let progress = if done { 1.0 } else { fade.elapsed / fade.length };
            self.effective *= fade.from + (fade.to - fade.from) * progress;
            if done {
                self.enabled = fade.to != 0.0;
                self.fade = None;
            }
        }
    }

    /// Whether the next step would change something.
    pub(super) fn is_moving(&self, duration: f64) -> bool {
        let playing = !self.paused && self.speed != 0.0 && duration > 0.0 && self.weight > 0.0;
        self.enabled && (self.fade.is_some() || playing)
    }
}
