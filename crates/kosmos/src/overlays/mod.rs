//! Overlay modali: toast in pila, dialog, sheet laterale, strato a tutto schermo, palette dei comandi.
//!
//! Il dialog avvolge quello di gpui-component (focus, scrim, Esc, pila dei livelli) con i token di Kosmos;
//! la radice dei suoi livelli la crea già `gpui_kit::open_window`. Toast, palette, strato a tutto schermo e sheet
//! vivono in [`OverlayRoot`], da usare come vista radice del contenuto: una chiamata a [`root`] per finestra.

mod confirm_dialog;
mod dialog;
mod dialog_card;
mod fullscreen;
mod fuzzy;
mod host;
mod palette;
pub(crate) mod presence;
mod sheet;
#[cfg(test)]
mod sheet_tests;
mod toast;
#[cfg(test)]
mod presence_tests;

pub use confirm_dialog::{Confirm, open_confirm};
pub use dialog_card::DialogCard;
pub use dialog::{Dialog, DialogAction, close_dialog, confirm, open_dialog};
pub use fullscreen::{Fullscreen, close_fullscreen, open_fullscreen, request_close_fullscreen};
pub use fuzzy::{filter, fuzzy_score, match_marks, substring_score};
pub use host::{OverlayRoot, root};
pub use palette::{Command, CommandPalette, OpenPalette, bind_keys, on_open_palette, on_palette_query, open_palette};
pub use sheet::{Sheet, close_sheet, open_sheet};
pub use toast::{Toast, toast};

pub use gpui_kit::component::Side;
