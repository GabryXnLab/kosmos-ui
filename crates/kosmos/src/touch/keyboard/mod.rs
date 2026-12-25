//! Tastiera a schermo da tocco: il modello (disposizioni, maiuscole, simboli, accenti) è puro, la vista lo disegna e
//! l'app riceve [`KeyboardEvent`] da mandare dove vuole.

mod fingers;
mod layouts;
mod model;
mod view;

pub use layouts::{ENGLISH, ITALIAN, KeyLayout};
pub use model::{Cap, KeySpec, KeyboardEvent, KeyboardState, LONG_PRESS, Layer, Outcome, REPEAT_EVERY, ROW_UNITS, Shift, split_row};
pub use view::TouchKeyboard;
