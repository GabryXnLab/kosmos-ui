//! Misure dell'orologio del blocco della proposta «respiro» (`.lock-clock` del mockup approvato).

use gpui_kit::{Pixels, px};

use super::WidthClass;

/// Corpo delle cifre per classe di larghezza della finestra.
pub(crate) fn clock_size(class: WidthClass) -> Pixels {
    match class {
        WidthClass::Narrow => px(86.),
        WidthClass::Medium => px(136.),
        WidthClass::Wide => px(116.),
    }
}

/// Larghezza di ogni cifra, in em: l'avanzamento `tnum` di Geist SemiBold (624 unità su 1000). Fissata nel riquadro,
/// così l'ora non si sposta nemmeno con un font senza cifre tabulari.
pub(crate) const CLOCK_DIGIT: f32 = 0.624;
/// Spaziatura fra i glifi, in em, da togliere dopo ciascuno (GPUI non ha `letter-spacing`).
pub(crate) const CLOCK_TRACKING: f32 = 0.05;
/// Interlinea sul corpo.
pub(crate) const CLOCK_LINE: f32 = 0.94;
