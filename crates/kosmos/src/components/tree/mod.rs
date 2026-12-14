//! `TreeView`: albero a righe di altezza fissa (V-30 contratto e geometria pura, V-31 resa: `view`, `render`, `keys`,
//! `rename`, `dnd`).
//!
//! Il componente non conosce «cartelle» né «note»: solo voci, genitori e toni. Tutto ciò che decide
//! cosa si vede (appiattimento, filtro, selezione, rilascio) sta in `flat`, `select`, `drop`: puro,
//! senza GPUI, testabile e misurabile da solo.

mod dnd;
mod drop;
mod flat;
mod item;
mod keys;
mod nav;
mod rename;
mod render;
mod section;
mod select;
mod unfold;
mod view;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_view;
#[cfg(test)]
mod unfold_tests;

pub(crate) use dnd::DragGhost;
pub use drop::{Drop, drop_target};
pub use flat::{Flattener, Row, TreeItemGeom, flatten};
pub use item::{Expansion, TreeEvent, TreeItem, geoms};
pub use section::{Line, TreeSection};
pub use select::{Modifiers, Selection, range};
pub use view::TreeView;
