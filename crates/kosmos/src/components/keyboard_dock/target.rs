//! Bersaglio della tastiera a schermo: l'ultimo campo che ha dichiarato l'opt-in (`.math_keyboard(true)`) ed è stato a fuoco.
//!
//! Il registro è un `Global` con una voce per finestra (`WindowId`): due finestre della stessa app hanno ciascuna la
//! propria tastiera e il proprio campo. Il riferimento è debole: un campo distrutto smette di essere bersaglio senza
//! panic né effetto. Un campo senza opt-in non chiama mai `set_keyboard_target*`, quindi non lo diventa.

use std::collections::HashMap;
use std::ops::Range;

use gpui_kit::base::input::{InputBaseState, InputModeKind};
use gpui_kit::{App, Entity, Global, WeakEntity, Window, WindowId};

use crate::math_edit::MathFieldState;
use crate::components::{InputState, KeyAction, TextareaState, apply_key};

#[derive(Clone)]
enum Target {
    Line(WeakEntity<InputState>),
    Area(WeakEntity<TextareaState>),
    Math(WeakEntity<MathFieldState>),
}

impl Target {
    fn alive(&self) -> bool {
        match self {
            Self::Line(e) => e.upgrade().is_some(),
            Self::Area(e) => e.upgrade().is_some(),
            Self::Math(e) => e.upgrade().is_some(),
        }
    }
}

#[derive(Default)]
struct Registry(HashMap<WindowId, Target>);

impl Global for Registry {}

fn set(target: Target, window: &Window, cx: &mut App) {
    cx.default_global::<Registry>().0.insert(window.window_handle().window_id(), target);
}

/// Il bersaglio vivo della finestra; uno morto viene tolto dal registro.
fn current(window: &Window, cx: &mut App) -> Option<Target> {
    let id = window.window_handle().window_id();
    let reg = cx.default_global::<Registry>();
    match reg.0.get(&id) {
        Some(t) if t.alive() => Some(t.clone()),
        Some(_) => {
            reg.0.remove(&id);
            None
        }
        None => None,
    }
}

/// Fa di un campo a una riga il bersaglio della tastiera della finestra (l'ultimo chiamato vince). `Field`, `ParamInspector`
/// lo fanno da soli quando il campo prende il focus; un campo fatto in casa lo chiama dal suo `render`.
pub fn set_keyboard_target(state: &Entity<InputState>, window: &Window, cx: &mut App) {
    set(Target::Line(state.downgrade()), window, cx);
}

/// Come [`set_keyboard_target`] per un campo multilinea (`TextArea`, `Composer`).
pub fn set_keyboard_target_area(state: &Entity<TextareaState>, window: &Window, cx: &mut App) {
    set(Target::Area(state.downgrade()), window, cx);
}

/// Come [`set_keyboard_target`] per un campo formula (`MathField`): i tasti strutturati (frazione, radice…) vanno al suo `Doc`.
pub fn set_keyboard_target_math(state: &Entity<MathFieldState>, window: &Window, cx: &mut App) {
    set(Target::Math(state.downgrade()), window, cx);
}

/// Come [`is_keyboard_target`] per un campo formula.
pub fn is_keyboard_target_math(state: &Entity<MathFieldState>, window: &Window, cx: &mut App) -> bool {
    matches!(current(window, cx), Some(Target::Math(e)) if e.entity_id() == state.entity_id())
}

/// `true` se `state` è il bersaglio attuale della finestra: per accendere solo il tasto tastiera del campo che riceve i tasti.
pub fn is_keyboard_target(state: &Entity<InputState>, window: &Window, cx: &mut App) -> bool {
    matches!(current(window, cx), Some(Target::Line(e)) if e.entity_id() == state.entity_id())
}

/// Come [`is_keyboard_target`] per un campo multilinea.
pub fn is_keyboard_target_area(state: &Entity<TextareaState>, window: &Window, cx: &mut App) -> bool {
    matches!(current(window, cx), Some(Target::Area(e)) if e.entity_id() == state.entity_id())
}

/// `true` se la finestra ha un bersaglio ancora vivo.
pub fn has_keyboard_target(window: &Window, cx: &mut App) -> bool {
    current(window, cx).is_some()
}

/// Applica un tasto al bersaglio della finestra e gli rende il focus. `false` se non c'è un bersaglio vivo o il tasto non
/// tocca il testo (`Close`, `Submit`): in quel caso non succede nulla.
pub fn apply_to_keyboard_target(action: &KeyAction, window: &mut Window, cx: &mut App) -> bool {
    match current(window, cx) {
        Some(Target::Line(e)) => e.upgrade().is_some_and(|e| e.update(cx, |s, cx| apply(s, action, window, cx))),
        Some(Target::Area(e)) => e.upgrade().is_some_and(|e| e.update(cx, |s, cx| apply(s, action, window, cx))),
        Some(Target::Math(e)) => e.upgrade().is_some_and(|e| {
            let done = e.update(cx, |s, cx| s.press(action, cx));
            e.update(cx, |s, cx| s.focus(window, cx));
            done
        }),
        None => false,
    }
}

fn apply<M: InputModeKind>(state: &mut InputBaseState<M>, action: &KeyAction, window: &mut Window, cx: &mut gpui_kit::Context<InputBaseState<M>>) -> bool {
    let old = state.value();
    let Some(edit) = apply_key(&old, state.selected_range(), action) else { return false };
    let (range, inserted) = minimal_edit(&old, &edit.text);
    // `replace` emette `Change` come la digitazione: chi ascolta il campo (un parametro, una validazione) vede il tasto.
    if !range.is_empty() || !inserted.is_empty() {
        state.set_selected_range(range, cx);
        state.replace(inserted.to_string(), window, cx);
    }
    state.set_selected_range(edit.cursor..edit.cursor, cx);
    state.focus(window, cx);
    true
}

/// La modifica più piccola che porta `old` in `new`: l'intervallo di `old` da sostituire e il testo da mettere al suo posto.
/// Prefisso e suffisso comuni si confrontano per caratteri, quindi gli estremi sono sempre confini UTF-8.
pub(crate) fn minimal_edit<'a>(old: &str, new: &'a str) -> (Range<usize>, &'a str) {
    let prefix = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum::<usize>();
    let suffix = old[prefix..].chars().rev().zip(new[prefix..].chars().rev()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum::<usize>();
    (prefix..old.len() - suffix, &new[prefix..new.len() - suffix])
}

#[cfg(test)]
mod tests {
    use super::minimal_edit;

    #[test]
    fn minimal_edit_cases() {
        assert_eq!(minimal_edit("ab", "aXYb"), (1..1, "XY"));
        assert_eq!(minimal_edit("abc", "ac"), (1..2, ""));
        assert_eq!(minimal_edit("abc", "abc"), (3..3, ""));
        assert_eq!(minimal_edit("aa", "aaa"), (2..2, "a"));
        assert_eq!(minimal_edit("πx", "πyx"), (2..2, "y"));
        assert_eq!(minimal_edit("é", "è"), (0..2, "è"));
    }
}
