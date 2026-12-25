//! La via del dito. Il riconoscitore di GPUI dà il clic al rilascio e segue un dito solo: qui i tocchi arrivano grezzi
//! da [`TouchKeyboard::handle_touch`] o, senza quella fonte, dal trascinamento diretto di GPUI (un dito).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::fingers::Target;
use super::super::model::{Cap, LONG_PRESS, REPEAT_EVERY};
use super::{KeyView, TouchKeyboard};

/// Il dito unico del ripiego.
const FALLBACK: TouchId = TouchId(u64::MAX);

impl TouchKeyboard {
    /// Un tocco grezzo (posizione in coordinate di finestra), prima del riconoscitore di gesti; `true` se è della tastiera.
    /// Ogni dito è indipendente. Non controlla chi copre la tastiera: si passano solo i tocchi destinati a lei.
    /// Dopo la prima chiamata il ripiego sui gesti di GPUI non scrive più, per non battere due volte.
    pub fn handle_touch(&mut self, id: TouchId, phase: TouchPhase, position: Point<Pixels>, _window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.raw_touch = true;
        self.touch(id, phase, position, cx)
    }

    fn touch(&mut self, id: TouchId, phase: TouchPhase, position: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        let finger = id.0;
        let known = self.fingers.knows(finger);
        let on = self.target_at(position, cx);
        match phase {
            TouchPhase::Started => {
                let out = self.fingers.start(finger, on);
                for t in out {
                    self.emit_target(t, cx);
                }
                if !matches!(on, Some(Target::Alt(_))) && self.popup.take().is_some() {
                    cx.notify();
                }
                if on.is_some() {
                    self.arm(id, cx);
                }
            }
            TouchPhase::Moved => {
                if self.fingers.moved(finger, on) {
                    self.timers.remove(&id);
                    if self.fingers.held(finger).is_some() {
                        self.arm(id, cx);
                    }
                }
            }
            TouchPhase::Ended => {
                self.fingers.moved(finger, on);
                self.timers.remove(&id);
                if let Some(t) = self.fingers.end(finger) {
                    self.emit_target(t, cx);
                }
            }
            TouchPhase::Cancelled => {
                self.timers.remove(&id);
                self.fingers.cancel(finger);
                if known && self.popup.take().is_some() {
                    cx.notify();
                }
            }
        }
        self.show_fingers(position, cx);
        known || self.fingers.knows(finger)
    }

    fn key_entity(&self, i: usize) -> Option<&Entity<KeyView>> {
        self.keys.get(i).or_else(|| self.space_right.as_ref().filter(|_| self.split && i == self.keys.len()))
    }

    fn target_at(&self, position: Point<Pixels>, cx: &App) -> Option<Target> {
        if let Some(i) = self.popup.as_ref().and_then(|p| p.items.borrow().iter().position(|b| b.contains(&position))) {
            return Some(Target::Alt(i));
        }
        (0..=self.keys.len()).find(|&i| self.key_entity(i).is_some_and(|k| k.read(cx).bounds.get().contains(&position))).map(Target::Key)
    }

    fn emit_target(&mut self, t: Target, cx: &mut Context<Self>) {
        let cap = match t {
            Target::Key(i) => self.key_entity(i).map(|k| k.read(cx).face.cap),
            Target::Alt(i) => self.popup.as_ref().and_then(|p| p.chars.get(i).copied()).map(Cap::Char),
        };
        if let Some(cap) = cap {
            self.press(cap, cx);
        }
    }

    /// Ridisegna solo i tasti il cui stato premuto cambia, e la variante sotto il dito.
    fn show_fingers(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        for i in 0..=self.keys.len() {
            let Some(key) = self.key_entity(i) else { continue };
            let pressed = self.fingers.presses(i);
            if key.read(cx).pressed != pressed {
                key.update(cx, |k, cx| {
                    k.pressed = pressed;
                    cx.notify();
                });
            }
        }
        if let Some(p) = &mut self.popup {
            let hot = p.items.borrow().iter().position(|b| b.contains(&position));
            if p.hot != hot {
                p.hot = hot;
                cx.notify();
            }
        }
    }

    /// Pressione lunga e ripetizione di un dito; il Task si abbandona quando il dito cambia tasto o si alza.
    fn arm(&mut self, id: TouchId, cx: &mut Context<Self>) {
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LONG_PRESS).await;
            let mut repeat = this.update(cx, |kb, cx| kb.long_press(id.0, cx)).unwrap_or(false);
            while repeat {
                cx.background_executor().timer(REPEAT_EVERY).await;
                repeat = this
                    .update(cx, |kb, cx| {
                        let go = kb.fingers.repeating(id.0);
                        if go {
                            kb.press(Cap::Backspace, cx);
                        }
                        go
                    })
                    .unwrap_or(false);
            }
        });
        self.timers.insert(id, task);
    }

    /// `true` se da qui parte la ripetizione.
    fn long_press(&mut self, finger: u64, cx: &mut Context<Self>) -> bool {
        let Some(key) = self.fingers.held(finger).and_then(|i| self.key_entity(i)) else { return false };
        let (cap, has_alternates, bounds) = {
            let k = key.read(cx);
            (k.face.cap, k.face.has_alternates, k.bounds.get())
        };
        match cap {
            Cap::Backspace => {
                self.fingers.start_repeat(finger);
                self.press(cap, cx);
                true
            }
            Cap::Char(c) if has_alternates => {
                self.fingers.open_popup(finger);
                self.open_alternates(c, bounds, cx);
                false
            }
            _ => false,
        }
    }

    /// Ripiego senza tocchi grezzi: il trascinamento diretto di GPUI, preteso all'inizio. Pretenderlo toglie anche il
    /// clic sintetizzato, quindi con `handle_touch` non si batte due volte.
    fn drag(&mut self, e: &TouchDragEvent, inside: bool, window: &mut Window, cx: &mut Context<Self>) {
        if e.phase == TouchPhase::Started {
            self.drag_from = None;
            let on_popup = self.popup.as_ref().is_some_and(|p| p.items.borrow().iter().any(|b| b.contains(&e.start_position)));
            if window.default_prevented() || !(inside || on_popup) {
                return;
            }
            window.prevent_default();
            self.drag_from = Some(e.start_position);
        }
        if self.drag_from != Some(e.start_position) {
            return;
        }
        cx.stop_propagation();
        if !self.raw_touch {
            self.touch(FALLBACK, e.phase, e.position, cx);
        }
        if matches!(e.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            self.drag_from = None;
        }
    }

    pub(super) fn touch_layer(cx: &mut Context<Self>) -> impl IntoElement {
        let board = cx.entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |e: &TouchDragEvent, phase, window, cx| {
                    if phase.bubble() {
                        // L'hitbox, non i soli bordi: un livello sopra la tastiera si tiene i suoi tocchi.
                        let inside = hitbox.is_hovered(window);
                        board.update(cx, |kb, cx| kb.drag(e, inside, window, cx));
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
