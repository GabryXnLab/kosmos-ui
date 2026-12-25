//! Ancore del tour: l'app marca gli elementi bersaglio, che registrano i propri limiti di finestra in `prepaint`.

use std::collections::HashMap;
use std::rc::{Rc, Weak};

use gpui_kit::prelude::*;
use gpui_kit::*;

/// Ultimi limiti di un bersaglio. `alive` cade con lo stato dell'elemento, cioè al primo fotogramma che non lo
/// disegna più: un bersaglio sparito non lascia il velo bucato su un posto vuoto.
struct Seen {
    bounds: Bounds<Pixels>,
    alive: Weak<()>,
}

impl Seen {
    fn live(&self) -> Option<Bounds<Pixels>> {
        (self.alive.strong_count() > 0).then_some(self.bounds)
    }
}

/// Per chiave e per finestra: due finestre con la stessa chiave non si sovrascrivono a ogni fotogramma.
#[derive(Default)]
struct Anchors(HashMap<SharedString, HashMap<WindowId, Seen>>);

impl Global for Anchors {}

/// Limiti, nell'ultimo fotogramma, dell'elemento marcato `key`; `None` se non è disegnato (mai, o non più).
pub fn anchor_bounds(cx: &App, key: &str) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>()?.0.get(key)?.values().find_map(Seen::live)
}

/// Come [`anchor_bounds`], solo per la finestra `window`: quella che il tour sta disegnando.
pub(super) fn anchor_bounds_in(cx: &App, window: WindowId, key: &str) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>()?.0.get(key)?.get(&window)?.live()
}

/// Segnaposto che registra i limiti del suo genitore sotto `key`: da mettere come figlio di un elemento `relative()`.
/// Non disegna e non prende il mouse. Se i limiti cambiano chiede un nuovo fotogramma, così il tour li segue.
pub fn tour_anchor_probe(key: impl Into<SharedString>) -> impl IntoElement {
    let key: SharedString = key.into();
    canvas(
        move |bounds, window, cx| {
            let token = window.with_global_id(ElementId::Name(key.clone()), |id, window| {
                window.with_element_state(id, |token: Option<Rc<()>>, _| {
                    let token = token.unwrap_or_default();
                    (token.clone(), token)
                })
            });
            let id = window.window_handle().window_id();
            let seen = Seen { bounds, alive: Rc::downgrade(&token) };
            let old = cx.default_global::<Anchors>().0.entry(key.clone()).or_default().insert(id, seen);
            if old.and_then(|o| o.live()) != Some(bounds) {
                window.refresh();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
    .top_0()
    .left_0()
}

/// Marca `element` come bersaglio `key` di un [`crate::Tour`]: lo avvolge in un contenitore `relative` con il
/// segnaposto. Se l'avvolgimento disturba il layout, usare [`tour_anchor_probe`] dentro l'elemento.
pub fn tour_anchor(key: impl Into<SharedString>, element: impl IntoElement) -> Div {
    div().relative().child(element).child(tour_anchor_probe(key))
}

#[cfg(test)]
mod tests {
    use gpui_kit::prelude::*;
    use gpui_kit::{TestAppContext, Window, div, px};

    use super::{anchor_bounds_in, tour_anchor};

    struct Host(f32);

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(div().ml(px(self.0)).child(tour_anchor("x", div().w(px(10.)).h(px(10.)))))
        }
    }

    #[gpui_kit::test]
    fn due_finestre_con_la_stessa_chiave_non_si_sovrascrivono(cx: &mut TestAppContext) {
        let a = cx.add_window(|_, _| Host(10.));
        let b = cx.add_window(|_, _| Host(50.));
        for w in [a, b] {
            w.update(cx, |_, w, _| w.refresh()).unwrap();
            cx.run_until_parked();
        }
        cx.update(|cx| {
            let left = |id| anchor_bounds_in(cx, id, "x").map(|b| b.left());
            assert_eq!(left(a.window_id()), Some(px(10.)));
            assert_eq!(left(b.window_id()), Some(px(50.)));
        });
    }
}
