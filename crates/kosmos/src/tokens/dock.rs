//! Misure del dock della home ([`crate::touch::HomeDock`]) per classe di larghezza, dal mockup approvato di Pneuma.

use gpui_kit::{Pixels, Size, px, size};

use super::{AppMetrics, WidthClass};

/// Misure del dock della home in una classe di larghezza.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeDockMetrics {
    /// Lato dell'icona di un elemento: chi la disegna la fa di questa misura. È [`AppMetrics::dock_icon`].
    pub icon: Pixels,
    /// Margine interno sopra e sotto, senza il filo del bordo.
    pub pad_y: Pixels,
    /// Margine interno ai lati, senza il filo del bordo.
    pub pad_x: Pixels,
    /// Distanza fra gli elementi e dal separatore (sul telefono è la minima: lo spazio che avanza si distribuisce).
    pub gap: Pixels,
    /// Il filo che divide le preferite dalle recenti.
    pub separator: Size<Pixels>,
}

impl HomeDockMetrics {
    pub fn of(class: WidthClass) -> Self {
        let (pad_y, pad_x, gap) = match class {
            WidthClass::Narrow => (10., 14., 8.),
            WidthClass::Medium => (14., 26., 20.),
            WidthClass::Wide => (12., 24., 18.),
        };
        Self { icon: AppMetrics::of(class).dock_icon, pad_y: px(pad_y), pad_x: px(pad_x), gap: px(gap), separator: size(px(1.), px(42.)) }
    }
}
