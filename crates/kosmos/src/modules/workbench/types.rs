//! Tipi dei risultati del banco: passaggi, viste, schede e letture.

use gpui_kit::*;

use crate::labels::WorkbenchLabels;
use crate::{DataTable, MetricTile, PlotState, Tone};

/// Un passaggio di calcolo. `badge` è una pillola libera accanto al titolo; `verified` è l'esito della verifica
/// numerica (`None` = non richiesta) e, senza `badge`, si disegna come pillola coi testi di `WorkbenchLabels`.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub title: SharedString,
    pub detail: SharedString,
    pub verified: Option<bool>,
    pub badge: Option<(SharedString, Tone)>,
}

impl Step {
    pub fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Self {
        Self { title: title.into(), detail: detail.into(), verified: None, badge: None }
    }

    /// Pillola accanto al titolo, con il testo e il tono scelti dall'app (vince su `verified`).
    pub fn badge(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
        self.badge = Some((text.into(), tone));
        self
    }

    /// Comodità: pillola «verificato» (ok) o «non verificato» (avviso) coi testi di `WorkbenchLabels`.
    pub fn verified(mut self, ok: bool) -> Self {
        self.verified = Some(ok);
        self
    }
}

pub enum ResultView {
    Plot(Entity<PlotState>),
    Table(Entity<DataTable>),
    Steps(Vec<Step>),
    Custom(AnyView),
}

impl ResultView {
    /// Tabella già pronta di stringhe con intestazioni (scheda `Tabella`); per dati numerici o grandi un `DataTable` proprio.
    pub fn strings<H: Into<SharedString>, T: Into<SharedString>>(headers: impl IntoIterator<Item = H>, rows: Vec<Vec<T>>, window: &mut Window, cx: &mut App) -> Self {
        Self::Table(cx.new(|cx| DataTable::from_strings(headers, rows, window, cx)))
    }

    pub(super) fn default_title(&self, l: &WorkbenchLabels) -> SharedString {
        match self {
            Self::Plot(_) => l.tab_plot.clone(),
            Self::Table(_) => l.tab_table.clone(),
            Self::Steps(_) => l.tab_steps.clone(),
            Self::Custom(_) => l.tab_result.clone(),
        }
    }

    /// Scheda con titolo proprio al posto di quello di default.
    pub fn titled(self, title: impl Into<SharedString>) -> ResultTab {
        ResultTab { title: Some(title.into()), view: self }
    }
}

pub struct ResultTab {
    /// `None` = il titolo del tipo di vista, da `WorkbenchLabels`.
    pub title: Option<SharedString>,
    pub view: ResultView,
}

impl From<ResultView> for ResultTab {
    fn from(view: ResultView) -> Self {
        Self { title: None, view }
    }
}

/// Lettura sopra il risultato; senza `value` né `text` è il valore ignoto («—»). L'unità si vede accanto al valore.
#[derive(Clone, Debug, PartialEq)]
pub struct Readout {
    pub label: SharedString,
    pub value: Option<f64>,
    /// Valore testuale o simbolico: se c'è, sta al posto del numero.
    pub text: Option<SharedString>,
    pub unit: SharedString,
}

impl Readout {
    pub fn new(label: impl Into<SharedString>, value: Option<f64>, unit: impl Into<SharedString>) -> Self {
        Self { label: label.into(), value, text: None, unit: unit.into() }
    }

    /// Lettura testuale («verificato», «min (−1, −1/e)»); testo vuoto = ignoto.
    pub fn text(label: impl Into<SharedString>, text: impl Into<SharedString>, unit: impl Into<SharedString>) -> Self {
        Self { label: label.into(), value: None, text: Some(text.into()), unit: unit.into() }
    }

    pub(super) fn tile(&self) -> MetricTile {
        match &self.text {
            Some(t) => MetricTile::text(self.label.clone(), t.clone(), self.unit.clone()),
            None => MetricTile::new(self.label.clone(), self.value, self.unit.clone()),
        }
    }
}

