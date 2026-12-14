//! `KeyboardDock`: la `SymbolKeyboard` collegata al campo che l'utente sta usando. Il campo lo sceglie l'opt-in
//! (`.math_keyboard(true)` su `Field`, `TextArea`, `Composer`, `ParamInspector`): il dock scrive nell'ultimo campo con
//! opt-in che ha avuto il focus e resta aperto cambiando campo. Aperto/chiuso è dello stato dell'app.

mod target;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{IconButton, IconName, KeyAction, KeyTab, SymbolKeyboard};
use crate::{Kosmos, Labels};

pub use target::{apply_to_keyboard_target, has_keyboard_target, is_keyboard_target, is_keyboard_target_area, is_keyboard_target_math, set_keyboard_target, set_keyboard_target_area, set_keyboard_target_math};

type OnEvent = Rc<dyn Fn(&mut Window, &mut App)>;
type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Tastiera a schede in un contenitore in basso. Dentro `CanvasWorkspace::dock` usa `.bare()`: il dock flottante ha già
/// il suo bordo e la sua ombra.
#[derive(IntoElement)]
pub struct KeyboardDock {
    id: SharedString,
    tabs: Vec<KeyTab>,
    selected: usize,
    submit: bool,
    bare: bool,
    on_select: Option<OnSelect>,
    on_close: Option<OnEvent>,
    on_submit: Option<OnEvent>,
}

impl KeyboardDock {
    pub fn new(id: impl Into<SharedString>, tabs: impl IntoIterator<Item = KeyTab>, selected: usize) -> Self {
        Self { id: id.into(), tabs: tabs.into_iter().collect(), selected, submit: false, bare: false, on_select: None, on_close: None, on_submit: None }
    }

    /// Senza contenitore proprio (bordo superiore, sfondo, margini): per `CanvasWorkspace::dock`.
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// La scheda attiva la tiene l'app, come per `SymbolKeyboard`.
    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Chiusura del dock (il tasto «chiudi» della tastiera): l'app mette `open = false`.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// Mostra il tasto primario «Invio» e lo collega a `f` (invio del campo).
    pub fn on_submit(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.submit = true;
        self.on_submit = Some(Rc::new(f));
        self
    }

    /// Il tasto che apre e chiude il dock, da mettere accanto al campo. Non ruba il focus al campo.
    pub fn toggle(id: impl Into<ElementId>, open: bool, cx: &App) -> IconButton {
        let l = &Labels::get(cx).keyboard;
        IconButton::new(id, IconName::Keyboard, if open { l.hide.clone() } else { l.show.clone() }).active(open)
    }
}

impl RenderOnce for KeyboardDock {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let (on_close, on_submit) = (self.on_close, self.on_submit);
        let mut keyboard = SymbolKeyboard::new(self.id, self.tabs, self.selected).submit(self.submit).on_key(move |a, w, cx| match a {
            KeyAction::Close => on_close.iter().for_each(|f| f(w, cx)),
            KeyAction::Submit => on_submit.iter().for_each(|f| f(w, cx)),
            a => {
                apply_to_keyboard_target(a, w, cx);
            }
        });
        if let Some(f) = self.on_select {
            keyboard = keyboard.on_select(move |i, w, cx| f(i, w, cx));
        }
        div().w_full().when(!self.bare, |d| d.flex_none().px(sp.s4).pt(sp.s2).pb(sp.s3).bg(p.surface).border_t_1().border_color(p.line)).child(keyboard)
    }
}
