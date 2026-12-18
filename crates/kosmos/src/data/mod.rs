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

use crate::{Extent, Space, Spacing, Tone};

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
    /// `width` e `min` dati con la scala dei token: l'elenco a colonne di `MasterDetail` li risolve nella densità del tema.
    pub(crate) width_ext: Option<Extent>,
    pub(crate) min_ext: Option<Extent>,
}

/// Misura di una colonna: pixel, oppure la scala dei token ([`Extent`], o un [`Spacing`] direttamente).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnSize {
    Px(Pixels),
    Scale(Extent),
}

impl From<Pixels> for ColumnSize {
    fn from(p: Pixels) -> Self {
        Self::Px(p)
    }
}

impl From<Extent> for ColumnSize {
    fn from(e: Extent) -> Self {
        Self::Scale(e)
    }
}

impl From<Spacing> for ColumnSize {
    fn from(s: Spacing) -> Self {
        Self::Scale(Extent::Step(s))
    }
}

impl ColumnSize {
    /// Pixel, e la misura in scala se c'è. Fuori da `MasterDetail` (che non ha il tema qui) la scala vale nella densità comoda.
    fn split(self) -> (Pixels, Option<Extent>) {
        match self {
            Self::Px(p) => (p, None),
            Self::Scale(e) => (e.pixels(&Space::comfortable()), Some(e)),
        }
    }
}

/// Larghezza iniziale di una colonna di testo.
const TEXT_COL_W: Pixels = px(180.);
/// Larghezza iniziale di una colonna numerica.
const NUMBER_COL_W: Pixels = px(120.);
/// Larghezza iniziale di una colonna di stato.
const STATUS_COL_W: Pixels = px(130.);

impl Column {
    pub fn text(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), kind: ColumnKind::Text, width: TEXT_COL_W, align: TextAlign::Left, grow: false, sortable: true, min: None, priority: u8::MAX, width_ext: None, min_ext: None }
    }

    pub fn number(title: impl Into<SharedString>, decimals: usize) -> Self {
        Self { title: title.into(), kind: ColumnKind::Number { decimals }, width: NUMBER_COL_W, align: TextAlign::Right, grow: false, sortable: true, min: None, priority: u8::MAX, width_ext: None, min_ext: None }
    }

    pub fn status(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), kind: ColumnKind::Status, width: STATUS_COL_W, align: TextAlign::Left, grow: false, sortable: true, min: None, priority: u8::MAX, width_ext: None, min_ext: None }
    }

    /// Larghezza in pixel o con la scala dei token: `.width(Extent::Units(30))` o `.width(Spacing::S12)`. La scala è
    /// quella del tema nell'elenco a colonne di `MasterDetail`; nelle tabelle vale nella densità comoda (`Units` è uguale ovunque).
    pub fn width(mut self, width: impl Into<ColumnSize>) -> Self {
        (self.width, self.width_ext) = width.into().split();
        self
    }

    /// Risolve `width` e `min` in scala con la spaziatura del tema.
    pub(crate) fn resolved(mut self, sp: &Space) -> Self {
        if let Some(e) = self.width_ext {
            self.width = e.pixels(sp);
        }
        if let Some(e) = self.min_ext {
            self.min = Some(e.pixels(sp));
        }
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
    pub fn min(mut self, min: impl Into<ColumnSize>) -> Self {
        let (px, ext) = min.into().split();
        (self.min, self.min_ext) = (Some(px), ext);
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

#[cfg(test)]
mod column_size_tests {
    use super::Column;
    use crate::{Extent, Space, Spacing};
    use gpui_kit::px;

    #[test]
    fn the_scale_resolves_with_the_density_and_pixels_stay_as_given() {
        let (comfy, compact) = (Space::comfortable(), Space::compact());
        let c = Column::text("A").width(Spacing::S12).min(Extent::Units(10));
        assert_eq!(c.clone().resolved(&comfy).width, comfy.at(Spacing::S12));
        assert_eq!(c.clone().resolved(&compact).width, compact.at(Spacing::S12));
        assert_ne!(comfy.at(Spacing::S12), compact.at(Spacing::S12));
        assert_eq!(c.resolved(&compact).min, Some(compact.s1 * 10.));
        let p = Column::text("A").width(px(123.)).min(px(50.)).resolved(&compact);
        assert_eq!((p.width, p.min), (px(123.), Some(px(50.))));
        assert_eq!(Column::text("A").width(Extent::Units(25)).width, px(100.));
    }
}
