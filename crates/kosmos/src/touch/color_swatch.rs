//! Pallino di colore da scegliere (l'accento): uno del gruppo è acceso, con anello d'accento e spunta.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::MIN_TARGET;
use crate::Kosmos;
use crate::components::interact::Control;
use crate::components::{IconName, OnClick, icon};
use crate::inspect::Role;
use crate::tokens::contrast;
use crate::tokens::pick::{SWATCH_CHECK, SWATCH_DOT, SWATCH_EDGE, SWATCH_GAP, SWATCH_RING};

/// Cerchio pieno del colore dato su un bersaglio da dito. Il nome del colore è obbligatorio: è tutto ciò che si
/// annuncia. In un `interact::FocusGroup` le frecce passano da un pallino all'altro.
#[derive(IntoElement)]
pub struct ColorSwatch {
    id: ElementId,
    color: Hsla,
    name: SharedString,
    selected: bool,
    disabled: bool,
    on_press: Option<OnClick>,
}

impl ColorSwatch {
    pub fn new(id: impl Into<ElementId>, color: Hsla, name: impl Into<SharedString>) -> Self {
        Self { id: id.into(), color, name: name.into(), selected: false, disabled: false, on_press: None }
    }

    /// Lo stato lo tiene l'app.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tocco, clic, Invio o Spazio.
    pub fn on_press(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ColorSwatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let (color, on) = (self.color, self.selected);
        let radius = MIN_TARGET / 2.;
        // La spunta sta sul colore scelto, non sul tema: si prende fra testo e fondo quello che si legge di più.
        let mark = if contrast(p.fg, color) >= contrast(p.bg, color) { p.fg } else { p.bg };
        let ring = SWATCH_DOT + (SWATCH_GAP + SWATCH_RING) * 2.;
        Control::new(self.id, self.name, Role::Radio)
            .roving()
            .disabled(self.disabled)
            .selected(on)
            .checked(on)
            .activate(self.on_press)
            .build(radius, window, cx, move |lv, d| {
                d.relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(MIN_TARGET)
                    .rounded(radius)
                    .when(lv.disabled, |d| d.opacity(p.state.disabled))
                    .when(on, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top((MIN_TARGET - ring) / 2.)
                                .left((MIN_TARGET - ring) / 2.)
                                .size(ring)
                                .rounded_full()
                                .border(SWATCH_RING)
                                .border_color(p.accent),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(SWATCH_DOT)
                            .rounded_full()
                            .bg(color)
                            .border(SWATCH_EDGE)
                            .border_color(p.line_strong)
                            .when(on, |d| d.child(icon(IconName::Check).size(SWATCH_CHECK).color(mark))),
                    )
            })
    }
}
