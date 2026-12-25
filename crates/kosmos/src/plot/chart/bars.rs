//! `BarChart`: barre affiancate o impilate, verticali o orizzontali, con le stesse tacche 1-2-5, legenda, scheda al
//! passaggio, ingresso animato e stato vuoto dei grafici ad aree. Rettangoli in cache: il fotogramma disegna e basta.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

mod histogram;
mod tooltip;

use super::bars_marks as marks;
pub(super) use super::bars_marks::margins;
use super::bars_geom::{Layout, Mode, Rect, Span, grow, histogram_layout, label_step, layout, rect, stack, value_extent};
use super::geom::{Scale, nice_domain, ticks_every};
use super::shared::{Empty, empty_view, legend};
use crate::plot::metric::metric_text;
use crate::plot::render::{Align, Ink, text};
use crate::plot::series::Range;
use crate::plot::ticks::{format_tick_in, nice_ticks, tick_step};
use crate::inspect::Inspect;
use crate::{Kosmos, Labels, Motion, Palette, Tone};

const TICK_GAP: f32 = 44.;
const STACK_GAP: f32 = 2.;
/// Altezza del segnaposto di un valore a zero.
const STUB: f32 = 3.;
/// Spazio minimo fra due etichette dell'asse delle categorie.
const LABEL_GAP: f32 = 10.;

/// Una serie di barre: un valore per categoria.
#[derive(Clone, Debug)]
pub struct Bars {
    pub name: SharedString,
    pub values: Vec<f64>,
    pub color: Option<Hsla>,
}

impl Bars {
    pub fn new(name: impl Into<SharedString>, values: impl Into<Vec<f64>>) -> Self {
        Self { name: name.into(), values: values.into(), color: None }
    }

    /// Sostituisce la tinta presa da `Palette::series(i)`.
    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }
}

pub(super) struct Placed {
    pub(super) series: usize,
    pub(super) cat: usize,
    pub(super) rect: Rect,
    pub(super) radius: f32,
}

pub(super) struct Cache {
    pub(super) key: (Bounds<Pixels>, u64),
    pub(super) bars: Vec<Placed>,
}

type Fmt = Rc<dyn Fn(f64) -> String>;
type LabelFmt = Rc<dyn Fn(usize, f64) -> String>;

/// Barre: vista con stato come `AreaChart`, `cx.new(|_| BarChart::new().categories([..]).series(vec![Bars::new(..)]))` in un
/// contenitore con **altezza fissa**. Affiancate di default; `.stacked()`, `.horizontal()`.
pub struct BarChart {
    cats: Vec<SharedString>,
    series: Vec<Bars>,
    pub(super) hidden: Vec<bool>,
    mode: Mode,
    vertical: bool,
    labels: bool,
    label_fmt: Option<LabelFmt>,
    fmt: Option<Fmt>,
    y_fixed: Option<Range>,
    reference: Option<(f64, SharedString)>,
    ref_tone: Tone,
    sub: Vec<SharedString>,
    zero_stub: bool,
    unmeasured: bool,
    highlight: Option<usize>,
    hist: histogram::Hist,
    empty: Option<Empty>,
    spans: Vec<Vec<Span>>,
    pub(super) view: Option<(Range, Option<f64>)>,
    version: u64,
    hover: Option<usize>,
    frame: Option<Bounds<Pixels>>,
    pub(super) cache: Option<Cache>,
    /// Fine di ogni categoria col suo testo, preparati una volta (non a ogni fotogramma); si invalidano con dati o formato.
    end_text: Option<(char, Vec<(f64, String)>)>,
    born: Option<Instant>,
}

impl Default for BarChart {
    fn default() -> Self {
        Self::new()
    }
}

fn inner_area(b: Bounds<Pixels>, vertical: bool, reference: bool, sub: bool) -> Bounds<Pixels> {
    let (l, r, t, bt) = margins(vertical, reference, sub);
    Bounds::new(point(b.origin.x + px(l), b.origin.y + px(t)), size((b.size.width - px(l + r)).max(px(1.)), (b.size.height - px(t + bt)).max(px(1.))))
}

impl BarChart {
    pub fn new() -> Self {
        Self {
            cats: Vec::new(),
            series: Vec::new(),
            hidden: Vec::new(),
            mode: Mode::Grouped,
            vertical: true,
            labels: false,
            label_fmt: None,
            fmt: None,
            y_fixed: None,
            reference: None,
            ref_tone: Tone::Highlight,
            sub: Vec::new(),
            zero_stub: false,
            unmeasured: false,
            highlight: None,
            hist: Default::default(),
            empty: None,
            spans: Vec::new(),
            view: None,
            version: 0,
            hover: None,
            frame: None,
            cache: None,
            end_text: None,
            born: None,
        }
    }

    /// Nomi delle categorie (giorni, materie) sull'asse delle categorie.
    pub fn categories(mut self, cats: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.cats = cats.into_iter().map(Into::into).collect();
        self.recompute();
        self
    }

    pub fn series(mut self, series: Vec<Bars>) -> Self {
        self.load(series);
        self
    }

    /// Le serie si sovrappongono in un'unica barra per categoria.
    pub fn stacked(mut self) -> Self {
        self.mode = Mode::Stacked;
        self.recompute();
        self
    }

    /// Barre orizzontali: categorie in verticale, valori in orizzontale.
    pub fn horizontal(mut self) -> Self {
        self.vertical = false;
        self
    }

    /// Il valore (totale se impilate) in cima a ogni barra.
    pub fn value_labels(mut self) -> Self {
        self.labels = true;
        self
    }

    /// Come [`Self::value_labels`], ma il testo in cima a ogni barra lo dà il chiamante: `f(categoria, fine)` con `fine` il
    /// totale (impilate) o la barra più alta (affiancate), per esempio una percentuale calcolata sui suoi dati. Il testo
    /// si prepara una volta per dati, non a ogni fotogramma.
    pub fn value_labels_with(mut self, f: impl Fn(usize, f64) -> String + 'static) -> Self {
        self.labels = true;
        self.label_fmt = Some(Rc::new(f));
        self.end_text = None;
        self
    }

    /// Testo dei valori su asse, etichette e scheda.
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.fmt = Some(Rc::new(f));
        self.end_text = None;
        self
    }

    /// Intervallo fisso dell'asse dei valori invece di quello dei dati.
    pub fn value_domain(mut self, lo: f64, hi: f64) -> Self {
        self.y_fixed = Some((lo, hi));
        self.recompute();
        self
    }

    /// Linea tratteggiata a un valore (la media, un obiettivo) con il suo nome.
    pub fn reference(mut self, value: f64, name: impl Into<SharedString>) -> Self {
        self.reference = Some((value, name.into()));
        self
    }

    /// Tono della linea di riferimento e del suo nome (di default `Highlight`).
    pub fn reference_tone(mut self, t: Tone) -> Self {
        self.ref_tone = t;
        self
    }

    /// Seconda riga sotto le etichette delle categorie (per esempio la data sotto l'iniziale del giorno); quella della
    /// categoria evidenziata è in `accent`. Il margine in basso cresce di una riga.
    pub fn sub_labels(mut self, subs: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.sub = subs.into_iter().map(Into::into).collect();
        self
    }

    /// Un valore a zero mostra un segnaposto basso e tenue invece di niente.
    pub fn zero_stub(mut self) -> Self {
        self.zero_stub = true;
        self
    }

    /// Evidenzia una categoria (oggi) con un fondo `raised`.
    pub fn highlight(mut self, cat: usize) -> Self {
        self.highlight = Some(cat);
        self
    }

    /// Stato vuoto, mostrato quando non ci sono categorie o serie: titolo, spiegazione e un'azione.
    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    pub fn set_series(&mut self, series: Vec<Bars>, cx: &mut Context<Self>) {
        self.load(series);
        cx.notify();
    }

    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(h) = self.hidden.get_mut(i) {
            *h = !*h;
            self.recompute();
            cx.notify();
        }
    }

    pub fn hidden(&self) -> &[bool] {
        &self.hidden
    }

    fn load(&mut self, series: Vec<Bars>) {
        self.hidden.resize(series.len(), false);
        self.series = series;
        self.hover = None;
        self.recompute();
    }

    pub(super) fn is_empty(&self) -> bool {
        self.cats.is_empty() || self.series.iter().all(|s| s.values.is_empty())
    }

    /// Tratti impilati e dominio dell'asse dei valori (include sempre lo zero).
    pub(super) fn recompute(&mut self) {
        self.version += 1;
        self.end_text = None;
        let values: Vec<&[f64]> = self.series.iter().map(|s| &s.values[..s.values.len().min(self.cats.len())]).collect(); // oltre le categorie non si disegna né conta
        self.spans = stack(&values, &self.hidden, self.mode);
        let (lo, hi) = value_extent(&self.spans);
        self.view = Some(match self.y_fixed {
            Some(y) => (y, None),
            None if hi > lo => {
                let (d, step) = nice_domain(lo, hi, 5);
                (d, Some(step).filter(|s| *s > 0.))
            }
            None => ((0., 1.), None),
        });
    }

    fn slots(&self) -> usize {
        match self.mode {
            Mode::Stacked => 1,
            Mode::Grouped => self.hidden.iter().filter(|h| !**h).count().max(1),
        }
    }

    fn layout(&self, area: Bounds<Pixels>) -> Layout {
        let extent = f32::from(if self.vertical { area.size.width } else { area.size.height });
        if self.hist.on { histogram_layout(extent, self.cats.len(), self.slots()) } else { layout(extent, self.cats.len(), self.slots()) }
    }

    pub(super) fn value_scale(&self, area: Bounds<Pixels>) -> Option<Scale> {
        let (dom, _) = self.view?;
        let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
        Some(Scale { data: dom, px: if self.vertical { (h, 0.) } else { (0., w) } })
    }

    fn color(&self, i: usize, p: &Palette) -> Hsla {
        self.series[i].color.unwrap_or_else(|| p.series(i))
    }

    fn v_text(&self, v: f64, step: Option<f64>, dec: char) -> String {
        match (&self.fmt, step) {
            (Some(f), _) => f(v),
            (None, Some(step)) => format_tick_in(v, step, dec),
            (None, None) => metric_text(Some(v), dec),
        }
    }

    fn hover_at(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(frame) = self.frame else { return };
        let area = inner_area(frame, self.vertical, self.reference.is_some(), !self.sub.is_empty());
        let hit = area.contains(&pos).then(|| {
            let along = if self.vertical { pos.x - area.origin.x } else { pos.y - area.origin.y };
            self.layout(area).category_at(f32::from(along), self.cats.len())
        });
        if hit.flatten() != self.hover {
            self.hover = hit.flatten();
            cx.notify();
        }
    }

    pub(super) fn rebuild(&mut self, area: Bounds<Pixels>, vs: &Scale) {
        let key = (area, self.version);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let (l, stacked) = (self.layout(area), self.mode == Mode::Stacked);
        let mut bars = Vec::new();
        let mut slot = 0;
        for (s, spans) in self.spans.iter().enumerate() {
            if self.hidden[s] {
                continue;
            }
            for (c, &(from, to)) in spans.iter().enumerate().take(self.cats.len()) {
                let flat = from == to;
                if flat && !(self.zero_stub && self.spans.iter().all(|t| t.get(c).is_none_or(|&(a, b)| a == b))) {
                    continue;
                }
                let (pa, pb) = (vs.to_px(from), vs.to_px(to));
                let pb = if flat { pa + if self.vertical { -STUB } else { STUB } } else { pb };
                let pa = if stacked && from != 0. && (pb - pa).abs() > 2. * STACK_GAP { pa + (pb - pa).signum() * STACK_GAP } else { pa };
                let r = rect(self.vertical, l.bar_span(c, if stacked { 0 } else { slot }), pa, pb);
                let radius = (if stacked { 3_f32 } else if self.hist.on { 2. } else { 6. }).min(l.bar * 0.5).min((if self.vertical { r.h } else { r.w }) * 0.5);
                bars.push(Placed { series: s, cat: c, rect: r, radius });
            }
            slot += 1;
        }
        self.cache = Some(Cache { key, bars });
    }

    /// Fine di ogni categoria sull'asse dei valori (totale se impilate, barra più alta se affiancate), per le etichette.
    fn ends(&self) -> Vec<f64> {
        (0..self.cats.len()).map(|c| self.spans.iter().filter_map(|s| s.get(c)).map(|&(_, to)| to).fold(0f64, f64::max)).collect()
    }

    /// Fine di ogni categoria col testo dell'etichetta (del chiamante, se dato con `value_labels_with`).
    pub(super) fn end_labels(&self, dec: char) -> Vec<(f64, String)> {
        let text = |c: usize, e: f64| self.label_fmt.as_ref().map_or_else(|| self.v_text(e, None, dec), |f| f(c, e));
        self.ends().into_iter().enumerate().map(|(c, e)| (e, text(c, e))).collect()
    }

    fn paint(&mut self, b: Bounds<Pixels>, ink: &Ink, m: Motion, w: &mut Window, cx: &mut Context<Self>) {
        self.frame = Some(b);
        let area = inner_area(b, self.vertical, self.reference.is_some(), !self.sub.is_empty());
        let (Some(vs), Some((dom, step))) = (self.value_scale(area), self.view) else { return };
        let (p, vertical) = (ink.p, self.vertical);
        let (aw, ah) = (f32::from(area.size.width), f32::from(area.size.height));
        let lay = self.layout(area);
        let hot = |c: usize| self.highlight == Some(c) || self.hover == Some(c);
        for c in (0..self.cats.len()).filter(|&c| hot(c)) {
            let tint = if self.hover == Some(c) { p.hover } else { p.raised };
            marks::band(w, (b, area), vertical, !self.sub.is_empty(), (lay.pitch, c), tint);
        }
        let ticks = match step {
            Some(s) => ticks_every(dom, s),
            None => nice_ticks(dom.0, dom.1, ((if vertical { ah } else { aw }) / TICK_GAP) as usize + 1),
        };
        let tstep = tick_step(&ticks);
        let dec = Labels::get(cx).decimal;
        for &v in &ticks {
            let at = vs.to_px(v);
            if vertical {
                let y = area.origin.y + px(at);
                w.paint_quad(fill(Bounds::new(point(area.origin.x, y), size(area.size.width, px(1.))), p.line));
                text(w, cx, ink, &self.v_text(v, Some(tstep), dec), point(area.origin.x - px(8.), y - ink.size * 0.65), p.fg2, Align::Right);
            } else {
                let x = area.origin.x + px(at);
                w.paint_quad(fill(Bounds::new(point(x, area.origin.y), size(px(1.), area.size.height)), p.line));
                text(w, cx, ink, &self.v_text(v, Some(tstep), dec), point(x, area.bottom() + px(6.)), p.fg2, Align::Center);
            }
        }
        let skip = label_step(self.cats.iter().map(|c| c.chars().count()).max().unwrap_or(1) as f32 * f32::from(ink.size) * 0.62, LABEL_GAP, lay.pitch);
        for (c, name) in self.cats.iter().enumerate() {
            let on = hot(c);
            let mid = lay.pitch * (c as f32 + 0.5);
            if vertical && c % skip == 0 {
                marks::category(w, cx, ink, point(area.origin.x + px(self.hist.label_at(&lay, c)), area.bottom()), name, self.sub.get(c).map(|s| &**s), on);
            } else if !vertical {
                text(w, cx, ink, name, point(area.origin.x - px(8.), area.origin.y + px(mid) - ink.size * 0.65), if on { p.fg } else { p.fg2 }, Align::Right);
            }
        }

        self.rebuild(area, &vs);
        let born = *self.born.get_or_insert_with(Instant::now);
        let t = if cx.reduce_motion() { 1. } else { born.elapsed().as_secs_f32() / m.slow.as_secs_f32() };
        let k = if t >= 1. { 1. } else { m.appear.apply(t).clamp(0., 1.) };
        if t < 1. {
            w.request_animation_frame();
        }
        let zero = vs.to_px(0.);
        let stacked = self.mode == Mode::Stacked;
        if let Some(cache) = &self.cache {
            for bar in &cache.bars {
                let r = if k < 1. { grow(bar.rect, vertical, zero, k) } else { bar.rect };
                let bounds = Bounds::new(point(area.origin.x + px(r.x), area.origin.y + px(r.y)), size(px(r.w), px(r.h)));
                let c = self.hist.tone(bar.cat, p).unwrap_or_else(|| self.color(bar.series, p));
                let paint = if stacked || self.hist.on {
                    c.opacity(if stacked { 1. } else { 0.85 }).into()
                } else if vertical {
                    linear_gradient(180., linear_color_stop(c.opacity(0.95), 0.), linear_color_stop(c.opacity(0.5), 1.))
                } else {
                    linear_gradient(90., linear_color_stop(c.opacity(0.5), 0.), linear_color_stop(c.opacity(0.95), 1.))
                };
                w.paint_quad(fill(bounds, paint).corner_radii(px(bar.radius)));
            }
        }
        if self.labels && self.end_text.as_ref().is_none_or(|(d, _)| *d != dec) {
            self.end_text = Some((dec, self.end_labels(dec)));
        }
        if let Some((v, name)) = &self.reference {
            let label = format!("{name} {}", self.v_text(*v, None, dec));
            let side = if vertical && self.labels {
                let tops = self.end_text.iter().flat_map(|t| &t.1).enumerate().filter(|(_, (e, _))| *e > 0.).map(|(c, (e, t))| (lay.pitch * (c as f32 + 0.5), vs.to_px(*e), t.chars().count()));
                marks::reference_side(f32::from(area.size.width), label.chars().count(), f32::from(ink.size), tops)
            } else {
                Align::Right
            };
            marks::reference(w, cx, ink, area, vertical, (vs.to_px(*v), self.ref_tone.color(p)), (&label, side));
        }
        self.hist.paint_marker(w, cx, ink, area, &lay, vertical);
        if self.labels && k >= 1. {
            let line = self.reference.as_ref().map(|(r, _)| vs.to_px(*r));
            let lv = marks::Values { area, vertical, pitch: lay.pitch, line, highlight: self.highlight };
            marks::values(w, cx, ink, &lv, self.end_text.iter().flat_map(|t| &t.1).map(|(e, t)| (*e, vs.to_px(*e), t.as_str())));
        }
    }
}

impl Render for BarChart {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let id = cx.entity_id();
        if self.is_empty() {
            return empty_view(self.empty.as_ref(), id, cx);
        }
        let (me, leave) = (cx.entity(), cx.entity());
        let ink = Ink { p: &p, font: font(k.theme.fonts.mono), size: k.theme.type_scale.small.size };
        let (ink_font, ink_size) = (ink.font.clone(), ink.size);
        let multi = self.series.len() > 1;
        let items = (0..self.series.len()).map(|i| (self.legend_name(i), self.color(i, &p), self.hidden[i]));
        let legend = legend(items, 0.., id, &p, s.r_sm, window, cx, Self::toggle_series);
        div()
            .probe(|| super::shared::figure_probe(self.series.iter().map(|s| &s.name), cx))
            .size_full()
            .flex()
            .flex_col()
            .gap_1()
            .when(multi, |d| d.child(legend))
            .child(
                div()
                    .id(("kosmos-bars", id))
                    .relative()
                    .flex_1()
                    .min_h(px(80.))
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| this.hover_at(e.position, cx)))
                    .on_hover(move |inside, _, cx| {
                        if !*inside {
                            leave.update(cx, |c, cx| {
                                if c.hover.take().is_some() {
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
