//! Ingresso del testo di `MathFieldState` secondo GPUI: l'IME (tasti morti, composizione) e il testo digitato.
//! Il documento non è una stringa piatta: gli intervalli UTF-16 del sistema si ignorano, tranne il testo in
//! composizione, che si toglie e si riscrive.

use std::ops::Range;

use gpui_kit::*;

use super::field::MathFieldState;

impl MathFieldState {
    pub(super) fn drop_marked(&mut self) {
        // Contare dei Backspace non basta: un testo composto può aver aperto o chiuso sagome.
        if std::mem::take(&mut self.marked) > 0
            && let Some(before) = self.before_marked.take()
        {
            self.doc.rewind(before);
        }
    }
}

impl EntityInputHandler for MathFieldState {
    fn text_for_range(&mut self, _: Range<usize>, _: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        None
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: 0..0, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (self.marked > 0).then_some(0..self.marked)
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = 0;
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        self.type_text(text, cx);
    }

    fn replace_and_mark_text_in_range(&mut self, _: Option<Range<usize>>, new_text: &str, _: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        self.edit(cx, |s| s.marked = s.put_text(new_text));
    }

    fn bounds_for_range(&mut self, _: Range<usize>, element_bounds: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        // L'IME mette la sua finestra sotto il campo: il filetto esatto non serve.
        Some(element_bounds)
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        None
    }
}
