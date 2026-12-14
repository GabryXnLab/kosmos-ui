use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{IconButton, IconSource};
use crate::labels::Labels;

type OnToggle = Box<dyn Fn(&mut Window, &mut App)>;

/// Interruttore chiaro/scuro: pulsante icona (sole nel tema chiaro, luna nello scuro) con il suggerimento dell'azione.
/// Lo stato del tema resta dell'app: `on_click` la avvisa e lei chiama `install` col tema opposto. Va bene in `AppShell::action`.
#[derive(IntoElement)]
pub struct ThemeToggle {
    dark: bool,
    on_click: Option<OnToggle>,
}

impl ThemeToggle {
    /// `dark`: il tema attuale è lo scuro.
    pub fn new(dark: bool) -> Self {
        Self { dark, on_click: None }
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ThemeToggle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let l = &Labels::get(cx).shell;
        let (name, tip) = if self.dark { ("moon", l.theme_to_light.clone()) } else { ("sun", l.theme_to_dark.clone()) };
        let b = IconButton::new("kosmos-theme-toggle", IconSource::lucide(name), tip);
        match self.on_click {
            Some(f) => b.on_click(move |_, w, cx| f(w, cx)), // componente: IconButton
            None => b,
        }
    }
}
