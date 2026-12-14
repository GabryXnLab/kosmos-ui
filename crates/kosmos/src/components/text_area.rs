use gpui_kit::component::input::Textarea;
pub use gpui_kit::component::input::TextareaState;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::Kosmos;
use super::set_keyboard_target_area;
use crate::inspect::{Inspect, Probe, Role};

/// Campo di testo multilinea con altezza, raggio e bordo del tema, sopra il `Textarea` di gpui-component (come `Field` per
/// una riga). Lo stato lo possiede la vista: `cx.new(|cx| TextareaState::new(window, cx).placeholder("..").default_value(".."))`.
#[derive(IntoElement)]
pub struct TextArea {
    state: Entity<TextareaState>,
    height: Option<Pixels>,
    fill: bool,
    invalid: bool,
    mono: bool,
    grow: bool,
    label: Option<SharedString>,
    keyboard: bool,
}

impl TextArea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self { state: state.clone(), height: None, fill: false, invalid: false, mono: false, grow: false, label: None, keyboard: false }
    }

    /// Altezza del campo; default quattro righe di controllo. Oltre, il testo scorre dentro il campo.
    pub fn height(mut self, h: Pixels) -> Self {
        self.height = Some(h);
        self
    }

    /// Prende l'altezza del contenitore (che deve averne una definita, es. `flex_1` con `min_h`) invece di quella fissa.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// Nome accessibile (non visibile); dentro un `LabeledField` non serve.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// Testo in mono (formule, codice).
    pub fn mono(mut self, m: bool) -> Self {
        self.mono = m;
        self
    }

    /// Cresce con le righe, senza altezza propria: il tetto lo dà lo stato (`TextareaState::auto_grow(min, max)`).
    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }

    /// Opt-in alla tastiera a schermo (`KeyboardDock`): con il focus il campo diventa il bersaglio dei tasti.
    pub fn math_keyboard(mut self, on: bool) -> Self {
        self.keyboard = on;
        self
    }

    /// Contenuto non valido: bordo `err`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl RenderOnce for TextArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.keyboard && self.state.read(cx).focus_handle(cx).contains_focused(window, cx) {
            set_keyboard_target_area(&self.state, window, cx);
        }
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let base = div().w_full();
        let base = match (self.grow, self.fill) {
            (true, _) => base,
            (false, true) => base.h_full(),
            (false, false) => base.h(self.height.unwrap_or(s.control_h * 3.)),
        };
        let input = Textarea::new(&self.state).appearance(false).bordered(false);
        base
            .px(sp.s3)
            .py(sp.s2)
            .rounded(s.r_md)
            .bg(c.inset_bg.color(&p))
            .when(self.mono, |d| d.font_family(k.theme.fonts.mono))
            .border_1()
            .border_color(if self.invalid { p.err } else { p.line_strong })
            .probe(|| Probe::new(Role::TextInput).label(self.label.clone().unwrap_or_default()).text(self.state.read(cx).value()).interactive(true).focusable(true))
            .type_style(k.theme.type_scale.body, None)
            .text_color(p.fg)
            .child(if self.grow { input } else { input.h_full() })
    }
}
