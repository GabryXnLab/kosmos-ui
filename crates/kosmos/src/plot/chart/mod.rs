//! `AreaChart` e `LineChart`: grafici per cruscotti (più serie, assi 1-2-5 con etichette `fg2`, mirino con scheda al
//! passaggio, legenda che accende e spegne le serie, ingresso animato, stato vuoto). Il disegno è dentro `plot/` e
//! riusa tacche, decimazione e testo del `Plot` scientifico; i path si costruiscono quando cambiano dati o dimensioni.

pub mod arcs;
mod beside;
mod axes;
pub mod band;
pub mod band_geom;
pub mod bars;
pub mod bars_geom;
mod bars_marks;
pub mod ends_geom;
pub(crate) mod gaps;
pub mod geom;
pub mod graph;
pub mod graph_geom;
pub mod heat;
pub mod heat_geom;
pub mod net;
pub mod paths;
pub mod radar;
pub mod radar_geom;
pub mod round;
pub mod rounds;
pub(crate) mod shared;
pub mod spark_geom;
mod view;

use std::marker::PhantomData;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use self::axes::{MARGIN_L, MARGIN_R, MARGIN_T, crosshair, dot, draw_axes, inner_area_r};
use self::ends_geom::{END_GAP, margin_for, spread};
use self::geom::{Scale, extent, nice_domain, runs, snap_x, value_at};
use self::paths::{Built, fill_path, line_path};
use super::metric::metric_text;
use super::render::{Align, Ink, text, text_width};
use super::series::{Range, Series};
use super::ticks::format_tick_in;
use self::shared::{Empty, card, empty_view, floating, legend};
use crate::inspect::Inspect;
use crate::modules::Extent;
use crate::{Kosmos, Labels, Motion, Palette};

const LINE_WIDTH: f32 = 2.25;
/// Altezza riservata a un'etichetta di fine serie (corpo × interlinea).
const END_LINE_H: f32 = 16.;
/// Opacità della tinta in cima all'area e sulla linea di base (stesse del mockup: .32 → .02).
const FILL_TOP: f32 = 0.32;
const FILL_BOTTOM: f32 = 0.02;
/// Spazio a destra riservato all'etichetta di fine asse: le tacche x più vicine non si scrivono.
const X_END_ROOM: f32 = 44.;

/// Opacità (alto, basso) del riempimento con `n` serie: oltre due si alleggerisce perché non si impasti.
pub(super) fn fill_alpha(n: usize) -> (f32, f32) {
    if n <= 2 { (FILL_TOP, FILL_BOTTOM) } else { (FILL_TOP / (n - 1) as f32, 0.) }
}

/// Varianti del grafico: con o senza area sotto la linea.
pub trait Kind: 'static {
    const FILL: bool;
}

pub struct Area;
pub struct Line;
impl Kind for Area {
    const FILL: bool = true;
}
impl Kind for Line {
    const FILL: bool = false;
}

/// Grafico ad aree con gradiente; asse y da zero.
pub type AreaChart = Chart<Area>;
/// Grafico a linee; asse y sui dati.
pub type LineChart = Chart<Line>;

type Fmt = Rc<dyn Fn(f64) -> String>;
struct Cache {
    key: (Bounds<Pixels>, u64),
    built: Vec<Built>,
    /// Etichette di fine serie: `(serie, centro verticale in finestra)`, già distanziate.
    ends: Vec<(usize, Pixels)>,
}

/// Valori finali formattati delle serie visibili e margine destro che servono per scriverli; per `version`, separatore
/// decimale, carattere e corpo.
struct Ends {
    key: (u64, char, SharedString, Pixels),
    labels: Vec<(usize, SharedString)>,
    margin_r: f32,
}

/// Vista con stato: si crea una volta (`cx.new(|_| AreaChart::new().series(..))`) e si mette come figlio di un
/// contenitore con **altezza fissa**; `set_series` aggiorna i dati.
pub struct Chart<K: Kind> {
    series: Vec<Series>,
    hidden: Vec<bool>,
    x_fmt: Option<Fmt>,
    y_fmt: Option<Fmt>,
    height: Option<Extent>,
    y_fixed: Option<Range>,
    y_step_set: Option<f64>,
    x_step: Option<f64>,
    end_labels: bool,
    gaps: bool,
    x_time: bool,
    x_end: Option<SharedString>,
    legend: bool,
    ends: Option<Ends>,
    empty: Option<Empty>,
    version: u64,
    view: Option<(Range, Range)>,
    /// Passo delle tacche y quando il dominio viene dai dati (gli estremi sono tacche).
    y_step: Option<f64>,
    hover_x: Option<f64>,
    frame: Option<Bounds<Pixels>>,
    cache: Option<Cache>,
    born: Option<Instant>,
    kind: PhantomData<K>,
}

impl<K: Kind> Default for Chart<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Kind> Chart<K> {
    pub fn new() -> Self {
        Self {
            series: Vec::new(),
            hidden: Vec::new(),
            x_fmt: None,
            y_fmt: None,
            height: None,
            y_fixed: None,
            y_step_set: None,
            x_step: None,
            end_labels: false,
            gaps: false,
            x_time: false,
            x_end: None,
            legend: true,
            ends: None,
            empty: None,
            version: 0,
            view: None,
            y_step: None,
            hover_x: None,
            frame: None,
            cache: None,
            born: None,
            kind: PhantomData,
        }
    }

    /// Serie (`xs` crescenti, NaN = interruzione); la tinta è `Palette::series(i)` salvo `Series::color`.
    pub fn series(mut self, series: Vec<Series>) -> Self {
        self.load(series);
        self
    }

    /// Testo di una tacca o di un valore dell'asse x (date, nomi): senza, numeri all'italiana.
    pub fn x_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.x_fmt = Some(Rc::new(f));
        self
    }

    /// Asse x in secondi, tacche su ore e minuti.
    pub fn x_time(mut self) -> Self {
        self.x_time = true;
        self
    }

    /// Fascia dove manca la misura (NaN).
    pub fn gaps(mut self) -> Self {
        self.gaps = true;
        self
    }

    /// Come `x_format`, per l'asse y e per i valori della scheda.
    pub fn y_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.y_fmt = Some(Rc::new(f));
        self
    }

    /// Intervallo fisso dell'asse y (es. 0..100 per le percentuali) invece di quello dei dati.
    pub fn y_domain(mut self, lo: f64, hi: f64) -> Self {
        self.y_fixed = Some((lo, hi));
        self.recompute();
        self
    }

    /// Passo imposto delle tacche dell'asse x (es. `14.` per tacche ogni due settimane con x in giorni).
    pub fn x_step(mut self, step: f64) -> Self {
        self.x_step = Some(step).filter(|s| *s > 0.);
        self
    }

    /// Passo imposto delle tacche dell'asse y (es. `25.` con 0..100 dà 0, 25, 50, 75, 100).
    pub fn y_step(mut self, step: f64) -> Self {
        self.y_step_set = Some(step).filter(|s| *s > 0.);
        self.recompute();
        self
    }

    /// A destra dell'ultimo punto di ogni serie visibile, il valore finale (`y_format`) nel colore della serie, in mono;
    /// le etichette vicine si distanziano in verticale e il margine destro del grafico fa loro posto.
    pub fn end_labels(mut self) -> Self {
        self.end_labels = true;
        self
    }

    /// Etichetta in `accent` sull'estremo destro dell'asse X (per esempio «oggi»), sulla riga delle tacche.
    pub fn x_end_label(mut self, t: impl Into<SharedString>) -> Self {
        self.x_end = Some(t.into());
        self
    }

    /// Altezza da token (`Extent::Units(60)` = 240 px, uguale in ogni densità): senza, il grafico riempie il contenitore,
    /// che deve averne una. Nel prelude, senza `Frame` né `px`.
    pub fn height(mut self, h: impl Into<Extent>) -> Self {
        self.height = Some(h.into());
        self
    }

    /// Nasconde la legenda interna (cliccabile): il grafico usa tutta l'altezza e la legenda sta altrove, per esempio come
    /// `Pill` nell'intestazione della card, che chiama `toggle_series`.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.legend = show;
        self
    }

    /// Stato vuoto, mostrato quando nessuna serie ha punti: titolo, spiegazione e un'azione (`label`, `on_action`).
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    /// Mirino fisso sulla x più vicina a `x` (un punto scelto dall'app; il passaggio del mouse lo sposta).
    pub fn crosshair(mut self, x: f64) -> Self {
        self.hover_x = Some(x);
        self
    }

    pub fn set_series(&mut self, series: Vec<Series>, cx: &mut Context<Self>) {
        self.load(series);
        cx.notify();
    }

    /// Accende o spegne una serie (la legenda lo fa con un clic).
    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(h) = self.hidden.get_mut(i) {
            *h = !*h;
            self.version += 1;
            self.hover_x = None;
            self.recompute();
            cx.notify();
        }
    }

    pub fn hidden(&self) -> &[bool] {
        &self.hidden
    }

    fn load(&mut self, series: Vec<Series>) {
        self.hidden.resize(series.len(), false);
        self.series = series;
        self.version += 1;
        self.hover_x = None;
        self.recompute();
    }

    /// Dominio degli assi dalle serie visibili; senza serie visibili resta quello di prima.
    fn recompute(&mut self) {
        let visible = || self.series.iter().zip(&self.hidden).filter(|(_, h)| !**h).map(|(s, _)| s);
        let (Some(xr), yr) = (extent(visible().flat_map(|s| s.xs.iter().copied())), extent(visible().flat_map(|s| s.ys.iter().copied()))) else {
            return;
        };
        let x = if xr.0 == xr.1 { (xr.0 - 1., xr.1 + 1.) } else { xr };
        let data = yr.map(|(lo, hi)| nice_domain(if K::FILL { lo.min(0.) } else { lo }, if K::FILL { hi.max(0.) } else { hi }, 5));
        match (self.y_fixed, data) {
            (Some(y), _) => (self.view, self.y_step) = (Some((x, y)), self.y_step_set),
            (None, Some((y, step))) => (self.view, self.y_step) = (Some((x, y)), self.y_step_set.or(Some(step).filter(|s| *s > 0.))),
            (None, None) => {}
        }
    }

    fn scales(&self, area: Bounds<Pixels>) -> Option<(Scale, Scale)> {
        let (xr, yr) = self.view?;
        let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
        Some((Scale { data: xr, px: (0., w) }, Scale { data: yr, px: (h, 0.) }))
    }

    fn area(&self, b: Bounds<Pixels>) -> Bounds<Pixels> {
        inner_area_r(b, self.ends.as_ref().map_or(MARGIN_R, |e| e.margin_r))
    }

    /// Valori finali e margine destro: si rifanno solo se cambiano serie visibili o dati.
    fn sync_ends(&mut self, w: &mut Window, ink: &Ink, dec: char) {
        let key = (self.version, dec, ink.font.family.clone(), ink.size);
        if !self.end_labels || self.ends.as_ref().is_some_and(|e| e.key == key) {
            return;
        }
        let labels: Vec<(usize, SharedString)> = self
            .visible()
            .filter_map(|(i, s)| s.ys.iter().rev().find(|y| y.is_finite()).map(|&y| (i, SharedString::from(self.y_text(y, None, dec)))))
            .collect();
        let widest = labels.iter().map(|(_, t)| f32::from(text_width(w, ink, t))).fold(0., f32::max);
        self.ends = Some(Ends { key, labels, margin_r: margin_for(widest, MARGIN_R) });
    }

    fn visible(&self) -> impl Iterator<Item = (usize, &Series)> {
        self.series.iter().enumerate().filter(|(i, _)| !self.hidden[*i])
    }

    fn hover_at(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let area = self.frame.map(|f| self.area(f));
        let hit = area.filter(|a| a.contains(&pos)).and_then(|a| {
            let (xs, _) = self.scales(a)?;
            let all: Vec<&[f64]> = self.visible().map(|(_, s)| &s.xs[..]).collect();
            snap_x(&all, xs.to_data(f32::from(pos.x - a.origin.x)))
        });
        if hit != self.hover_x {
            self.hover_x = hit;
            cx.notify();
        }
    }

    fn color(&self, i: usize, p: &Palette) -> Hsla {
        self.series[i].color.unwrap_or_else(|| p.series(i))
    }

    fn x_text(&self, v: f64, step: Option<f64>, dec: char) -> String {
        match (&self.x_fmt, step) {
            (Some(f), _) => f(v),
            (None, _) if self.x_time => gaps::time_label(v),
            (None, Some(step)) => format_tick_in(v, step, dec),
            (None, None) => metric_text(Some(v), dec),
        }
    }

    fn y_text(&self, v: f64, step: Option<f64>, dec: char) -> String {
        match (&self.y_fmt, step) {
            (Some(f), _) => f(v),
            (None, Some(step)) => format_tick_in(v, step, dec),
            (None, None) => metric_text(Some(v), dec),
        }
    }
}

#[cfg(test)]
mod env_tests;
#[cfg(test)]
mod tests;
