//! Editor strutturato di formule: albero di righe e sagome, cursore, regole di modifica, layout (rettangoli di caselle e
//! cursore) e uscita LaTeX (parte pura: la misura del testo sta dietro il trait [`Measure`], la semantica dietro
//! [`MathSyntax`]); sopra, il campo GPUI [`MathField`] / [`MathFieldState`] (`field*`, `paint`, `text_measure`).

mod cursor;
mod debug;
mod delete;
mod edit;
mod field;
mod field_input;
mod field_view;
mod latex;
mod layout;
mod measure;
mod measure_shapes;
mod model;
mod paint;
mod place;
mod plain;
mod scroll;
mod text_measure;
mod tree;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_hunt;
#[cfg(test)]
mod tests_layout;
#[cfg(test)]
mod tests_support;

pub use cursor::{Cursor, Motion};
pub use edit::{AutoCommand, Doc, Insert, MathSyntax, Wrap};
pub use field::{MathFieldEvent, MathFieldState};
pub use field_view::MathField;
pub use latex::to_latex;
pub use layout::{GlyphStyle, ItemBox, Layout, Measure, Rect, RowBox, layout};
pub use plain::PlainSyntax;
pub use model::{FUNCTION_NAMES, Node, Row, Shape, ShapeKind};
