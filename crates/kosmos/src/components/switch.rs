use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::{Control, Levels};
use super::{OnClick, eased_level, mix};
use crate::{Easing, Kosmos};
use crate::inspect::Role;

/// Interruttore (alto `Controls::switch_h`, largo `switch_h + s3_5`, pollice `switch_h − 2·bar`): acceso = `primary`, spento = `press`.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    on: bool,
    label: SharedString,
    enabled: bool,
    on_click: Option<OnClick>,
}

impl Switch {
    /// `label` è il nome accessibile dell'interruttore (lo legge l'ispettore e un lettore di schermo), non disegnato:
    /// obbligatorio (P-20), di solito il testo della riga che lo contiene.
    pub fn new(id: impl Into<ElementId>, on: bool, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), on, label: label.into(), enabled: true, on_click: None }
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

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let (w, knob) = (c.switch_h + k.theme.space.s3_5, c.switch_h - s.bar * 2.);
        // Il pollice sta centrato in verticale: lo stesso margine fra pollice e bordo della pista ai lati.
        let inset = (c.switch_h - knob) / 2.;
        let on = self.on;
        // Posizione del pollice 0-1 che segue `on` in `fast` (interrompibile; con movimento ridotto salta alla meta).
        let pos = eased_level(&self.id, "thumb", if on { 1. } else { 0. }, k.theme.motion.fast, Easing::EaseOut, window, cx);
        let (on_set, off_set) = ((p.primary, p.on_primary, p.hover_of(p.primary, p.surface)), (p.press, p.fg2, p.hover_of(p.press, p.surface)));
        let (track, thumb, hover) = (mix(off_set.0, on_set.0, pos), mix(off_set.1, on_set.1, pos), mix(off_set.2, on_set.2, pos));
        let travel = w - knob - inset * 2. - s.hairline;
        let off = |lv: Levels, c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
        Control::new(self.id, self.label, Role::Switch)
            .disabled(!self.enabled)
            .checked(on)
            .activate(self.on_click)
            .build(if c.for_finger() { c.min_target / 2. } else { c.switch_h / 2. }, window, cx, |lv, d| {
                // La pista sta in un figlio: da dito il controllo è più grande di lei senza gonfiarla.
                let track = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    // Il `Button` di base centra: a pos 0 il pollice deve stare all'inizio della pista.
                    .justify_start()
                    .w(w)
                    .h(c.switch_h)
                    .px(inset)
                    .rounded_full()
                    .bg(off(lv, mix(track, hover, lv.hover)))
                    // Il bordo c'è sempre (trasparente da acceso): il pollice si sposta col margine e il bordo non lo scatta.
                    .border_1()
                    .border_color(if on { gpui_kit::transparent_black() } else { off(lv, p.line_strong) })
                    .child(div().size(knob).ml(travel * pos).rounded_full().bg(off(lv, thumb)));
                d.flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .when(c.for_finger(), |d| d.min_w(c.min_target).min_h(c.min_target))
                    .child(track)
            })
    }
}
