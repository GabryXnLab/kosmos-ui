//! Dati di un grafico: serie e intervalli.

use std::sync::Arc;

use gpui_kit::{Hsla, SharedString};

/// Intervallo `(min, max)` in unità dei dati.
pub type Range = (f64, f64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeriesStyle {
    Line,
    Scatter,
    Step,
}

/// Una serie: `xs` ordinati in modo crescente; un NaN in `ys` interrompe la linea.
#[derive(Clone, Debug)]
pub struct Series {
    pub name: SharedString,
    pub xs: Arc<[f64]>,
    pub ys: Arc<[f64]>,
    pub style: SeriesStyle,
    /// Sostituisce il colore preso dalla palette per indice.
    pub color: Option<Hsla>,
    /// Spessore del tratto in pixel (1,5 se assente).
    pub width: Option<f32>,
    pub dashed: bool,
    /// Etichetta accanto a ogni punto di una serie `Scatter`.
    pub point_label: Option<SharedString>,
    /// Falso: la serie non compare nella legenda.
    pub in_legend: bool,
}

impl Series {
    pub fn new(name: impl Into<SharedString>, xs: impl Into<Arc<[f64]>>, ys: impl Into<Arc<[f64]>>) -> Self {
        Self { name: name.into(), xs: xs.into(), ys: ys.into(), style: SeriesStyle::Line, color: None, width: None, dashed: false, point_label: None, in_legend: true }
    }

    pub fn style(mut self, s: SeriesStyle) -> Self {
        self.style = s;
        self
    }

    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }

    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    pub fn point_label(mut self, l: impl Into<SharedString>) -> Self {
        self.point_label = Some(l.into());
        self
    }

    pub fn unlisted(mut self) -> Self {
        self.in_legend = false;
        self
    }

    /// Numero di punti usabili (le due colonne possono avere lunghezze diverse).
    pub fn len(&self) -> usize {
        self.xs.len().min(self.ys.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Margini interni dell'area di tracciamento, in pixel: lasciano posto alle etichette degli assi.
pub const MARGIN_LEFT: f32 = 58.;
pub const MARGIN_RIGHT: f32 = 14.;
pub const MARGIN_TOP: f32 = 22.;
pub const MARGIN_BOTTOM: f32 = 40.;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_margin_fits_ticks_and_x_label() {
        // riga dei tick a +5, etichetta dell'asse a +5 + 1,5 righe, altezza riga 1,3 × corpo (text_sm = 12,5)
        let corpo = 12.5;
        assert!(MARGIN_BOTTOM >= 5. + corpo * 1.5 + corpo * 1.3, "etichetta x mozzata");
    }

    #[test]
    fn defaults_and_builders() {
        let s = Series::new("a", vec![0.], vec![1.]);
        assert!(s.in_legend && s.color.is_none() && !s.dashed && s.width.is_none());
        let s = s.dashed().width(2.).unlisted().point_label("a");
        assert!(s.dashed && !s.in_legend && s.width == Some(2.) && s.point_label.is_some());
    }
}
