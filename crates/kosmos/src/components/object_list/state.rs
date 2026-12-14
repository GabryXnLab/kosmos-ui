//! Stati di una riga d'oggetto come tipo puro: cosa disegnare dipende solo da qui, senza GPUI.

/// Esito della riga: normale, errore (il testo non si legge) o non definita (si legge ma non ha valore).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowStatus {
    #[default]
    Normal,
    Error,
    Undefined,
}

/// Forma della pastiglia a sinistra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowMarker {
    /// Visibile: disco pieno del colore della riga.
    Filled,
    /// Nascosto: solo il bordo.
    Hollow,
    /// Non definita: bordo tratteggiato neutro.
    Dashed,
    /// Errore: triangolo d'avviso al posto del disco.
    Alert,
}

/// Barra colorata di 3 px sul bordo sinistro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowEdge {
    None,
    /// Colore della riga (oggetto che dipende da altri).
    Series,
    Err,
    Warn,
}

/// Contorno della riga.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowOutline {
    Line,
    Accent,
    Err,
    /// Tratteggiato, tono d'avviso.
    UndefinedDashed,
}

/// Tutto ciò che decide l'aspetto di una riga oltre ai suoi testi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowState {
    pub status: RowStatus,
    pub hidden: bool,
    pub selected: bool,
    /// Costruita da altre righe (mostra la barra del colore e il fondo `raised`).
    pub dependent: bool,
    /// Riga compatta di un gruppo: niente slot né menu.
    pub read_only: bool,
    /// Il pulsante «⋯» resta visibile anche a riposo (default: solo al passaggio, selezionata o in errore).
    pub actions_always: bool,
}

impl RowState {
    pub fn marker(&self) -> RowMarker {
        match self.status {
            RowStatus::Error => RowMarker::Alert,
            RowStatus::Undefined => RowMarker::Dashed,
            RowStatus::Normal if self.hidden => RowMarker::Hollow,
            RowStatus::Normal => RowMarker::Filled,
        }
    }

    /// Il clic sulla pastiglia mostra o nasconde: non ha senso su errore o non definita.
    pub fn toggles(&self) -> bool {
        matches!(self.marker(), RowMarker::Filled | RowMarker::Hollow)
    }

    /// Nuovo valore di `hidden` dopo un clic sulla pastiglia (invariato se non commuta).
    pub fn hidden_after_toggle(&self) -> bool {
        if self.toggles() { !self.hidden } else { self.hidden }
    }

    pub fn edge(&self) -> RowEdge {
        match self.status {
            RowStatus::Error => RowEdge::Err,
            RowStatus::Undefined => RowEdge::Warn,
            RowStatus::Normal if self.dependent => RowEdge::Series,
            RowStatus::Normal => RowEdge::None,
        }
    }

    pub fn outline(&self) -> RowOutline {
        match self.status {
            RowStatus::Error => RowOutline::Err,
            _ if self.selected => RowOutline::Accent,
            RowStatus::Undefined => RowOutline::UndefinedDashed,
            RowStatus::Normal => RowOutline::Line,
        }
    }

    /// I bottoni di azione compaiono al passaggio, sulla riga selezionata e sempre in errore (dov'è l'«annulla»).
    pub fn actions_visible(&self, hovered: bool) -> bool {
        hovered || self.selected || self.actions_always || self.status == RowStatus::Error
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_follows_status_then_visibility() {
        let s = RowState::default();
        assert_eq!(s.marker(), RowMarker::Filled);
        assert_eq!(RowState { hidden: true, ..s }.marker(), RowMarker::Hollow);
        assert_eq!(RowState { status: RowStatus::Error, hidden: true, ..s }.marker(), RowMarker::Alert);
        assert_eq!(RowState { status: RowStatus::Undefined, ..s }.marker(), RowMarker::Dashed);
    }

    #[test]
    fn only_filled_and_hollow_toggle() {
        let s = RowState::default();
        assert!(s.hidden_after_toggle());
        assert!(!RowState { hidden: true, ..s }.hidden_after_toggle());
        let err = RowState { status: RowStatus::Error, hidden: true, ..s };
        assert!(!err.toggles() && err.hidden_after_toggle());
        assert!(!RowState { status: RowStatus::Undefined, ..s }.toggles());
    }

    #[test]
    fn edge_and_outline() {
        let s = RowState::default();
        assert_eq!((s.edge(), s.outline()), (RowEdge::None, RowOutline::Line));
        let dep = RowState { dependent: true, selected: true, ..s };
        assert_eq!((dep.edge(), dep.outline()), (RowEdge::Series, RowOutline::Accent));
        let err = RowState { status: RowStatus::Error, selected: true, ..s };
        assert_eq!((err.edge(), err.outline()), (RowEdge::Err, RowOutline::Err));
        let und = RowState { status: RowStatus::Undefined, ..s };
        assert_eq!((und.edge(), und.outline()), (RowEdge::Warn, RowOutline::UndefinedDashed));
        assert_eq!(RowState { selected: true, ..und }.outline(), RowOutline::Accent);
    }

    #[test]
    fn actions_hidden_at_rest_except_selected_or_error() {
        let s = RowState::default();
        assert!(!s.actions_visible(false) && s.actions_visible(true));
        assert!(RowState { selected: true, ..s }.actions_visible(false));
        assert!(RowState { status: RowStatus::Error, ..s }.actions_visible(false));
        assert!(RowState { actions_always: true, ..s }.actions_visible(false));
    }
}
