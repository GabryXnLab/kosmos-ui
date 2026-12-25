//! Modalità istogramma di `BarChart`: classi contigue, tono di stato da una classe in poi e marcatore su una posizione
//! categoriale frazionaria (il p95). Le classi le calcola il chiamante: qui sono categorie come le altre.

use gpui_kit::*;

use super::super::bars_geom::Layout;
use super::{BarChart, marks};
use crate::plot::render::{Align, Ink};
use crate::{Palette, Tone};

#[derive(Default)]
pub(super) struct Hist {
    pub(super) on: bool,
    tone_from: Option<(usize, Tone)>,
    marker: Option<(f64, SharedString)>,
}

impl Hist {
    /// Tinta della categoria `cat` se cade dalla classe di `tone_from` in poi.
    pub(super) fn tone(&self, cat: usize, p: &Palette) -> Option<Hsla> {
        self.tone_from.filter(|(from, _)| cat >= *from).map(|(_, t)| t.color(p))
    }

    /// Dove sta l'etichetta della categoria `c` sull'asse: sul bordo sinistro della classe (istogramma: le etichette
    /// sono i limiti inferiori) o al centro.
    pub(super) fn label_at(&self, lay: &Layout, c: usize) -> f32 {
        if self.on { lay.at(c as f64) } else { lay.at(c as f64 + 0.5) }
    }

    /// Il marcatore tratteggiato in `fg2`, perpendicolare all'asse delle categorie, col suo nome.
    pub(super) fn paint_marker(&self, w: &mut Window, cx: &mut App, ink: &Ink, area: Bounds<Pixels>, lay: &Layout, vertical: bool) {
        if let Some((at, name)) = &self.marker {
            marks::reference(w, cx, ink, area, !vertical, (lay.at(*at), Tone::Neutral.color(ink.p)), (name, Align::Center));
        }
    }
}

impl BarChart {
    /// Istogramma: barre contigue (1 px fra una classe e l'altra), piene, con le etichette sul bordo sinistro di ogni
    /// classe. Le classi, anche non uniformi, le dà il chiamante come categorie (`categories(["40", "60", ..])`).
    pub fn histogram(mut self) -> Self {
        self.hist.on = true;
        self.cache = None;
        self
    }

    /// Le barre dalla categoria `from` in poi (comprese) prendono il colore del tono di stato `tone`, per tutte le
    /// serie: la coda lenta di un istogramma della latenza in `Tone::Warn`.
    pub fn tone_from(mut self, from: usize, tone: Tone) -> Self {
        self.hist.tone_from = Some((from, tone));
        self
    }

    /// Linea tratteggiata perpendicolare all'asse delle categorie a una posizione frazionaria `at` in unità di
    /// categoria (0 inizio della prima, 1 inizio della seconda: un p95 a 6,2 classi), col suo nome sopra.
    pub fn marker(mut self, at: f64, name: impl Into<SharedString>) -> Self {
        self.hist.marker = Some((at, name.into()));
        self
    }
}
