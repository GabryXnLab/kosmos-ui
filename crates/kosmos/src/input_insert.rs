//! Inserimento al cursore per tastiere a schermo (spike T-01): testo e posizione finale del cursore in un solo gesto.

use gpui_kit::SharedString;
use gpui_kit::base::input::{InputBaseState, InputModeKind};
use gpui_kit::{Context, Window};

/// Inserisce `text` al posto della selezione (o al cursore se vuota: `insert` della libreria ignora la selezione) di un campo e porta il cursore a `cursor_offset`
/// byte dall'inizio del testo inserito: `("sqrt()", 5)` lascia il cursore dentro le parentesi.
/// Non cambia il focus: chi chiama decide se rendergli `focus()`.
pub fn input_insert<M: InputModeKind>(state: &mut InputBaseState<M>, text: impl Into<SharedString>, cursor_offset: usize, window: &mut Window, cx: &mut Context<InputBaseState<M>>) {
    let text: SharedString = text.into();
    let offset = cursor_offset.min(text.len());
    let len = text.len();
    let before = state.value();
    state.replace(text.clone(), window, cx);
    let end = state.selected_range().end;
    // Il campo può rifiutare il testo (`validate`, maschera): allora il cursore resta dov'è.
    if state.value() == before && !before.get(..end).is_some_and(|b| b.ends_with(text.as_ref())) {
        return;
    }
    let at = end.saturating_sub(len - offset);
    state.set_selected_range(at..at, cx);
}
