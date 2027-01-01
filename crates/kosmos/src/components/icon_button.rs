use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{IconSource, OnClick, icon, mix, tooltip};
use crate::Kosmos;
use crate::inspect::Role;

/// Bottone rotondo con la sola icona (a pillola o a raggio di controllo, secondo il tema). L'etichetta è obbligatoria:
/// è il nome accessibile e il suggerimento al passaggio (salvo `.tooltip` diverso).
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    name: IconSource,
    label: SharedString,
    active: bool,
    side: Option<Pixels>,
    tip: Option<SharedString>,
    shortcut: Option<SharedString>,
    disabled: bool,
    fill: bool,
    on_click: Option<OnClick>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, name: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), name: name.into(), label: label.into(), active: false, side: None, tip: None, shortcut: None, disabled: false, fill: false, on_click: None }
    }

    /// Lato proprio al posto di quello del tema (`None` = quello del tema), per l'icona dentro un campo: almeno `min_target`, anello dentro il bottone.
    pub fn side(mut self, side: Option<Pixels>) -> Self {
        self.side = side;
        self
    }

    /// Premuto/attivo (es. pannello aperto): fondo `press` e icona piena.
    pub fn active(mut self, a: bool) -> Self {
        self.active = a;
        self
    }

    /// Suggerimento diverso dall'etichetta (di norma non serve: l'etichetta è già il suggerimento).
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Scorciatoia mostrata in un `Kbd` nel suggerimento.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Il contrario di [`disabled`](Self::disabled): `.enabled(ok)` è `.disabled(!ok)`.
    pub fn enabled(self, e: bool) -> Self {
        self.disabled(!e)
    }

    /// Spento: attenuato, senza hover né clic.
    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Il bersaglio riempie lo spazio che il genitore gli dà (parti uguali fra fratelli, tutta l'altezza); cerchio e
    /// icona restano della loro misura, al centro. Per le barre di navigazione.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let radius = c.icon_button_radius.px(&s);
        // Con un lato proprio il bottone sta dentro un campo: bersaglio minimo e anello dentro, che non tocca il bordo.
        let side = self.side.map_or(s.control_h, |w| w.max(c.min_target));
        let (on, name) = (self.active, self.name);
        let tip = self.tip.unwrap_or_else(|| self.label.clone());
        let shortcut = self.shortcut;
        let mut control = Control::new(self.id, self.label, Role::Button);
        if self.side.is_some() {
            control = control.ring_inside(Pixels::ZERO);
        }
        let (fill, small) = (self.fill, self.side.is_some());
        if fill {
            // La pressione la mostra il cerchio, non un velo grande quanto il bersaglio.
            control = control.own_press();
        }
        control
            .disabled(self.disabled)
            .selected(on)
            .activate(self.on_click)
            .build(radius, window, cx, |lv, d| {
                let dim = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
                let rest = if on { p.press } else { transparent_black() };
                let level = if fill { lv.hover.max(lv.press) } else { lv.hover };
                let bg = mix(rest, p.hover, if on || lv.disabled { 0. } else { level });
                let bg = if on { dim(bg) } else { bg };
                let glyph = icon(name).size(if small { s.icon_sm } else { s.icon }).color(dim(if on { p.fg } else { p.fg2 }));
                let d = d.tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(tip, shortcut.as_deref()));
                if fill {
                    d.flex_1().min_w_0().h_full().flex().items_center().justify_center().child(div().flex().flex_none().items_center().justify_center().size(side).rounded(radius).bg(bg).child(glyph))
                } else {
                    d.flex_none().size(side).rounded(radius).bg(bg).child(glyph)
                }
            })
    }
}
