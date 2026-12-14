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

/// Valori finali formattati delle serie visibili e margine destro che servono per scriverli; per `version`.
struct Ends {
    version: u64,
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
        if !self.end_labels || self.ends.as_ref().is_some_and(|e| e.version == self.version) {
            return;
        }
        let labels: Vec<(usize, SharedString)> = self
            .visible()
            .filter_map(|(i, s)| s.ys.iter().rev().find(|y| y.is_finite()).map(|&y| (i, SharedString::from(self.y_text(y, None, dec)))))
            .collect();
        let widest = labels.iter().map(|(_, t)| f32::from(text_width(w, ink, t))).fold(0., f32::max);
        self.ends = Some(Ends { version: self.version, labels, margin_r: margin_for(widest, MARGIN_R) });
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

    fn rebuild(&mut self, area: Bounds<Pixels>, xs: &Scale, ys: &Scale) {
        let key = (area, self.version);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
        let built: Vec<Built> = self
            .visible()
            .map(|(index, s)| {
                let tracts = runs(s, xs, ys, w.ceil() as usize);
                let lines = tracts.iter().filter_map(|r| line_path(r, area.origin, w, LINE_WIDTH)).collect();
                let fills = if K::FILL { tracts.iter().filter_map(|r| fill_path(r, area.origin, w, h)).collect() } else { Vec::new() };
                let end = tracts.last().and_then(|r| r.last()).map(|&(x, y)| point(area.origin.x + px(x), area.origin.y + px(y)));
                Built { index, lines, fills, end }
            })
            .collect();
        let mut ends = Vec::new();
        if self.ends.is_some() {
            let at: Vec<(usize, f32)> = built.iter().filter_map(|b| Some((b.index, f32::from(b.end?.y)))).collect();
            let half = END_LINE_H * 0.5;
            let pos = spread(&at.iter().map(|a| a.1).collect::<Vec<_>>(), END_LINE_H, f32::from(area.origin.y) + half, f32::from(area.bottom()) - half);
            ends = at.iter().zip(pos).map(|(a, y)| (a.0, px(y))).collect();
        }
        self.cache = Some(Cache { key, built, ends });
    }

    fn paint(&mut self, b: Bounds<Pixels>, ink: &Ink, m: Motion, w: &mut Window, cx: &mut Context<Self>) {
        if self.frame.is_none_or(|f| f.size != b.size) && self.hover_x.is_some() {
            cx.notify();
        }
        self.frame = Some(b);
        let dec = Labels::get(cx).decimal;
        self.sync_ends(w, ink, dec);
        let area = self.area(b);
        let Some((xs, ys)) = self.scales(area) else { return };
        let p = ink.p;
        draw_axes(w, cx, ink, area, (&xs, &ys), (self.y_step, (self.x_step, if self.x_end.is_some() { X_END_ROOM } else { 0. })), (&|v, st| self.x_text(v, st, dec), &|v, st| self.y_text(v, st, dec)));
        if let Some(t) = &self.x_end {
            text(w, cx, ink, t, point(area.right(), area.bottom() + px(6.)), p.accent, Align::Right);
        }

        self.rebuild(area, &xs, &ys);
        let born = *self.born.get_or_insert_with(Instant::now);
        let t = if cx.reduce_motion() { 1. } else { born.elapsed().as_secs_f32() / m.slow.as_secs_f32() };
        let done = t >= 1.;
        if !done {
            w.request_animation_frame();
        }
        let reveal = if done { 1. } else { m.appear.apply(t).clamp(0., 1.) };
        let clip = Bounds::new(point(area.origin.x, area.origin.y - px(4.)), size(area.size.width * reveal, area.size.height + px(8.)));
        let Some(cache) = &self.cache else { return };
        let (top, bottom) = fill_alpha(cache.built.len());
        w.with_content_mask(Some(ContentMask { bounds: clip }), |w| {
            for built in &cache.built {
                let c = self.series[built.index].color.unwrap_or_else(|| p.series(built.index));
                let gradient = linear_gradient(180., linear_color_stop(c.opacity(top), 0.), linear_color_stop(c.opacity(bottom), 1.));
                for f in &built.fills {
                    w.paint_path(f.clone(), gradient);
                }
            }
            for built in &cache.built {
                let c = self.series[built.index].color.unwrap_or_else(|| p.series(built.index));
                for l in &built.lines {
                    w.paint_path(l.clone(), c);
                }
            }
        });
        if done {
            for built in &cache.built {
                if let Some(e) = built.end {
                    dot(w, e, self.color(built.index, p), p);
                }
            }
        }
        if done && let Some(e) = &self.ends {
            let x = area.right() + px(END_GAP);
            for &(i, y) in &cache.ends {
                if let Some((_, t)) = e.labels.iter().find(|(s, _)| *s == i) {
                    text(w, cx, ink, t, point(x, y - ink.size * 0.65), self.color(i, p), Align::Left);
                }
            }
        }
        if let Some(hx) = self.hover_x {
            let x = area.origin.x + px(xs.to_px(hx));
            crosshair(w, area, x, p.fg3);
            for (i, s) in self.visible() {
                if let Some(v) = value_at(&s.xs, &s.ys, hx) {
                    dot(w, point(x, area.origin.y + px(ys.to_px(v))), self.color(i, p), p);
                }
            }
        }
    }

    /// Scheda del mirino: valore di ogni serie visibile alla x agganciata, a destra del mirino o a sinistra se non c'è posto.
    fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (hx, frame) = (self.hover_x?, self.frame?);
        let (xs, _) = self.scales(self.area(frame))?;
        let dec = Labels::get(cx).decimal;
        let rows: Vec<_> = self
            .visible()
            .filter_map(|(i, s)| Some((self.color(i, p), s.name.clone(), self.y_text(value_at(&s.xs, &s.ys, hx)?, None, dec))))
            .collect();
        if rows.is_empty() {
            return None;
        }
        let sx = MARGIN_L + xs.to_px(hx);
        Some(floating(card(self.x_text(hx, None, dec), rows, p, mono), sx, 12., MARGIN_T + 6., frame.size.width, true, cx))
    }
}

impl<K: Kind> Render for Chart<K> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let id = cx.entity_id();
        if self.series.iter().all(|s| s.is_empty()) {
            return empty_view(self.empty.as_ref(), id, cx);
        }
        let me = cx.entity();
        let leave = cx.entity();
        let ink = Ink { p: &p, font: font(k.theme.fonts.mono), size: k.theme.type_scale.small.size };
        let (ink_font, ink_size) = (ink.font.clone(), ink.size);
        let shown = self.series.iter().enumerate().filter(|(_, ser)| ser.in_legend);
        let items = shown.clone().map(|(i, ser)| (ser.name.clone(), self.color(i, &p), self.hidden[i]));
        let legend = legend(items, shown.map(|(i, _)| i), id, &p, s.r_sm, window, cx, Self::toggle_series);
        div()
            .probe(|| shared::figure_probe(self.series.iter().map(|s| &s.name), cx))
            .w_full()
            .map(|d| match self.height {
                Some(h) => d.h(h.pixels(&k.theme.space)),
                None => d.h_full(),
            })
            .flex()
            .flex_col()
            .gap_1()
            .when(self.legend, |d| d.child(legend))
            .child(
                div()
                    .id(("kosmos-chart", id))
                    .relative()
                    .flex_1()
                    .min_h(px(80.))
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| this.hover_at(e.position, cx)))
                    .on_hover(move |inside, _, cx| {
                        if !*inside {
                            leave.update(cx, |c, cx| {
                                if c.hover_x.take().is_some() {
                                    cx.notify();
                                }
                            });
                        }
                    })
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |b, _, w, cx| {
                                let ink = Ink { p: &p, font: ink_font.clone(), size: ink_size };
                                me.update(cx, |c, cx| c.paint(b, &ink, m, w, cx));
                            },
                        )
                        .absolute()
                        .size_full(),
                    )
                    .children(self.tooltip(&p, k.theme.fonts.mono, cx)),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests;
