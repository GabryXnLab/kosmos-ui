//! Strato a tutta finestra: una vista dell'app che copre il contenuto (guscio compreso) e sta sotto toast,
//! palette e dialoghi, quindi un dialogo aperto da lì compare sopra.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::host::{OverlayRoot, with_host};
use crate::Kosmos;

type CloseRequest = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// Contenuto di uno strato a tutto schermo e il suo gestore della richiesta di chiusura.
pub struct Fullscreen {
    view: AnyView,
    on_close_request: Option<CloseRequest>,
}

impl Fullscreen {
    pub fn new(view: impl Into<AnyView>) -> Self {
        Self { view: view.into(), on_close_request: None }
    }

    /// Richiamato quando l'utente chiede di chiudere (Esc, o [`request_close_fullscreen`]); `true` chiude, `false`
    /// rifiuta (es. per chiedere conferma e poi chiamare [`close_fullscreen`]). Senza gestore si chiude sempre.
    pub fn on_close_request(mut self, f: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.on_close_request = Some(Rc::new(f));
        self
    }
}

pub(super) struct FullscreenState {
    view: AnyView,
    on_close_request: Option<CloseRequest>,
    focus: FocusHandle,
    restore_focus: Option<WeakFocusHandle>,
    /// Numero progressivo dell'apertura: distingue le animazioni e fa ignorare i timer di uscita superati.
    seq: u64,
    closing: bool,
}

/// Apre lo strato nella finestra (serve `overlays::root`). Uno solo alla volta: se ce n'è già uno aperto la
/// chiamata è ignorata (uno strato già in uscita viene invece sostituito).
/// Il focus va allo strato (il contenuto sposta il proprio dove serve) e alla chiusura torna a ciò che lo aveva prima. Esc chiede la chiusura, salvo che il contenuto fermi l'evento prima.
pub fn open_fullscreen(window: &mut Window, cx: &mut App, content: Fullscreen) {
    with_host(window, cx, |host, window, cx| {
        if host.fullscreen.as_ref().is_some_and(|f| !f.closing) {
            return;
        }
        host.fullscreen_seq += 1;
        let focus = cx.focus_handle();
        let restore_focus = window.focused(cx).map(|h| h.downgrade());
        window.focus(&focus, cx);
        host.fullscreen = Some(FullscreenState {
            view: content.view,
            on_close_request: content.on_close_request,
            focus,
            restore_focus,
            seq: host.fullscreen_seq,
            closing: false,
        });
        cx.notify();
    });
}

/// Chiude lo strato da codice, senza passare dal gestore della richiesta di chiusura.
pub fn close_fullscreen(window: &mut Window, cx: &mut App) {
    with_host(window, cx, |host, window, cx| host.close_fullscreen(window, cx));
}

/// Come Esc: interroga `on_close_request` e chiude solo se acconsente. Per il pulsante di chiusura del contenuto.
pub fn request_close_fullscreen(window: &mut Window, cx: &mut App) {
    let mut handler = None;
    with_host(window, cx, |host, _, _| {
        handler = host.fullscreen.as_ref().filter(|f| !f.closing).map(|f| f.on_close_request.clone());
    });
    // Il gestore gira fuori dall'aggiornamento dell'host: può chiamare `close_fullscreen`.
    let allowed = match handler {
        Some(Some(f)) => f(window, cx),
        Some(None) => true,
        None => false,
    };
    if allowed {
        close_fullscreen(window, cx);
    }
}

impl OverlayRoot {
    fn close_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reduce = cx.reduce_motion();
        let Some(f) = self.fullscreen.as_mut().filter(|f| !f.closing) else { return };
        match f.restore_focus.take().and_then(|h| h.upgrade()) {
            Some(h) => window.focus(&h, cx),
            None => window.focus(&self.focus, cx),
        }
        if reduce {
            self.fullscreen = None;
        } else {
            f.closing = true;
            let (seq, exit) = (f.seq, super::presence::exit_duration(cx));
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(exit).await;
                this.update(cx, |this, cx| {
                    if this.fullscreen.as_ref().is_some_and(|f| f.seq == seq) {
                        this.fullscreen = None;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    pub(super) fn fullscreen_layer(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.fullscreen.as_ref()?;
        let k = *Kosmos::get(cx);
        let (p, m) = (*k.palette(), k.theme.motion);
        let layer = div()
            .absolute()
            .left_0()
            .top_0()
            .size_full()
            .occlude()
            .bg(p.bg)
            .text_color(p.fg)
            .track_focus(&f.focus)
            .on_key_down(|ev, window, cx| {
                if ev.keystroke.key == "escape" && !ev.is_held {
                    cx.stop_propagation();
                    request_close_fullscreen(window, cx);
                }
            });
        let t = super::presence::sample(format!("kosmos-fs-{}", f.seq), !f.closing, window, cx)?;
        let dy = m.enter_dy * (1. - t);
        Some(layer.opacity(t).child(div().absolute().left_0().right_0().bottom_0().top(dy).child(f.view.clone())).into_any_element())
    }
}
