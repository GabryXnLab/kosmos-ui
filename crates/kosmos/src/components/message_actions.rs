use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{IconButton, IconSource, OnClick};
use crate::Kosmos;

/// Un bottone-icona della barra di un messaggio (copia, pollice, rigenera…): `active` lo mostra premuto, per i toggle.
pub struct MessageAction {
    id: ElementId,
    icon: IconSource,
    label: SharedString,
    tip: Option<SharedString>,
    active: bool,
    on_click: Option<OnClick>,
}

impl MessageAction {
    /// `label`: nome accessibile e suggerimento (come [`IconButton::new`]).
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon: icon.into(), label: label.into(), tip: None, active: false, on_click: None }
    }

    /// Suggerimento diverso dall'etichetta.
    pub fn tooltip(mut self, t: impl Into<SharedString>) -> Self {
        self.tip = Some(t.into());
        self
    }

    /// Stato di un toggle (pollice dato, nota salvata): lo possiede la vista.
    pub fn active(mut self, a: bool) -> Self {
        self.active = a;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Barra azioni sotto un messaggio: filetto in alto, elementi iniziali liberi (di norma `Button`: ogni `lead` si aggiunge
/// e la riga va a capo se non stanno; un `lead` unico che contiene più bottoni non può essere spezzato), i bottoni-icona e, a destra, un elemento finale libero (testo `fg3`, es. «ieri»).
#[derive(IntoElement)]
pub struct MessageActions {
    lead: Vec<AnyElement>,
    actions: Vec<MessageAction>,
    trail: Option<AnyElement>,
    divider: bool,
}

impl MessageActions {
    pub fn new() -> Self {
        Self { lead: Vec::new(), actions: Vec::new(), trail: None, divider: true }
    }

    pub fn lead(mut self, el: impl IntoElement) -> Self {
        self.lead.push(el.into_any_element());
        self
    }

    pub fn action(mut self, a: MessageAction) -> Self {
        self.actions.push(a);
        self
    }

    pub fn trail(mut self, el: impl IntoElement) -> Self {
        self.trail = Some(el.into_any_element());
        self
    }

    /// Filetto in alto (default sì).
    pub fn divider(mut self, d: bool) -> Self {
        self.divider = d;
        self
    }
}

impl Default for MessageActions {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for MessageActions {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let sp = k.theme.space;
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(sp.s0_5)
            .pt(sp.s3)
            .when(self.divider, |d| d.border_t_1().border_color(p.line))
            .children(self.lead)
            .children(self.actions.into_iter().map(|a| {
                let mut b = IconButton::new(a.id, a.icon, a.label).active(a.active);
                if let Some(t) = a.tip {
                    b = b.tooltip(t); // componente: IconButton
                }
                if let Some(f) = a.on_click {
                    b = b.on_click(f); // componente: IconButton
                }
                b
            }))
            .when_some(self.trail, |d, t| d.child(div().flex_1().min_w_0().flex().justify_end().text_color(p.fg3).child(t)))
    }
}

#[cfg(test)]
mod tests {
    use super::{MessageAction, MessageActions};
    use crate::IconName;

    #[test]
    fn actions_keep_order_and_toggle_state() {
        let m = MessageActions::new().action(MessageAction::new("copy", IconName::Copy, "copia")).action(MessageAction::new("up", IconName::ThumbsUp, "utile").active(true));
        assert_eq!(m.actions.len(), 2);
        assert!(!m.actions[0].active && m.actions[1].active);
        assert!(m.divider);
    }
}
