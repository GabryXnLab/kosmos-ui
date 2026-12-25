use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconName, OnClick, icon, mix};
use crate::Kosmos;
use crate::inspect::Role;

/// Casella con etichetta: spuntata = `primary` con segno, vuota = bordo `line_strong`. Lo stato lo possiede la vista
/// (`on_click` lo inverte, come `Switch`); tutta la riga, etichetta compresa, è cliccabile.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    mixed: bool,
    label: SharedString,
    show_label: bool,
    enabled: bool,
    on_click: Option<OnClick>,
}

impl Checkbox {
    /// `label` è il testo accanto alla casella e il suo nome accessibile: obbligatorio (P-20).
    pub fn new(id: impl Into<ElementId>, checked: bool, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), checked, mixed: false, label: label.into(), show_label: true, enabled: true, on_click: None }
    }

    /// Stato misto (alcuni sì, altri no): fondo pieno con un trattino, come la casella «tutti» di una lista.
    /// Vale solo se la casella non è spuntata.
    pub fn mixed(mut self, m: bool) -> Self {
        self.mixed = m;
        self
    }

    /// L'etichetta resta solo nome accessibile, non disegnata: per una casella il cui testo sta fuori (intestazione di lista).
    pub fn hide_label(mut self) -> Self {
        self.show_label = false;
        self
    }

    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let filled = self.checked || self.mixed;
        let (checked, label) = (self.checked, self.show_label.then(|| self.label.clone()));
        let radius = s.r_xs.max(sp.s1);
        // La pressione sta sul riquadro, non su tutta la riga con l'etichetta.
        Control::new(self.id, self.label, Role::Checkbox)
            .own_press()
            .disabled(!self.enabled)
            .checked(checked)
            .activate(self.on_click)
            .build(radius, window, cx, |lv, d| {
                let off = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
                // Il velo della pressione del nucleo, steso sul solo riquadro (colore opaco equivalente).
                let veil = |c: Hsla| mix(c, p.fg, p.press_veil(lv.press).a);
                let (fill, edge) = if filled {
                    (veil(mix(p.primary, p.hover_of(p.primary, p.surface), lv.hover)), transparent_black())
                } else {
                    (veil(mix(p.raised, p.hover, lv.hover)), p.line_strong)
                };
                let (fill, edge) = (off(fill), off(edge));
                d.flex()
                    .flex_none()
                    .items_center()
                    .gap(sp.s2_5)
                    .when(c.for_finger(), |d| d.min_w(c.min_target).min_h(c.min_target).justify_center())
                    .type_style(k.theme.type_scale.body, None)
                    .text_color(off(p.fg))
                    .child(glyph(&k, filled, checked, fill, edge, off(p.on_primary)))
                    .children(label.map(crate::inspect::text))
            })
    }
}

/// La casella disegnata (riquadro e segno), senza interazione: la usa anche la riga di `CheckList`, che è lei il controllo.
pub(super) fn glyph(k: &Kosmos, filled: bool, checked: bool, fill: Hsla, edge: Hsla, mark: Hsla) -> Div {
    let size = k.theme.shape.icon + k.theme.space.s0_5;
    let radius = k.theme.shape.r_xs.max(k.theme.space.s1);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(size)
        .rounded(radius)
        .border_1()
        .border_color(edge)
        .bg(fill)
        .when(filled, |d| d.child(icon(if checked { IconName::Check } else { IconName::Minus }).size(size * 0.7).color(mark)))
}
