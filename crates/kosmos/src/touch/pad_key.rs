//! Tasto di un tastierino grande (calcolatrice, compositore numerico): riempie la cella che gli dà la griglia, con la
//! cifra grande al centro. Il colore dice la famiglia; niente vetro né ombre, un riquadro per tasto.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::components::interact::Control;
use crate::components::{FitText, IconSource, OnClick, icon};
use crate::inspect::Role;
use crate::tokens::TypeRole;
use crate::{Kosmos, tokens::Palette};

/// La famiglia del tasto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PadTone {
    /// Cifre: neutro, il più chiaro sul fondo.
    #[default]
    Plain,
    /// Funzioni (azzera, parentesi, cancella): neutro più marcato, inchiostro secondario.
    Muted,
    /// Operatori: velo dell'accento e inchiostro d'accento.
    Accent,
    /// L'azione principale: pieno.
    Filled,
}

impl PadTone {
    /// `(fondo, inchiostro)`.
    fn colors(self, p: &Palette) -> (Hsla, Hsla) {
        match self {
            PadTone::Plain => (p.surface, p.fg),
            PadTone::Muted => (p.raised, p.fg2),
            PadTone::Accent => (p.soft_of(p.accent, p.surface), p.accent),
            PadTone::Filled => (p.primary, p.on_primary),
        }
    }
}

/// Grande quanto il genitore, mai meno del bersaglio minimo. L'etichetta è anche il nome accessibile; con
/// [`icon`](Self::icon) si vede l'icona e l'etichetta resta solo il nome.
#[derive(IntoElement)]
pub struct PadKey {
    id: ElementId,
    label: SharedString,
    icon: Option<IconSource>,
    tone: PadTone,
    on_click: Option<OnClick>,
}

impl PadKey {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            tone: PadTone::Plain,
            on_click: None,
        }
    }

    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    pub fn tone(mut self, tone: PadTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for PadKey {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let (bg, ink) = self.tone.colors(&p);
        let pressed = p.press_of(bg, ink);
        let glyph = k.theme.type_scale.style(TypeRole::Hero).size;
        let radius = k.theme.shape.control_radius();
        let border = k.theme.controls.edge.color(&p);
        let min = k.theme.controls.min_target;
        let face = match self.icon {
            Some(name) => icon(name).size(glyph * 0.8).color(ink).into_any_element(),
            None => FitText::new(self.label.clone())
                .max(glyph)
                .color(ink)
                .centered()
                .into_any_element(),
        };
        Control::new(self.id, self.label, Role::Button)
            .own_press()
            .keep_focus()
            .activate(self.on_click)
            .build(radius, window, cx, move |lv, d| {
                d.size_full()
                    .min_w(min)
                    .min_h(min)
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(k.theme.space.s2)
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    // Pieno appena il dito tocca, senza sfumare: la risposta si vede al primo fotogramma utile.
                    .bg(if lv.press > 0. { pressed } else { bg })
                    .child(face)
            })
    }
}
