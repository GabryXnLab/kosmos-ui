//! La pressione a dito giù. Il dito non ha `MouseDown` fino al rilascio: GPUI offre però a ogni inizio di tocco un
//! `TouchDragEvent`, che qui si osserva senza `prevent_default`, così nessuno lo prende e lo scorrimento resta. Un gesto
//! non preso non manda più né `Moved` né `Ended`: la pressione si toglie su clic, inizio di scorrimento, pressione lunga
//! e comunque dopo [`Motion::hover_open`](crate::Motion), più lungo della pressione lunga.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;

/// Il dito è sul controllo; il `Task` è il tempo massimo, e a riposo non c'è.
#[derive(Default)]
struct TouchPress {
    held: Option<Task<()>>,
}

/// Toglie la pressione, solo se l'ha messa il dito: mouse e tastiera restano come sono.
fn release(state: &Entity<TouchPress>, set: &impl Fn(bool, &mut Window, &mut App), window: &mut Window, cx: &mut App) {
    if state.update(cx, |s, _| s.held.take()).is_some() {
        set(false, window, cx);
    }
}

fn arm(state: &Entity<TouchPress>, max: Duration, set: impl Fn(bool, &mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    let weak = state.downgrade();
    let task = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(max).await;
        let _ = cx.update(|window, cx| {
            if let Some(state) = weak.upgrade() {
                release(&state, &set, window, cx);
            }
        });
    });
    state.update(cx, |s, _| s.held = Some(task));
}

/// Strato senza aspetto, grande quanto il controllo `id`, che porta `set` della sua pressione sotto il dito.
pub(super) fn layer<F: Fn(bool, &mut Window, &mut App) + Clone + 'static>(id: &ElementId, set: F, window: &mut Window, cx: &mut App) -> impl IntoElement + use<F> {
    let max = Kosmos::get(cx).theme.motion.hover_open;
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "touch".into()), cx, |_, _| TouchPress::default());
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            let (s, f, h) = (state.clone(), set.clone(), hitbox.clone());
            window.on_mouse_event(move |e: &TouchDragEvent, phase, window, cx| match e.phase {
                // In bolla: chi sta sopra e ha già preso il dito (lo strato di un foglio in corsa) non preme nulla.
                TouchPhase::Started => {
                    if phase.bubble() && !window.default_prevented() && h.is_hovered_at(e.start_position, window) {
                        f(true, window, cx);
                        arm(&s, max, f.clone(), window, cx);
                    }
                }
                // In cattura: chi ha preso il gesto (il cursore di uno slider) ferma la bolla.
                TouchPhase::Moved if !phase.bubble() && s.read(cx).held.is_some() => {
                    if h.bounds.contains(&e.position) {
                        arm(&s, max, f.clone(), window, cx);
                    } else {
                        release(&s, &f, window, cx);
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled if !phase.bubble() => release(&s, &f, window, cx),
                _ => {}
            });
            let (s, f) = (state.clone(), set.clone());
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if !phase.bubble() {
                    release(&s, &f, window, cx);
                }
            });
            let (s, f) = (state.clone(), set.clone());
            window.on_mouse_event(move |e: &ScrollEvent, phase, window, cx| {
                if !phase.bubble() && e.touch_phase == TouchPhase::Started && e.source == ScrollSource::Touch {
                    release(&s, &f, window, cx);
                }
            });
            let (s, f) = (state.clone(), set.clone());
            window.on_mouse_event(move |e: &LongPressEvent, phase, window, cx| {
                if !phase.bubble() && e.phase == TouchPhase::Started {
                    release(&s, &f, window, cx);
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
