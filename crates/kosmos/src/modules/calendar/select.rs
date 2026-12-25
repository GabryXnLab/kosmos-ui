//! Selezione del calendario: tasti Canc/Esc e barra di selezione (titolo dell'evento scelto, azioni date dall'app).

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::types::{CalEvent, CalendarEvent, format_time};
use super::Calendar;
use crate::{Kbd, Kosmos, TypeStyled};

/// Slot della barra di selezione: l'app costruisce i suoi pulsanti per l'evento scelto.
pub(super) type SelectionActions = Rc<dyn Fn(&CalEvent, &mut Window, &mut App) -> AnyElement>;

/// Cosa fa un tasto quando c'è (o non c'è) una selezione.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum SelectionKey {
    Delete,
    Deselect,
}

pub(super) fn selection_key(key: &str, has_selection: bool) -> Option<SelectionKey> {
    match (key, has_selection) {
        ("delete" | "backspace", true) => Some(SelectionKey::Delete),
        ("escape", true) => Some(SelectionKey::Deselect),
        _ => None,
    }
}

impl Calendar {
    /// Barra fluttuante in fondo al calendario (non toglie altezza alla griglia: i gesti non si spostano) con l'evento selezionato e le azioni dell'app (`set_selection_actions`).
    pub(super) fn selection_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let id = self.selected.as_ref()?;
        let e = self.events.iter().find(|e| &e.id == id)?;
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        let when = if e.all_day { None } else { Some(format!("{}–{}", format_time(e.range.start.minute), format_time(e.range.end.minute))) };
        let actions = self.selection_actions.clone().map(|f| f(e, window, cx));
        Some(
            div()
                .absolute()
                .bottom(sp.s3)
                .left(sp.s4)
                .right(sp.s4)
                .flex()
                .flex_wrap()
                .items_center()
                .gap(sp.s3)
                .px(sp.s4)
                .py(sp.s2)
                .bg(p.raised)
                .border_1()
                .border_color(p.line_strong)
                .rounded(s.r_md)
                .shadow(p.shadow(crate::Elevation::Float, s.card_shadow))
                .child(div().min_w_0().truncate().type_style(ty.body, None).font_weight(FontWeight::MEDIUM).text_color(p.fg).child(crate::inspect::text(e.title.clone())))
                .children(when.map(|w| div().flex_none().type_style(ty.small, None).font_family(k.theme.fonts.mono).tabular().text_color(p.fg3).child(w)))
                .child(div().flex_1())
                .children(actions)
                .child(Kbd::new(self.labels.key_escape.clone()))
                .child(Kbd::new(self.labels.key_delete.clone()))
                .into_any_element(),
        )
    }

    pub(super) fn selection_keys(&mut self, key: &str, cx: &mut Context<Self>) {
        match selection_key(key, self.selected.is_some()) {
            Some(SelectionKey::Delete) => {
                if let Some(id) = self.selected.clone() {
                    cx.emit(CalendarEvent::Delete(id));
                }
            }
            Some(SelectionKey::Deselect) => {
                self.selected = None;
                cx.emit(CalendarEvent::Deselect);
                cx.notify();
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SelectionKey, selection_key};

    #[test]
    fn keys_act_only_with_a_selection() {
        assert_eq!(selection_key("delete", true), Some(SelectionKey::Delete));
        assert_eq!(selection_key("backspace", true), Some(SelectionKey::Delete));
        assert_eq!(selection_key("escape", true), Some(SelectionKey::Deselect));
        assert_eq!(selection_key("delete", false), None);
        assert_eq!(selection_key("escape", false), None);
        assert_eq!(selection_key("a", true), None);
    }
}
