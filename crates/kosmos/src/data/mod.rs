//! Strumenti dati (K3): tabella virtualizzata e pannello variabili. L'app dà i dati tramite [`TableSource`],
//! Kosmos fa ordinamento, selezione, formati e aspetto.

mod format;
mod rows;
mod selection;
mod sort;
mod strings;
mod table;
mod variables;

use gpui_kit::*;

use crate::Tone;

pub use format::{format_number, format_number_in};
pub use sort::sort_order;
pub use strings::StringRows;
pub use rows::{RowActions, RowBackground, RowOptions};
pub use selection::Selection;
pub use table::{DataTable, DataTableEvent, SelectionChanged};
pub use variables::{Variable, VariableSelected, VariablesPanel};

/// Contenuto di una cella. `Number { value: None }` è il valore ignoto: «—» in `fg3`, mai zero.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(SharedString),
    Number { value: Option<f64>, unit: Option<SharedString> },
    Status(Tone, SharedString),
    Empty,
}

impl Cell {
    pub fn text(s: impl Into<SharedString>) -> Self {
        Cell::Text(s.into())
    }

    pub fn number(value: f64) -> Self {
        Cell::Number { value: Some(value), unit: None }
    }

    pub fn unknown() -> Self {
        Cell::Number { value: None, unit: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    Text,
    Number { decimals: usize },
    Status,
}

/// Colonna di una [`DataTable`]: titolo, tipo, larghezza iniziale e allineamento.
#[derive(Clone, Debug)]
pub struct Column {
    pub title: SharedString,
    pub kind: ColumnKind,
    pub width: Pixels,
    pub align: TextAlign,
    /// Nella tabella a righe ([`DataTable::rows`]) la colonna assorbe lo spazio libero e si restringe fino a metà larghezza.
    pub grow: bool,
    /// Il clic sul titolo ordina (default `true`); `false` nella tabella a righe lascia il titolo inerte.
    pub sortable: bool,
    /// Larghezza sotto cui la colonna non scende (elenco a colonne di `MasterDetail`); `None` = la sua `width`.
    pub min: Option<Pixels>,
    /// Elenco a colonne di `MasterDetail`: quando non ci stanno tutte si nasconde prima la priorità più bassa
    /// (a parità, la più a destra). Default `u8::MAX` = mai nascosta; la prima colonna non si nasconde mai.
    pub priority: u8,
}

/// Larghezza iniziale di una colonna di testo.
const TEXT_COL_W: Pixels = px(180.);
/// Larghezza iniziale di una colonna numerica.
const NUMBER_COL_W: Pixels = px(120.);
/// Larghezza iniziale di una colonna di stato.
const STATUS_COL_W: Pixels = px(130.);

impl Column {
    pub fn text(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), kind: ColumnKind::Text, width: TEXT_COL_W, align: TextAlign::Left, grow: false, sortable: true, min: None, priority: u8::MAX }
    }

    pub fn number(title: impl Into<SharedString>, decimals: usize) -> Self {
        Self { title: title.into(), kind: ColumnKind::Number { decimals }, width: NUMBER_COL_W, align: TextAlign::Right, grow: false, sortable: true, min: None, priority: u8::MAX }
    }

    pub fn status(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), kind: ColumnKind::Status, width: STATUS_COL_W, align: TextAlign::Left, grow: false, sortable: true, min: None, priority: u8::MAX }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Larghezza minima: la colonna `grow` non si restringe oltre, prima si nascondono colonne per priorità.
    pub fn min(mut self, min: Pixels) -> Self {
        self.min = Some(min);
        self
    }

    /// Priorità di permanenza: le più basse si nascondono per prime quando l'elenco si stringe.
    pub fn priority(mut self, priority: u8) -> Self {
        self.priority = priority;
        self
    }
}

/// I dati di una tabella. Le righe sono indicizzate nell'ordine dell'app, non in quello visualizzato.
pub trait TableSource: 'static {
    fn rows(&self) -> usize;
    fn cell(&self, row: usize, col: usize) -> Cell;

    /// Chiave stabile della riga, usata dalla selezione della tabella a righe ([`DataTable::rows`]): ordinare o filtrare
    /// non la sposta. Di default è l'indice della riga.
    fn key(&self, row: usize) -> usize {
        row
    }

    /// Cella disegnata dall'app (icona + nome in grassetto, bottoni…) al posto di quella di [`TableSource::cell`], che
    /// resta il valore su cui si ordina. Solo nella tabella a righe ([`DataTable::rows`]); `None` = usa `cell`.
    fn element(&self, _row: usize, _col: usize) -> Option<AnyElement> {
        None
    }
}
