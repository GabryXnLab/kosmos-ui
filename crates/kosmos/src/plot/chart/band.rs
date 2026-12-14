//! `BandChart`: linea centrale con banda d'incertezza (proiezione ± errore), assi come `LineChart`, mirino con scheda
//! «valore ± banda», legenda che accende e spegne le serie. Tratti e path in cache come in `AreaChart`.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::axes::{MARGIN_L, MARGIN_T, crosshair, dot, draw_axes, inner_area};
use super::band_geom::{BandRun, Spread, band_runs, spread};
use super::geom::{Scale, extent, nice_domain, snap_x, value_at};
use super::paths::{band_path, line_path};
use super::shared::{Empty, card, empty_view, floating, legend};
use crate::plot::metric::metric_text;
use crate::plot::render::{Align, Ink, text};
use crate::plot::series::Range;
use crate::plot::ticks::format_tick_in;
use crate::inspect::Inspect;
use crate::{Kosmos, Labels, Motion, Palette};

const LINE_WIDTH: f32 = 2.25;
/// Opacità della banda: tenue, perché le bande di più serie si sovrappongono.
const BAND_ALPHA: f32 = 0.18;

type Arcs = Arc<[f64]>;

/// Una serie con incertezza: `mid` è la linea, `lo` e `hi` i bordi (stessa lunghezza di `xs`, crescenti). Un NaN in uno
/// dei quattro interrompe il tratto.
#[derive(Clone, Debug)]
pub struct Band {
    pub name: SharedString,
    pub xs: Arcs,
    pub mid: Arcs,
    pub lo: Arcs,
    pub hi: Arcs,
    pub color: Option<Hsla>,
}



impl Band {
    pub fn new(name: impl Into<SharedString>, xs: impl Into<Arcs>, mid: impl Into<Arcs>, lo: impl Into<Arcs>, hi: impl Into<Arcs>) -> Self {
        Self { name: name.into(), xs: xs.into(), mid: mid.into(), lo: lo.into(), hi: hi.into(), color: None }
    }

    /// Banda simmetrica `mid ± half` (un'incertezza per punto).
    pub fn symmetric(name: impl Into<SharedString>, xs: impl Into<Arcs>, mid: impl Into<Arcs>, half: &[f64]) -> Self {
        let mid: Arcs = mid.into();
        let lo: Arcs = mid.iter().zip(half).map(|(m, h)| m - h).collect();
        let hi: Arcs = mid.iter().zip(half).map(|(m, h)| m + h).collect();
        Self::new(name, xs, mid, lo, hi)
    }

    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }

    fn len(&self) -> usize {
        self.xs.len().min(self.mid.len()).min(self.lo.len()).min(self.hi.len())
    }
}

type Fmt = Rc<dyn Fn(f64) -> String>;

struct Built {
    index: usize,
    fill: Vec<Path>,
    lines: Vec<Path>,
    end: Option<Point<Pixels>>,
}

struct Cache {
    key: (Bounds<Pixels>, u64),
    built: Vec<Built>,
}

/// Vista con stato: `cx.new(|_| BandChart::new().series(vec![Band::new(..)]))` in un contenitore di **altezza fissa**.
pub struct BandChart {
    bands: Vec<Band>,
    hidden: Vec<bool>,
    x_fmt: Option<Fmt>,
    y_fmt: Option<Fmt>,
    y_fixed: Option<Range>,
    reference: Option<(f64, SharedString)>,
    empty: Option<Empty>,
    version: u64,
    view: Option<(Range, Range)>,
    y_step: Option<f64>,
    hover_x: Option<f64>,
    frame: Option<Bounds<Pixels>>,
    cache: Option<Cache>,
    born: Option<Instant>,
}

impl Default for BandChart {
    fn default() -> Self {
        Self::new()
    }
}

impl BandChart {
    pub fn new() -> Self {
        Self { bands: Vec::new(), hidden: Vec::new(), x_fmt: None, y_fmt: None, y_fixed: None, reference: None, empty: None, version: 0, view: None, y_step: None, hover_x: None, frame: None, cache: None, born: None }
    }

    pub fn series(mut self, bands: Vec<Band>) -> Self {
        self.load(bands);
        self
    }

    pub fn x_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.x_fmt = Some(Rc::new(f));
        self
    }

    /// Formato dei valori sull'asse y e nella scheda.
    pub fn y_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.y_fmt = Some(Rc::new(f));
        self
    }

    /// Intervallo fisso dell'asse y (es. 0..100) invece di quello dei dati.
    pub fn y_domain(mut self, lo: f64, hi: f64) -> Self {
        self.y_fixed = Some((lo, hi));
        self.recompute();
        self
    }

    /// Linea orizzontale tratteggiata (es. l'obiettivo dell'esame) col suo nome sopra; entra nel dominio dell'asse y.
    pub fn reference(mut self, value: f64, label: impl Into<SharedString>) -> Self {
        self.reference = Some((value, label.into()));
        self.recompute();
        self
    }

    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    /// Mirino fisso sulla x più vicina a `x`.
    pub fn crosshair(mut self, x: f64) -> Self {
        self.hover_x = Some(x);
        self
    }

    pub fn set_series(&mut self, bands: Vec<Band>, cx: &mut Context<Self>) {
        self.load(bands);
        cx.notify();
    }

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

    fn load(&mut self, bands: Vec<Band>) {
        self.hidden.resize(bands.len(), false);
        self.bands = bands;
        self.version += 1;
        self.hover_x = None;
        self.recompute();
    }

    fn visible(&self) -> impl Iterator<Item = (usize, &Band)> {
        self.bands.iter().enumerate().filter(|(i, _)| !self.hidden[*i])
    }

    /// Dominio dalle serie visibili (bordi della banda compresi) e dall'eventuale riferimento.
    fn recompute(&mut self) {
        let xr = extent(self.visible().flat_map(|(_, b)| b.xs[..b.len()].iter().copied()));
        let ys = self.visible().flat_map(|(_, b)| b.lo[..b.len()].iter().chain(&b.hi[..b.len()]).copied()).chain(self.reference.iter().map(|r| r.0));
        let (Some(xr), yr) = (xr, extent(ys)) else { return };
        let x = if xr.0 == xr.1 { (xr.0 - 1., xr.1 + 1.) } else { xr };
        match (self.y_fixed, yr.map(|(lo, hi)| nice_domain(lo, hi, 5))) {
            (Some(y), _) => (self.view, self.y_step) = (Some((x, y)), None),
            (None, Some((y, step))) => (self.view, self.y_step) = (Some((x, y)), Some(step).filter(|s| *s > 0.)),
            (None, None) => {}
        }
    }

    fn scales(&self, area: Bounds<Pixels>) -> Option<(Scale, Scale)> {
        let (xr, yr) = self.view?;
        let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
        Some((Scale { data: xr, px: (0., w) }, Scale { data: yr, px: (h, 0.) }))
    }

    fn color(&self, i: usize, p: &Palette) -> Hsla {
        self.bands[i].color.unwrap_or_else(|| p.series(i))
    }

    fn tick_text(fmt: &Option<Fmt>, v: f64, step: Option<f64>, dec: char) -> String {
        match (fmt, step) {
            (Some(f), _) => f(v),
            (None, Some(step)) => format_tick_in(v, step, dec),
            (None, None) => metric_text(Some(v), dec),
        }
    }

    fn hover_at(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let area = self.frame.map(inner_area);
        let hit = area.filter(|a| a.contains(&pos)).and_then(|a| {
            let (xs, _) = self.scales(a)?;
            let all: Vec<&[f64]> = self.visible().map(|(_, b)| &b.xs[..b.len()]).collect();
            snap_x(&all, xs.to_data(f32::from(pos.x - a.origin.x)))
        });
        if hit != self.hover_x {
            self.hover_x = hit;
            cx.notify();
        }
    }

    fn rebuild(&mut self, area: Bounds<Pixels>, xs: &Scale, ys: &Scale) {
        let key = (area, self.version);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let w = f32::from(area.size.width);
        let built = self
            .visible()
            .map(|(index, b)| {
                let n = b.len();
                let runs: Vec<BandRun> = band_runs(&b.xs[..n], &b.mid[..n], &b.lo[..n], &b.hi[..n], xs, ys, w.ceil() as usize);
                let fill = runs.iter().filter_map(|r| band_path(&r.hi, &r.lo, area.origin, w)).collect();
                let lines = runs.iter().filter_map(|r| line_path(&r.mid, area.origin, w, LINE_WIDTH)).collect();
                let end = runs.last().and_then(|r| r.mid.last()).map(|&(x, y)| point(area.origin.x + px(x), area.origin.y + px(y)));
                Built { index, fill, lines, end }
            })
            .collect();
        self.cache = Some(Cache { key, built });
    }

    fn paint(&mut self, b: Bounds<Pixels>, ink: &Ink, m: Motion, w: &mut Window, cx: &mut Context<Self>) {
        if self.frame.is_none_or(|f| f.size != b.size) && self.hover_x.is_some() {
            cx.notify();
        }
        self.frame = Some(b);
        let area = inner_area(b);
        let Some((xs, ys)) = self.scales(area) else { return };
        let p = ink.p;
        let dec = Labels::get(cx).decimal;
        draw_axes(w, cx, ink, area, (&xs, &ys), (self.y_step, (None, 0.)), (&|v, s| Self::tick_text(&self.x_fmt, v, s, dec), &|v, s| Self::tick_text(&self.y_fmt, v, s, dec)));
        if let Some((v, label)) = &self.reference {
            let y = area.origin.y + px(ys.to_px(*v));
            let mut x = area.origin.x;
            while x < area.right() {
                w.paint_quad(fill(Bounds::new(point(x, y), size(px(5.).min(area.right() - x), px(1.))), p.fg3));
                x += px(9.);
            }
            text(w, cx, ink, label, point(area.right(), y - ink.size * 1.5), p.fg2, Align::Right);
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
        w.with_content_mask(Some(ContentMask { bounds: clip }), |w| {
            for built in &cache.built {
                let c = self.color(built.index, p);
                built.fill.iter().for_each(|f| w.paint_path(f.clone(), c.opacity(BAND_ALPHA)));
            }
            for built in &cache.built {
                let c = self.color(built.index, p);
                built.lines.iter().for_each(|l| w.paint_path(l.clone(), c));
            }
        });
        if done {
            cache.built.iter().filter_map(|b| Some((b.index, b.end?))).for_each(|(i, e)| dot(w, e, self.color(i, p), p));
        }
        if let Some(hx) = self.hover_x {
            let x = area.origin.x + px(xs.to_px(hx));
            crosshair(w, area, x, p.fg3);
            for (i, b) in self.visible() {
                if let Some(v) = value_at(&b.xs, &b.mid, hx) {
                    dot(w, point(x, area.origin.y + px(ys.to_px(v))), self.color(i, p), p);
                }
            }
        }
    }

    fn value_text(&self, v: f64, dec: char) -> String {
        Self::tick_text(&self.y_fmt, v, None, dec)
    }

    /// Scheda del mirino: per ogni serie visibile «centro ± metà banda» (o i due bordi se asimmetrica).
    fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (hx, frame) = (self.hover_x?, self.frame?);
        let (xs, _) = self.scales(inner_area(frame))?;
        let dec = Labels::get(cx).decimal;
        let rows: Vec<_> = self
            .visible()
            .filter_map(|(i, b)| {
                let (m, l, h) = (value_at(&b.xs, &b.mid, hx)?, value_at(&b.xs, &b.lo, hx)?, value_at(&b.xs, &b.hi, hx)?);
                let txt = match spread(m, l, h) {
                    Spread::Symmetric(half) => format!("{} ± {}", self.value_text(m, dec), self.value_text(half, dec)),
                    Spread::Range(l, h) => format!("{} ({} – {})", self.value_text(m, dec), self.value_text(l, dec), self.value_text(h, dec)),
                };
                Some((self.color(i, p), b.name.clone(), txt))
            })
            .collect();
        if rows.is_empty() {
            return None;
        }
        let header = Self::tick_text(&self.x_fmt, hx, None, dec);
        Some(floating(card(header, rows, p, mono), MARGIN_L + xs.to_px(hx), 12., MARGIN_T + 6., frame.size.width, true, cx))
    }
}

impl Render for BandChart {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let id = cx.entity_id();
        if self.bands.iter().all(|b| b.len() == 0) {
            return empty_view(self.empty.as_ref(), id, cx);
        }
        let (me, leave) = (cx.entity(), cx.entity());
        let (ink_font, ink_size) = (font(k.theme.fonts.mono), k.theme.type_scale.small.size);
        let items = self.bands.iter().enumerate().map(|(i, b)| (b.name.clone(), self.color(i, &p), self.hidden[i]));
        let legend = legend(items, 0.., id, &p, s.r_sm, window, cx, Self::toggle_series);
        div()
            .probe(|| super::shared::figure_probe(self.bands.iter().map(|b| &b.name), cx))
            .size_full()
            .flex()
            .flex_col()
            .gap_1()
            .when(self.bands.len() > 1, |d| d.child(legend))
            .child(
                div()
                    .id(("kosmos-band", id))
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
mod tests {
    use super::{Band, BandChart};

    fn band(name: &str, mid: &[f64], half: f64) -> Band {
        let xs: Vec<f64> = (0..mid.len()).map(|i| i as f64).collect();
        Band::symmetric(name, xs, mid.to_vec(), &vec![half; mid.len()])
    }

    #[test]
    fn domain_covers_the_band_edges_not_only_the_centre() {
        let c = BandChart::new().series(vec![band("a", &[50., 60.], 20.)]);
        let (_, (lo, hi)) = c.view.unwrap();
        assert!(lo <= 30. && hi >= 80., "{lo} {hi}");
        assert!(c.y_step.is_some());
    }

    #[test]
    fn reference_enters_the_domain_and_fixed_domain_wins() {
        let c = BandChart::new().series(vec![band("a", &[50., 52.], 2.)]).reference(95., "obiettivo");
        assert!(c.view.unwrap().1.1 >= 95.);
        let c = c.y_domain(0., 100.);
        assert_eq!((c.view.unwrap().1, c.y_step), ((0., 100.), None));
    }

    #[test]
    fn hidden_series_leave_the_domain() {
        let mut c = BandChart::new().series(vec![band("a", &[10., 12.], 1.), band("b", &[500., 520.], 30.)]);
        c.hidden[1] = true;
        c.recompute();
        assert!(c.view.unwrap().1.1 < 100.);
    }

    #[test]
    fn symmetric_builder_makes_mid_plus_minus_half() {
        let b = band("a", &[10., 20.], 3.);
        assert_eq!((&b.lo[..], &b.hi[..]), (&[7., 17.][..], &[13., 23.][..]));
        assert_eq!(b.len(), 2);
    }
}
