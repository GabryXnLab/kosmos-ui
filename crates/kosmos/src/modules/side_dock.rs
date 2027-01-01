//! Dock destro del guscio (`AppShell::side_dock`): colonna a larghezza trascinabile per un pannello come l'assistente.
//! Lo stato aperto/chiuso e la larghezza persistita sono dell'app; qui il trascinamento, i limiti e il comando di scorciatoia.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::three_pane_resize::{ResizeState, Side, handle, measure};
use crate::Kosmos;

/// Larghezza di partenza del dock in px.
pub const SIDE_DOCK_W: f32 = 344.;
/// Limiti del trascinamento in px.
pub const SIDE_DOCK_MIN: f32 = 280.;
pub const SIDE_DOCK_MAX: f32 = 640.;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type OnResize = Rc<dyn Fn(f32, &mut Window, &mut App)>;

actions!(kosmos_side_dock, [
    /// Apre o chiude il dock destro: l'app ascolta con [`on_toggle_side_dock`] e cambia il suo stato.
    ToggleSideDock
]);

/// Lega `keystroke` (es. `"ctrl-j"`) a [`ToggleSideDock`], opzionalmente dentro un contesto dei tasti. La scorciatoia la sceglie l'app.
pub fn bind_side_dock_key(keystroke: &'static str, context: Option<&str>, cx: &mut App) {
    cx.bind_keys([KeyBinding::new(keystroke, ToggleSideDock, context)]);
}

/// Gestore dell'app per [`ToggleSideDock`] (rimandato come la palette: l'azione arriva durante l'aggiornamento della finestra).
pub fn on_toggle_side_dock(cx: &mut App, f: impl Fn(&mut Window, &mut App) + 'static) {
    let f: Handler = Rc::new(f);
    cx.on_action(move |_: &ToggleSideDock, cx| {
        let Some(win) = cx.active_window().or_else(|| cx.windows().first().copied()) else { return };
        let f = f.clone();
        cx.defer(move |cx| {
            win.update(cx, |_, window, cx| f(window, cx)).ok();
        });
    });
}

/// Larghezza entro i limiti; se `min > max` vince `min`.
pub fn clamp_dock_width(w: f32, min: f32, max: f32) -> f32 {
    w.min(max).max(min)
}

/// Dock destro: contenuto a destra del guscio con maniglia di trascinamento sul bordo sinistro. `open(false)` non disegna
/// nulla. La larghezza data da [`SideDock::width`] è quella salvata dall'app; durante il trascinamento vale quella
/// dell'utente e, al rilascio, [`SideDock::on_resize`] riceve il valore da salvare.
#[derive(IntoElement)]
pub struct SideDock {
    id: ElementId,
    open: bool,
    width: f32,
    min: f32,
    max: f32,
    content: Option<AnyElement>,
    on_resize: Option<OnResize>,
}

impl SideDock {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), open: true, width: SIDE_DOCK_W, min: SIDE_DOCK_MIN, max: SIDE_DOCK_MAX, content: None, on_resize: None }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Larghezza in px salvata dall'app (default [`SIDE_DOCK_W`]).
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    /// Limiti del trascinamento in px (default [`SIDE_DOCK_MIN`], [`SIDE_DOCK_MAX`]).
    pub fn limits(mut self, min: f32, max: f32) -> Self {
        (self.min, self.max) = (min, max);
        self
    }

    /// Al rilascio della maniglia: la larghezza in px da salvare.
    pub fn on_resize(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(f));
        self
    }

    pub fn content(mut self, c: impl IntoElement) -> Self {
        self.content = Some(c.into_any_element());
        self
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// Larghezza effettiva ora: quella trascinata, se c'è, altrimenti la salvata, entro i limiti.
    pub(crate) fn current_width(&self, window: &mut Window, cx: &mut App) -> Pixels {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ResizeState::default());
        let dragged = state.read(cx).right;
        px(clamp_dock_width(dragged.unwrap_or(self.width), self.min, self.max))
    }
}

impl RenderOnce for SideDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let w = self.current_width(window, cx);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ResizeState::default());
        let (min, max) = (self.min, self.max);
        let fit = move |_: Side, raw: f32, _: f32| clamp_dock_width(raw, min, max);
        let on_end = self.on_resize.clone().map(|f| {
            Rc::new(move |_: Option<f32>, right: Option<f32>, window: &mut Window, cx: &mut App| {
                if let Some(w) = right {
                    f(w, window, cx);
                }
            }) as super::three_pane_resize::OnResizeEnd
        });
        let no_hover = crate::components::hover_off(window);
        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .w(w)
            .h_full()
            .min_h_0()
            .bg(p.bg)
            .border_l_1()
            .border_color(p.line)
            .when(!s.card_shadow, |d| d.border_color(p.line))
            .child(measure(&state))
            .child(handle(&self.id, Side::Right, &state, fit, on_end, no_hover, cx))
            .child(div().flex_1().min_w_0().h_full().overflow_hidden().children(self.content))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::clamp_dock_width;

    #[test]
    fn width_stays_within_limits() {
        assert_eq!(clamp_dock_width(100., 280., 640.), 280.);
        assert_eq!(clamp_dock_width(900., 280., 640.), 640.);
        assert_eq!(clamp_dock_width(400., 280., 640.), 400.);
    }
}
