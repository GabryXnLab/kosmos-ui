//! La scena dei campi di testo di Kosmos: il primo ha il fuoco all'apertura, ogni tocco lo passa al successivo.

use gpui_kit::base::Root;
use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div,
};
use kosmos::{Field, InputState, TextPurpose};
use kosmos_shell::LayerSurface;

struct Fields {
    /// Nell'ordine in cui prendono il fuoco.
    states: Vec<Entity<InputState>>,
    focused: usize,
}

pub fn open(cx: &mut App) {
    gpui_kit::init(cx);
    kosmos::install(kosmos::presets::athena(), true, cx);
    let opened = LayerSurface::sheet("prova-campi")
        .open(cx, |window, cx| {
            let view = cx.new(|cx| {
                let states: Vec<_> = (0..6)
                    .map(|index| cx.new(|cx| InputState::new(window, cx).masked(index == 0)))
                    .collect();
                states[0].update(cx, |state, cx| state.focus(window, cx));
                Fields { states, focused: 0 }
            });
            cx.new(|cx| Root::new(view, window, cx))
        })
        .expect("misure valide");
    opened.detach();
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let field = |index: usize| Field::new(&self.states[index]).full_width();
        div()
            .id("campi")
            .size_full()
            .flex()
            .flex_col()
            // Mascherato e basta: l'app non dice che è una password.
            .child(field(0))
            .child(field(1))
            .child(field(2).purpose(TextPurpose::Email))
            .child(field(3).purpose(TextPurpose::Pin))
            .child(field(4).sensitive(true))
            // In chiaro, ma con l'occhio: resta un segreto.
            .child(field(5).revealable())
            .on_click(cx.listener(|view, _, window, cx| {
                view.focused += 1;
                let next = view.states[view.focused].clone();
                next.update(cx, |state, cx| state.focus(window, cx));
            }))
    }
}
