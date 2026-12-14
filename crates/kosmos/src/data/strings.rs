//! Tabella già pronta: righe di stringhe con intestazioni, senza scrivere un [`TableSource`].

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Cell, Column, DataTable, TableSource};

/// Righe di testo: la riga più corta del numero di colonne dà celle vuote.
pub struct StringRows {
    rows: Vec<Vec<SharedString>>,
}

impl StringRows {
    pub fn new<T: Into<SharedString>>(rows: Vec<Vec<T>>) -> Self {
        Self { rows: rows.into_iter().map(|r| r.into_iter().map(Into::into).collect()).collect() }
    }
}

impl TableSource for StringRows {
    fn rows(&self) -> usize {
        self.rows.len()
    }

    fn cell(&self, row: usize, col: usize) -> Cell {
        self.rows.get(row).and_then(|r| r.get(col)).map_or(Cell::Empty, |s| Cell::Text(s.clone()))
    }
}

impl DataTable {
    /// Tabella di sole stringhe con le intestazioni date; per i dati nuovi `set_source(StringRows::new(righe), cx)`.
    pub fn from_strings<H: Into<SharedString>, T: Into<SharedString>>(
        headers: impl IntoIterator<Item = H>,
        rows: Vec<Vec<T>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let cols = headers.into_iter().map(Column::text).collect();
        Self::new(cols, StringRows::new(rows), window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::{Cell, StringRows, TableSource};

    #[test]
    fn cells_are_text_and_missing_ones_are_empty() {
        let t = StringRows::new(vec![vec!["a", "b"], vec!["c"]]);
        assert_eq!(t.rows(), 2);
        assert_eq!(t.cell(0, 1), Cell::text("b"));
        assert_eq!(t.cell(1, 1), Cell::Empty);
        assert_eq!(t.cell(5, 0), Cell::Empty);
    }
}
