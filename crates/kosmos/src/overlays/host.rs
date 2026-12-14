use std::collections::HashMap;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fullscreen::FullscreenState;
use super::palette::CommandPalette;
use super::presence;
use super::toast::ToastItem;

/// Un host per finestra: `toast()` e `open_palette()` lo ritrovano da qui.
#[derive(Default)]
struct Hosts(HashMap<WindowId, WeakEntity<OverlayRoot>>);

impl Global for Hosts {}

/// Vista radice del contenuto: disegna l'app e sopra, in pila, toast e palette.
pub struct OverlayRoot {
    view: AnyView,
    pub(super) toasts: Vec<ToastItem>,
    pub(super) next_toast: u64,
    pub(super) palette: Option<Entity<CommandPalette>>,
    /// La palette appena chiusa, montata finché dura l'uscita.
    pub(super) palette_leaving: Option<Entity<CommandPalette>>,
    pub(super) fullscreen: Option<FullscreenState>,
    pub(super) fullscreen_seq: u64,
    pub(super) sheet: Option<super::sheet::SheetState>,
    pub(super) sheet_seq: u64,
    pub(super) restore_focus: Option<WeakFocusHandle>,
    pub(super) focus: FocusHandle,
}

/// Avvolge la vista dell'app. Da usare come contenuto di `open_window`, una volta per finestra.
pub fn root(view: impl Into<AnyView>, window: &mut Window, cx: &mut App) -> Entity<OverlayRoot> {
    let host = cx.new(|cx| OverlayRoot { view: view.into(), toasts: Vec::new(), next_toast: 0, palette: None, palette_leaving: None, fullscreen: None, fullscreen_seq: 0, sheet: None, sheet_seq: 0, restore_focus: None, focus: cx.focus_handle() });
    let id = window.window_handle().window_id();
    cx.default_global::<Hosts>().0.insert(id, host.downgrade());
    host
}

/// Esegue `f` sull'host della finestra; senza `root()` non fa nulla (e lo dice).
pub(super) fn with_host(window: &mut Window, cx: &mut App, f: impl FnOnce(&mut OverlayRoot, &mut Window, &mut Context<OverlayRoot>)) {
    let id = window.window_handle().window_id();
    let host = cx.try_global::<Hosts>().and_then(|h| h.0.get(&id)).and_then(|w| w.upgrade());
    match host {
        Some(host) => host.update(cx, |h, cx| f(h, window, cx)),
        None => eprintln!("[kosmos::overlays] finestra senza overlays::root(): overlay ignorato"),
    }
}

impl OverlayRoot {
    pub(super) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(closed) = self.palette.take() {
            self.palette_leaving = Some(closed);
            // Senza un fuoco da ripristinare resterebbe quello dell'`Input` distrutto: la finestra torna al fuoco.
            match self.restore_focus.take().and_then(|h| h.upgrade()) {
                Some(h) => window.focus(&h, cx),
                None => window.focus(&self.focus, cx),
            }
            cx.notify();
        }
    }
}

impl OverlayRoot {
    fn palette_layer(&mut self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let (entity, present) = match (&self.palette, &self.palette_leaving) {
            (Some(p), _) => (p.clone(), true),
            (None, Some(p)) => (p.clone(), false),
            _ => return None,
        };
        let Some(t) = presence::sample("kosmos-palette", present, window, cx) else {
            self.palette_leaving = None;
            return None;
        };
        Some(div().absolute().inset_0().opacity(t).child(entity).into_any_element())
    }
}

impl Render for OverlayRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette_layer(window, cx);
        let toasts = self.toast_layer(window, cx);
        let fullscreen = self.fullscreen_layer(window, cx);
        let sheet = self.sheet_layer(window, cx);
        div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .child(self.view.clone())
            .children(fullscreen)
            .children(sheet)
            .children(palette)
            .child(toasts)
    }
}
