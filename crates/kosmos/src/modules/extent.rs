//! Misure fisse delle primitive di layout (CONTRATTI §C2, A-02b): mai pixel liberi, ma un passo di [`Spacing`] o un
//! numero di passi della griglia di 4 px (`Space::s1`, uguale in ogni tema).

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Space, Spacing};

/// Misura fissa. Per [`Frame`](crate::Frame) e per `w`/`h`/`min_*`/`max_*` di ogni primitiva.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extent {
    /// Un passo della scala di spaziatura, nella densità del tema (`Spacing::S12` = 48 px comodo, 40 compatto).
    Step(Spacing),
    /// `n` passi della griglia di 4 px, uguale in ogni densità: `Units(55)` = 220 px.
    Units(u16),
}

impl From<Spacing> for Extent {
    fn from(s: Spacing) -> Self {
        Self::Step(s)
    }
}

impl Extent {
    pub(crate) fn pixels(self, sp: &Space) -> Pixels {
        match self {
            Self::Step(s) => sp.at(s),
            Self::Units(n) => sp.s1 * f32::from(n),
        }
    }
}

/// Le misure scelte su una primitiva: larghezza, altezza, minimi, massimi, proporzione e ritaglio.
#[derive(Default)]
pub(crate) struct Measure {
    pub(crate) w: Option<Extent>,
    pub(crate) h: Option<Extent>,
    pub(crate) min_w: Option<Extent>,
    pub(crate) min_h: Option<Extent>,
    pub(crate) max_w: Option<Extent>,
    pub(crate) max_h: Option<Extent>,
    pub(crate) ratio: Option<f32>,
    pub(crate) clip: bool,
}

impl Measure {
    pub(crate) fn apply(&self, mut d: Div, sp: &Space) -> Div {
        let at = |e: Option<Extent>| e.map(|e| e.pixels(sp));
        if let Some(v) = at(self.w) {
            d = d.w(v);
        }
        if let Some(v) = at(self.h) {
            d = d.h(v);
        }
        if let Some(v) = at(self.min_w) {
            d = d.min_w(v);
        }
        if let Some(v) = at(self.min_h) {
            d = d.min_h(v);
        }
        if let Some(v) = at(self.max_w) {
            d = d.max_w(v);
        }
        if let Some(v) = at(self.max_h) {
            d = d.max_h(v);
        }
        if let Some(r) = self.ratio {
            d = d.aspect_ratio(r);
        }
        if self.clip { d.overflow_hidden() } else { d }
    }
}
