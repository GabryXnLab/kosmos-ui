//! Transizioni di colore e di valore con i token di movimento. GPUI non ha transizioni CSS: lo stato ricorda
//! verso dove va e da quando, il ridisegno è chiesto solo finché la transizione è in corso.

use std::time::{Duration, Instant};

use gpui_kit::*;

use crate::{Easing, Kosmos};

/// Avanzamento curvo (0-1) dopo `elapsed` su una transizione lunga `dur`.
pub fn eased(elapsed: Duration, dur: Duration, easing: Easing) -> f32 {
    if dur.is_zero() {
        return 1.;
    }
    easing.apply((elapsed.as_secs_f32() / dur.as_secs_f32()).clamp(0., 1.))
}

#[cfg(not(test))]
use std::time::Instant as Clock;
#[cfg(test)]
use test_clock::Clock;

/// Orologio delle transizioni, fermabile nei test: con le attese vere l'esito dipende dal carico della macchina.
#[cfg(test)]
pub(crate) mod test_clock {
    use std::cell::Cell;
    use std::time::{Duration, Instant};

    thread_local!(static FROZEN: Cell<Option<Instant>> = const { Cell::new(None) });

    pub(crate) struct Clock;

    impl Clock {
        pub(crate) fn now() -> Instant {
            FROZEN.get().unwrap_or_else(Instant::now)
        }
    }

    /// Ferma l'orologio di questo thread (se non lo è già) e lo manda avanti di `by`.
    pub(crate) fn advance(by: Duration) {
        FROZEN.set(Some(Clock::now() + by));
    }
}

/// Valore che raggiunge `target` in `dur`, partendo da dove si trovava al momento del cambio.
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    from: f32,
    target: f32,
    since: Instant,
}

impl Tween {
    pub fn at(value: f32) -> Self {
        Self { from: value, target: value, since: Clock::now() }
    }

    pub fn value(&self, dur: Duration, easing: Easing) -> f32 {
        self.from + (self.target - self.from) * eased(Clock::now().saturating_duration_since(self.since), dur, easing)
    }

    pub fn running(&self, dur: Duration) -> bool {
        self.from != self.target && Clock::now().saturating_duration_since(self.since) < dur
    }

    /// Cambia meta ripartendo dal valore attuale; nulla se la meta è la stessa.
    pub fn go(&mut self, target: f32, dur: Duration, easing: Easing) {
        if self.target != target {
            self.from = self.value(dur, easing);
            self.target = target;
            self.since = Clock::now();
        }
    }
}

/// Vero quando l'hover va spento: ultimo input da dito o puntatore mai mosso (GPUI lo dà in `(0,0)`).
pub(crate) fn hover_off(window: &Window) -> bool {
    window.last_input_was_touch() || window.mouse_position() == Point::default()
}

/// Livello di hover (0-1) dell'elemento `id`: va in `motion.fast`. Restituisce il livello da usare
/// nel colore e la funzione da agganciare a `on_hover`. A riposo non chiede fotogrammi; con il movimento
/// ridotto del sistema il livello salta al valore finale.
pub fn hover_level(id: &ElementId, window: &mut Window, cx: &mut App) -> (f32, impl Fn(&bool, &mut Window, &mut App) + 'static + use<>) {
    let m = Kosmos::get(cx).theme.motion;
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "hover".into()), cx, |_, _| Tween::at(0.));
    let reduce = cx.reduce_motion();
    let t = *state.read(cx);
    // Col dito il puntatore resta dove si è toccato: l'hover finirebbe solo al tocco successivo.
    // Finché non si muove, GPUI lo dà in (0,0): non sta sopra chi occupa quell'angolo.
    let off = hover_off(window);
    let level = if off { 0. } else if reduce { t.target } else { t.value(m.fast, Easing::EaseOut) };
    if !off && !reduce && t.running(m.fast) {
        window.request_animation_frame();
    }
    let on_hover = move |h: &bool, w: &mut Window, cx: &mut App| {
        let h = *h;
        state.update(cx, |t, _| t.go(if h { 1. } else { 0. }, m.fast, Easing::EaseOut));
        w.refresh();
    };
    (level, on_hover)
}

/// Valore 0-1 dell'elemento `id` che segue `target` (0 o 1) in `dur`: interrompibile (un cambio di meta a metà corsa riparte
/// dal valore corrente) e, con il movimento ridotto, subito al valore finale. Chiede fotogrammi solo mentre corre.
pub fn eased_level(id: &ElementId, name: &'static str, target: f32, dur: Duration, easing: Easing, window: &mut Window, cx: &mut App) -> f32 {
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), name.into()), cx, |_, _| Tween::at(target));
    if cx.reduce_motion() {
        state.update(cx, |t, _| *t = Tween::at(target));
        return target;
    }
    state.update(cx, |t, _| t.go(target, dur, easing));
    let t = *state.read(cx);
    if t.running(dur) {
        window.request_animation_frame();
    }
    t.value(dur, easing)
}

/// Livello di pressione (0-1) dell'elemento `id`: sale e scende in `motion.fast`, come `hover_level`. GPUI non ha
/// trasformazioni di scala per i `div` (solo per le icone SVG): la pressione si legge nel colore o nell'opacità, non
/// in una scala 0,98. Restituisce il livello e `set(premuto)` da agganciare a mouse-down, mouse-up e mouse-up-out.
pub fn press_level(id: &ElementId, window: &mut Window, cx: &mut App) -> (f32, impl Fn(bool, &mut Window, &mut App) + Clone + 'static + use<>) {
    let m = Kosmos::get(cx).theme.motion;
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "press".into()), cx, |_, _| Tween::at(0.));
    let reduce = cx.reduce_motion();
    let t = *state.read(cx);
    let level = if reduce { t.target } else { t.value(m.fast, Easing::EaseOut) };
    if !reduce && t.running(m.fast) {
        window.request_animation_frame();
    }
    let set = move |down: bool, w: &mut Window, cx: &mut App| {
        state.update(cx, |t, _| t.go(if down { 1. } else { 0. }, m.fast, Easing::EaseOut));
        w.refresh();
    };
    (level, set)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Tween, eased, test_clock};
    use crate::Easing;

    /// Un cambio di meta a metà corsa riparte dal valore corrente, non dagli estremi.
    #[test]
    fn interrupted_tween_restarts_from_current_value() {
        let d = Duration::from_micros(100_000);
        test_clock::advance(Duration::ZERO);
        let mut t = Tween::at(0.);
        t.go(1., d, Easing::EaseOut);
        test_clock::advance(Duration::from_micros(40_000));
        let mid = t.value(d, Easing::EaseOut);
        assert!(mid > 0.05 && mid < 0.95);
        t.go(0., d, Easing::EaseOut);
        let after = t.value(d, Easing::EaseOut);
        assert!((after - mid).abs() < 0.1, "riparte da {mid}, non da un estremo ({after})");
        assert!(t.running(d));
    }

    #[test]
    fn eased_hits_ends_clamps_and_is_front_loaded() {
        let d = Duration::from_micros(100_000);
        assert_eq!(eased(Duration::ZERO, d, Easing::EaseOut), 0.);
        assert_eq!(eased(d, d, Easing::EaseOut), 1.);
        assert_eq!(eased(d * 5, d, Easing::EaseOut), 1.);
        assert!(eased(d / 2, d, Easing::EaseOut) > 0.5);
        assert_eq!(eased(Duration::ZERO, Duration::ZERO, Easing::EaseOut), 1.);
    }
}
