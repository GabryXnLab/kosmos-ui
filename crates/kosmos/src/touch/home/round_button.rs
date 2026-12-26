//! Pulsante tondo di vetro: un'icona sola con nome accessibile, anche a due stati (torcia, silenzioso).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::GlassSurface;
use crate::Kosmos;
use crate::components::interact::Control;
use crate::components::{IconSource, OnClick, icon};
use crate::inspect::Role;
use crate::tokens::glass::Glass;
use crate::tokens::round::{ROUND, ROUND_GLYPH};

/// Cerchio di vetro con il glifo al centro; il bersaglio è l'intero cerchio. Il nome è obbligatorio: è ciò che si
/// annuncia al posto dell'icona.
#[derive(IntoElement)]
pub struct RoundButton {
    id: ElementId,
    icon: IconSource,
    name: SharedString,
    active: Option<bool>,
    disabled: bool,
    on_press: Option<OnClick>,
}

impl RoundButton {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, name: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon: icon.into(), name: name.into(), active: None, disabled: false, on_press: None }
    }

    /// Fa del pulsante un interruttore: acceso si riempie dell'accento. Lo stato lo tiene l'app.
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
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

impl RenderOnce for RoundButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let on = self.active == Some(true);
        let radius = ROUND / 2.;
        let glass = GlassSurface::new(ElementId::NamedChild(self.id.clone().into(), "glass".into()))
            .kind(Glass::Pill)
            .size(ROUND)
            .flex()
            .items_center()
            .justify_center()
            // Il pieno sta dentro il vetro: l'ombra della superficie resta.
            .when(on, |g| g.child(div().absolute().top_0().left_0().size_full().rounded(radius).bg(p.accent)))
            .child(icon(self.icon).size(ROUND_GLYPH).color(if on { p.on_accent } else { p.fg }));
        let role = if self.active.is_some() { Role::Toggle } else { Role::Button };
        let mut control = Control::new(self.id, self.name, role).disabled(self.disabled).selected(on).activate(self.on_press);
        if self.active.is_some() {
            control = control.checked(on);
        }
        let active = self.active;
        control.build(radius, window, cx, move |lv, d| {
            d.flex_none()
                .size(ROUND)
                .rounded(radius)
                .when_some(active, |d, on| d.aria_toggled(if on { Toggled::True } else { Toggled::False }))
                .when(lv.disabled, |d| d.opacity(p.state.disabled))
                .child(glass)
        })
    }
}
