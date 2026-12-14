//! Tastiera matematica a schermo: schede di griglie di tasti date dall'app, più i tasti azione
//! fissi. Kosmos non decide quali simboli; il bersaglio dell'ultimo campo e il dock sono dell'app.

mod model;
mod view;

pub use model::{HOLE, Key, KeyAction, KeyKind, KeyTab, Template, TextEdit, apply_key, next_hole};
pub use view::SymbolKeyboard;
