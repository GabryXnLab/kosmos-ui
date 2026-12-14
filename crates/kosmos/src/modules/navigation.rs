//! Comandi di navigazione: azioni `Back`/`Forward` (Alt+←/→ e tasti 4/5 del mouse, questi ultimi gestiti dal
//! guscio) e il gestore dell'app. `AppShell` e i tasti dispatchano l'azione; l'app la ascolta una volta con
//! [`on_navigate`] e muove la sua [`NavHistory`](super::NavHistory).

use std::rc::Rc;

use gpui_kit::*;

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

actions!(kosmos_navigation, [
    /// Alt+← o tasto «indietro» del mouse.
    Back,
    /// Alt+→ o tasto «avanti» del mouse.
    Forward
]);

/// Registra `alt-left`, `alt-right`. Da chiamare una volta, dopo `install` (come `overlays::bind_keys`).
pub fn bind_keys(cx: &mut App) {
    bind_keys_in(None, cx);
}

/// Come [`bind_keys`] ma legati a un contesto dei tasti (`Some("Workspace")`): se l'app ha già `alt-left`/`alt-right`
/// altrove, i tasti valgono solo dentro quell'elemento.
pub fn bind_keys_in(context: Option<&str>, cx: &mut App) {
    cx.bind_keys([KeyBinding::new("alt-left", Back, context), KeyBinding::new("alt-right", Forward, context)]);
}

/// Gestori dell'app per `Back` e `Forward`. Chi ascolta decide se si può (`NavHistory::back` è `None` al capolinea).
pub fn on_navigate(
    cx: &mut App,
    on_back: impl Fn(&mut Window, &mut App) + 'static,
    on_forward: impl Fn(&mut Window, &mut App) + 'static,
) {
    // Come la palette: l'azione arriva durante l'aggiornamento della finestra, quindi si rimanda.
    fn run(cx: &mut App, f: Handler) {
        let Some(win) = cx.active_window().or_else(|| cx.windows().first().copied()) else { return };
        cx.defer(move |cx| {
            win.update(cx, |_, window, cx| f(window, cx)).ok();
        });
    }
    let (b, f): (Handler, Handler) = (Rc::new(on_back), Rc::new(on_forward));
    cx.on_action(move |_: &Back, cx| run(cx, b.clone()));
    cx.on_action(move |_: &Forward, cx| run(cx, f.clone()));
}
