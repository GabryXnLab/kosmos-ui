//! Rinomina in linea: un campo al posto dell'etichetta; Invio emette `Rename`, Esc o perdere il focus annulla. Lo
//! stato non cambia finché l'app non rimanda le voci con l'etichetta nuova.

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{TreeEvent, TreeView};

pub(super) struct Rename {
    pub item: u32,
    pub input: Entity<InputState>,
    /// Il campo ha già preso il focus: un `Blur` prima non è un abbandono.
    focused: bool,
    _sub: Subscription,
}

impl TreeView {
    pub(super) fn begin_rename(&mut self, item: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(it) = self.items.get(item as usize) else { return };
        let label = it.label.clone();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(label));
        let sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::PressEnter { .. } => this.commit_rename(window, cx),
            InputEvent::Focus => {
                if let Some(r) = this.rename.as_mut() {
                    r.focused = true;
                }
            }
            InputEvent::Blur if this.rename.as_ref().is_some_and(|r| r.focused) => {
                this.rename = None;
                cx.notify();
            }
            _ => {}
        });
        let handle = input.read(cx).focus_handle(cx);
        window.focus(&handle, cx);
        input.update(cx, |s, cx| s.select_all(window, cx));
        self.rename = Some(Rename { item, input, focused: false, _sub: sub });
        self.scroll_to_row(self.rows.iter().position(|r| r.item == item).unwrap_or(0));
        cx.notify();
    }

    pub(super) fn commit_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = self.rename.take() else { return };
        let name = r.input.read(cx).value();
        let it = &self.items[r.item as usize];
        let name = name.trim();
        if !name.is_empty() && name != it.label.as_ref() {
            cx.emit(TreeEvent::Rename { id: it.id.clone(), name: name.to_owned().into() });
        }
        self.back_to_tree(window, cx);
    }

    /// Abbandona la rinomina senza toccare il focus (un clic altrove lo ha già spostato).
    pub(super) fn cancel_rename_silent(&mut self) {
        self.rename = None;
    }

    pub(super) fn cancel_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.rename.take().is_some() {
            self.back_to_tree(window, cx);
        }
    }

    fn back_to_tree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let f = self.focus_handle(cx);
        window.focus(&f, cx);
        cx.notify();
    }
}
