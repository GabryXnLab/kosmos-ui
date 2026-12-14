//! Collegamento di testo (P-11): ruolo `link` per l'accessibilità e l'ispettore, raggiungibile con Tab e attivato da
//! Invio o Spazio (nucleo `interact`), colore d'accento, sottolineato al passaggio e anello di focus da tastiera.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{OnClick, mix};
use crate::inspect::Role;
use crate::{Kosmos, TypeStyled};

/// `Link::new("guida", "Apri la guida").href("https://…")` apre l'indirizzo nel browser; `.on_click(..)` al posto
/// dell'indirizzo per una rotta interna. Il testo è nel corpo del contesto (`.small()` per le note).
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    on_click: Option<OnClick>,
    small: bool,
    disabled: bool,
}

impl Link {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), href: None, on_click: None, small: false, disabled: false }
    }

    /// Indirizzo aperto con `App::open_url` se non c'è `on_click`.
    pub fn href(mut self, url: impl Into<SharedString>) -> Self {
        self.href = Some(url.into());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// Ruolo `small` invece del corpo: note, didascalie.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, ts) = (*k.palette(), k.theme.type_scale);
        let action: Option<OnClick> = match (self.on_click, self.href) {
            (Some(f), _) => Some(f),
            (None, Some(url)) => Some(Box::new(move |_, _, cx: &mut App| cx.open_url(&url))),
            (None, None) => None,
        };
        let (label, small) = (self.label.clone(), self.small);
        Control::new(self.id, self.label, Role::Link).own_press().disabled(self.disabled).activate(action).build(k.theme.shape.r_xs, window, cx, move |lv, d| {
            let color = if lv.disabled { p.fg3 } else { mix(p.accent, p.fg, lv.press * 0.5) };
            d.flex_none()
                .justify_start()
                .type_style(if small { ts.small } else { ts.body }, None)
                .text_color(color)
                .when(lv.hover > 0.5 || lv.focus, |d| d.underline())
                .child(label)
        })
    }
}
