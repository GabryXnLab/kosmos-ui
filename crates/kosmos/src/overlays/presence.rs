//! Presenza degli overlay: un overlay chiuso resta montato per la durata dell'uscita e poi si toglie.
//!
//! Unico punto degli overlay che decide ingresso e uscita (la guardia `tests/it/presence_guard.rs` vieta `with_animation` fuori da qui): sopra `Presence`
//! di gpui-base, con durate e curve da `Motion` (ingresso `slow`, uscita `fast`) e, con il movimento ridotto,
//! passaggio immediato fra presente e assente.
use gpui_kit::base::{Presence, Transition, TransitionId};
use gpui_kit::*;

use crate::Kosmos;

/// Quanto dell'overlay si vede, da 0 (assente) a 1 (a regime), con la curva di `Motion::appear`.
/// `None`: l'uscita è finita e l'overlay va tolto dall'albero.
pub(crate) fn sample(id: impl Into<TransitionId>, present: bool, window: &mut Window, cx: &mut App) -> Option<f32> {
    let m = Kosmos::get(cx).theme.motion;
    let (dur, e) = (if present { m.slow } else { m.fast }, m.appear);
    let s = Presence::new(id, present).transition(Transition::new(dur).ease(move |t| e.apply(t))).sample(window, cx);
    s.should_render().then(|| s.progress.clamp(0., 1.))
}

/// Durata dopo cui un overlay chiuso non è più montato (zero con il movimento ridotto): per chi rimuove con un timer.
pub(crate) fn exit_duration(cx: &App) -> std::time::Duration {
    if cx.reduce_motion() { std::time::Duration::ZERO } else { Kosmos::get(cx).theme.motion.fast }
}
