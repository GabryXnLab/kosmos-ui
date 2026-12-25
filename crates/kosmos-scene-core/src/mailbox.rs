//! Poses from the thread that produces them to the one that draws: only the newest one matters.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::{NodeId, Pose};

/// Everything a producer moves, at one instant ([`Scene::apply`](crate::Scene::apply)). A frame that is skipped is
/// gone for good, so each one must hold every node and every set of weights the producer drives, not only what
/// changed since the previous one.
#[derive(Debug, Clone, Default)]
pub struct PoseFrame {
    /// On the clock of the producer.
    pub time_s: f64,
    pub poses: Vec<(NodeId, Pose)>,
    /// As [`Node::morph_weights`](crate::Node::morph_weights).
    pub morphs: Vec<(NodeId, Vec<f32>)>,
}

/// A one-place mailbox. `wake` runs on the publishing thread, outside the lock, each time the mailbox goes from empty
/// to full: it is where the drawing thread is told to look.
pub fn pose_channel(wake: impl Fn() + Send + Sync + 'static) -> (PoseSender, PoseReceiver) {
    let shared = Arc::new(Shared { slot: Mutex::new(None), wake: Box::new(wake) });
    (PoseSender(shared.clone()), PoseReceiver(shared))
}

struct Shared {
    slot: Mutex<Option<PoseFrame>>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl Shared {
    /// Only whole values are swapped under the lock, so a poisoned one still holds a good frame.
    fn slot(&self) -> MutexGuard<'_, Option<PoseFrame>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Clone)]
pub struct PoseSender(Arc<Shared>);

impl PoseSender {
    /// Replaces the frame not yet taken, if any.
    pub fn publish(&self, frame: PoseFrame) {
        // The lock is released at the end of this statement: the old frame is freed outside it.
        let skipped = self.0.slot().replace(frame);
        if skipped.is_none() {
            (self.0.wake)();
        }
    }
}

pub struct PoseReceiver(Arc<Shared>);

impl PoseReceiver {
    /// The newest frame, `None` if nothing was published since the last call.
    pub fn take(&mut self) -> Option<PoseFrame> {
        self.0.slot().take()
    }
}
