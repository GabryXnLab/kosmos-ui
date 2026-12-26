//! Classi di larghezza: stretta, media, larga. Funzione pura della misura, uguale su telefono, tablet e finestra.

use gpui_kit::{Pixels, Window, px};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidthClass {
    /// Sotto 600 px.
    Narrow,
    /// Da 600 a 900 px compresi.
    Medium,
    /// Oltre 900 px.
    Wide,
}

impl WidthClass {
    pub fn of(width: Pixels) -> Self {
        if width < px(600.) {
            Self::Narrow
        } else if width <= px(900.) {
            Self::Medium
        } else {
            Self::Wide
        }
    }

    /// La classe della finestra (non del contenitore: per quello si passa a [`WidthClass::of`] la misura sua).
    pub fn of_window(window: &Window) -> Self {
        Self::of(window.viewport_size().width)
    }
}

/// Larghezza massima della pillola di ricerca sotto la classe larga; in orizzontale riempie la sua colonna.
pub(crate) const SEARCH_MAX_W: Pixels = px(600.);

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::WidthClass::{self, Medium, Narrow, Wide};

    #[test]
    fn boundaries() {
        for (w, class) in [(0., Narrow), (599.9, Narrow), (600., Medium), (900., Medium), (900.1, Wide), (4000., Wide)] {
            assert_eq!(WidthClass::of(px(w)), class, "{w}");
        }
    }
}
