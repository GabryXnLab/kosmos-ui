//! Il focus di `MasterDetail` attraverso il passaggio fra una e due colonne.

use gpui_kit::*;

use super::master_detail::MasterDetail;

impl MasterDetail {
    /// Il focus di una riga muore con l'elenco (in una colonna il dettaglio lo sostituisce): al suo ritorno lo riprende
    /// la riga, se nel frattempo nessun altro l'ha preso. Il contenitore e la ricerca hanno maniglie che restano da sé.
    pub(super) fn keep_focus(&mut self, list_shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !list_shown {
            if self.list_was_shown && self.focus.contains_focused(window, cx) {
                let search = self.search.as_ref().map(|s| s.read(cx).focus_handle(cx));
                self.lost_focus = window.focused(cx).filter(|f| *f != self.focus && search.as_ref() != Some(f));
            }
        } else if let Some(lost) = self.lost_focus.take()
            && window.focused(cx).is_none_or(|f| f == lost)
        {
            self.focus_row.set(self.cursor.or(self.sel.primary()));
        }
        self.list_was_shown = list_shown;
    }
}
