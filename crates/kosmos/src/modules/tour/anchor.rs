//! Ancore del tour: l'app marca gli elementi bersaglio, che registrano i propri limiti di finestra in `prepaint`.

use std::collections::HashMap;

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Default)]
struct Anchors(HashMap<SharedString, Bounds<Pixels>>);

impl Global for Anchors {}

/// Limiti, nell'ultimo fotogramma, dell'elemento marcato `key`; `None` se non è mai stato disegnato.
pub fn anchor_bounds(cx: &App, key: &str) -> Option<Bounds<Pixels>> {
    cx.try_global::<Anchors>().and_then(|a| a.0.get(key).copied())
}

/// Segnaposto che registra i limiti del suo genitore sotto `key`: da mettere come figlio di un elemento `relative()`.
/// Non disegna e non prende il mouse. Se i limiti cambiano chiede un nuovo fotogramma, così il tour li segue.
pub fn tour_anchor_probe(key: impl Into<SharedString>) -> impl IntoElement {
    let key: SharedString = key.into();
    canvas(
        move |bounds, window, cx| {
            let anchors = cx.default_global::<Anchors>();
            if anchors.0.insert(key.clone(), bounds) != Some(bounds) {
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
