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
    state.replace(text, window, cx);
    let end = state.selected_range().end;
    let at = end - (len - offset);
    state.set_selected_range(at..at, cx);
}
