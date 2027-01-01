//! Il dito su [`TouchSlider`](super::TouchSlider): lo slider di gpui-base prende il gesto al contatto, prima di saperne
//! il verso, e in una pagina che scorre una striscia verticale partita da lui cambiava il valore e non scorreva. Qui il
//! contatto non arriva allo slider: GPUI riconosce la corsa e il suo asse, e solo quella orizzontale muove il valore.
//! Il tocco semplice resta un clic, dato dallo slider.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::components::SliderState;

#[derive(Clone, Copy, Default)]
enum Finger {
    #[default]
    Idle,
    /// Il dito ha fermato un'inerzia: GPUI apre la corsa senza spostamento, l'asse lo dice il primo passo.
    /// Se l'inerzia era del cursore, per l'utente non c'era nulla da fermare: alzato lì (`Some`) è un tocco.
    Pending(Option<Point<Pixels>>),
    Slide(Point<Pixels>),
    /// Dopo il rilascio GPUI manda l'inerzia del dito: non deve muovere la lista sotto.
    Inertia,
    /// Quell'inerzia è finita, da sé o sotto un dito nuovo: lo dice il prossimo inizio.
    Settled,
}

/// Strato senza aspetto, da mettere per ultimo sopra la traccia.
pub(super) fn layer(id: &ElementId, slider: &Entity<SliderState>, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "finger".into()), cx, |_, _| Finger::default());
    let slider = slider.clone();
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            let h = hitbox.clone();
            // In bolla lo strato viene prima dello slider, che sta sotto: fermarla senza `prevent_default` lascia il gesto a GPUI.
            window.on_mouse_event(move |e: &TouchDragEvent, phase, window, cx| {
                if phase.bubble() && e.phase == TouchPhase::Started && !window.default_prevented() && h.is_hovered_at(e.start_position, window) {
                    cx.stop_propagation();
                }
            });
            window.on_mouse_event(move |e: &ScrollEvent, phase, window, cx| {
                let ScrollDelta::Pixels(delta) = e.delta else { return };
                if phase.bubble() || e.source != ScrollSource::Touch {
                    return;
                }
                let across = delta.x != Pixels::ZERO && delta.y == Pixels::ZERO;
                let was = *state.read(cx);
                let next = match (was, e.touch_phase) {
                    (_, TouchPhase::Started) if across && hitbox.is_hovered_at(e.position, window) => Finger::Slide(e.position + delta),
                    (_, TouchPhase::Started) if delta == Point::default() && hitbox.is_hovered_at(e.position, window) => {
                        state.update(cx, |s, _| *s = Finger::Pending(matches!(was, Finger::Settled).then_some(e.position)));
                        return;
                    }
                    (Finger::Pending(_), TouchPhase::Moved) if across => Finger::Slide(e.position + delta),
                    (Finger::Slide(at), TouchPhase::Moved) => Finger::Slide(at + delta),
                    (Finger::Slide(_), _) => Finger::Inertia,
                    (Finger::Inertia, TouchPhase::Moved) => Finger::Inertia,
                    (Finger::Inertia, TouchPhase::Ended | TouchPhase::Cancelled) => Finger::Settled,
                    (Finger::Pending(Some(at)), TouchPhase::Ended) => {
                        slider.update(cx, |s, cx| s.update_value_by_position(Axis::Horizontal, at, false, window, cx));
                        slider.update(cx, |s, cx| s.handle_release(cx));
                        Finger::Idle
                    }
                    (Finger::Idle | Finger::Settled | Finger::Pending(_), _) | (_, TouchPhase::Started) => {
                        state.update(cx, |s, _| *s = Finger::Idle);
                        return;
                    }
                };
                state.update(cx, |s, _| *s = next);
                cx.stop_propagation();
                match (was, next) {
                    (_, Finger::Slide(at)) => slider.update(cx, |s, cx| s.update_value_by_position(Axis::Horizontal, at, false, window, cx)),
                    (Finger::Slide(_), _) => slider.update(cx, |s, cx| s.handle_release(cx)),
                    _ => {}
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
