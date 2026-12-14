//! `ObjectList` / `ObjectRow`: l'elenco di oggetti di una vista di elenco: righe con
//! pastiglia colore-visibilità, testo modificabile in linea (uno **slot**: un `Field` oggi, un campo matematico
//! domani), valore, errore, slider, menu azioni, gruppi di sola lettura e riga «aggiungi».

mod list;
mod row;
mod state;

pub use list::{ObjectGroup, ObjectList};
pub use row::ObjectRow;
pub use state::{RowEdge, RowMarker, RowOutline, RowState, RowStatus};
