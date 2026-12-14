use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, Tone, TypeStyled};

/// Tono del testo dai token, senza colori nelle schermate: `div().text_dim(cx).child("nota")`.
/// Implementato per ogni elemento con stili (`div`, `Stateful<Div>`, ...).
pub trait TextTone: Styled + Sized {
    /// Testo secondario: `fg2`.
    fn text_dim(self, cx: &App) -> Self {
        self.text_color(Kosmos::get(cx).palette().fg2)
    }

    /// Testo terziario (etichette, ignoto): `fg3`.
    fn text_faint(self, cx: &App) -> Self {
        self.text_color(Kosmos::get(cx).palette().fg3)
    }

    /// Colore di stato dal tono (`Tone::Ok`, `Warn`, `Err`…): per un numero che ha un significato. `Tone::Neutral` è `fg2`.
    fn text_tone(self, tone: Tone, cx: &App) -> Self {
        self.text_color(tone.color(Kosmos::get(cx).palette()))
    }

    /// Nota: `fg3` in corpo piccolo (`text_sm`).
    fn text_note(self, cx: &App) -> Self {
        let k = Kosmos::get(cx);
        self.text_color(k.palette().fg3).type_style(k.theme.type_scale.small, None)
    }
}

impl<T: Styled + Sized> TextTone for T {}
