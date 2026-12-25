//! `RadarChart`: profilo su più assi (es. i punteggi di un team su cinque criteri). Anelli concentrici, etichette degli assi, una o più
//! serie con area tenue e contorno (anche tratteggiato, per l'obiettivo), legenda che accende e spegne, scheda al
//! passaggio sul vertice. Poligoni e anelli sono path in cache, ricostruiti solo se cambiano dati o dimensioni.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::radar_geom::{Side, angle, best_split, fit_radius, fraction, label_room, label_side, nearest, nice_max, polygon, ring, vertex};
use super::shared::{Empty, card, empty_view, floating, legend};
use crate::plot::metric::metric_text;
use crate::plot::paint::dash_polyline;
use crate::plot::render::{Align, Ink, fit_text, text, text_width};
use crate::inspect::Inspect;
use crate::{Kosmos, Labels, Motion, Palette};

const LINE_WIDTH: f32 = 2.;
const FILL_ALPHA: f32 = 0.16;
/// Un contorno tratteggiato (l'obiettivo) copre poco: area ancora più tenue.
const FILL_ALPHA_DASHED: f32 = 0.05;
const DASH: (f32, f32) = (7., 4.);
/// Distanza del vertice dal mouse entro cui scatta la scheda.
const HIT: f32 = 14.;
const DOT_R: f32 = 3.;
const LABEL_GAP: f32 = 10.;

/// Una serie del radar: un valore per asse, da 0 a `max`. Un NaN vale 0 nel poligono e «—» nella scheda.
#[derive(Clone, Debug)]
pub struct Radar {
    pub name: SharedString,
    pub values: Vec<f64>,
    pub dashed: bool,
    pub color: Option<Hsla>,
}

impl Radar {
    pub fn new(name: impl Into<SharedString>, values: Vec<f64>) -> Self {
        Self { name: name.into(), values, dashed: false, color: None }
    }

    /// Contorno tratteggiato (un obiettivo, un confronto).
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }
}

type Fmt = Rc<dyn Fn(f64) -> String>;

struct Built {
    index: usize,
    fill: Option<Path>,
    lines: Vec<Path>,
    /// Vertice di ogni asse, in coordinate finestra.
    pts: Vec<Point<Pixels>>,
}

struct Cache {
    /// Con carattere e corpo: le etichette sono già misurate e spezzate.
    key: (Bounds<Pixels>, u64, SharedString, Pixels),
    /// Anelli (l'ultimo è il bordo) e raggi.
    rings: Vec<Path>,
    spokes: Vec<Path>,
    labels: Vec<(usize, Point<Pixels>, Align, SharedString)>,
    built: Vec<Built>,
}

/// Vista con stato: `cx.new(|_| RadarChart::new().axes([..]).series(vec![Radar::new(..)]))` in un contenitore di
/// **altezza fissa**.
pub struct RadarChart {
    axes: Vec<SharedString>,
    series: Vec<Radar>,
    hidden: Vec<bool>,
    max: Option<f64>,
    rings: usize,
    fmt: Option<Fmt>,
    empty: Option<Empty>,
    version: u64,
    hover: Option<usize>,
    frame: Option<Bounds<Pixels>>,
    cache: Option<Cache>,
    born: Option<Instant>,
}

impl Default for RadarChart {
    fn default() -> Self {
        Self::new()
    }
}

fn stroke_path(pts: &[Point<Pixels>], closed: bool, width: f32) -> Option<Path> {
    let (first, rest) = pts.split_first()?;
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(*first);
    rest.iter().for_each(|q| pb.line_to(*q));
    if closed {
        pb.line_to(*first);
    }
    pb.build().ok()
}

impl RadarChart {
    pub fn new() -> Self {
        Self { axes: Vec::new(), series: Vec::new(), hidden: Vec::new(), max: None, rings: 4, fmt: None, empty: None, version: 0, hover: None, frame: None, cache: None, born: None }
    }

    /// Nomi degli assi, dal primo in alto in senso orario (almeno 3).
    pub fn axes<S: Into<SharedString>>(mut self, axes: impl IntoIterator<Item = S>) -> Self {
        self.axes = axes.into_iter().map(Into::into).collect();
        self.version += 1;
        self
    }

    pub fn series(mut self, series: Vec<Radar>) -> Self {
        self.load(series);
        self
    }

    /// Valore del bordo (default: il massimo dei dati arrotondato a 1-2-2,5-5-10).
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self.version += 1;
        self
    }

    /// Numero di anelli concentrici (4 di default, da 2 a 8).
    pub fn rings(mut self, n: usize) -> Self {
        self.rings = n.clamp(2, 8);
        self.version += 1;
        self
    }

    /// Formato dei valori nella scheda.
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.fmt = Some(Rc::new(f));
        self
    }

    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    pub fn set_series(&mut self, series: Vec<Radar>, cx: &mut Context<Self>) {
        self.load(series);
        cx.notify();
    }

    pub fn toggle_series(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(h) = self.hidden.get_mut(i) {
            *h = !*h;
            self.version += 1;
            self.hover = None;
            cx.notify();
        }
    }

    pub fn hidden(&self) -> &[bool] {
        &self.hidden
    }

    fn load(&mut self, series: Vec<Radar>) {
        self.hidden.resize(series.len(), false);
        self.series = series;
        self.version += 1;
        self.hover = None;
    }

    fn is_empty(&self) -> bool {
        self.axes.len() < 3 || self.series.is_empty()
    }

    fn top(&self) -> f64 {
        self.max.unwrap_or_else(|| nice_max(self.series.iter().flat_map(|s| s.values.iter().take(self.axes.len()).copied())))
    }

    fn color(&self, i: usize, p: &Palette) -> Hsla {
        self.series[i].color.unwrap_or_else(|| p.series(i))
    }

    fn value_text(&self, v: f64, decimal: char) -> String {
        if !v.is_finite() {
            return "—".into();
        }
        self.fmt.as_ref().map_or_else(|| metric_text(Some(v), decimal), |f| f(v))
    }

    fn visible(&self) -> impl Iterator<Item = (usize, &Radar)> {
        self.series.iter().enumerate().filter(|(i, _)| !self.hidden[*i])
    }

    fn hover_at(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let hit = self.cache.as_ref().and_then(|c| {
            let pts = c.built.iter().flat_map(|b| b.pts.iter().enumerate().map(|(axis, q)| (axis, (f32::from(q.x), f32::from(q.y)))));
            nearest(pts, (f32::from(pos.x), f32::from(pos.y)), HIT)
        });
        if hit != self.hover {
            self.hover = hit;
            cx.notify();
        }
    }

    fn rebuild(&mut self, b: Bounds<Pixels>, ink: &Ink, win: &mut Window) {
        let key = (b, self.version, ink.font.family.clone(), ink.size);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let n = self.axes.len();
        let line_h = f32::from(ink.size) * 1.3;
        let space = f32::from(text_width(win, ink, " "));
        // Per asse: larghezza su una riga e la spezzatura migliore in due.
        let measured: Vec<(f32, Option<(usize, f32)>)> = self
            .axes
            .iter()
            .map(|a| {
                let words: Vec<f32> = a.split(' ').map(|t| f32::from(text_width(win, ink, t))).collect();
                (f32::from(text_width(win, ink, a)), best_split(&words, space))
            })
            .collect();
        let widths: Vec<(f32, f32)> = measured.iter().map(|&(one, split)| (one, split.map_or(one, |(_, two)| two.min(one)))).collect();
        let r = fit_radius(f32::from(b.size.width), f32::from(b.size.height), LABEL_GAP, line_h, &widths);
        let c = (f32::from(b.center().x), f32::from(b.center().y));
        let at = |q: (f32, f32)| point(px(q.0), px(q.1));
        let ring_pts = |k| ring(c, r, n, k, self.rings).into_iter().map(at).collect::<Vec<_>>();
        let rings = (1..=self.rings).filter_map(|k| stroke_path(&ring_pts(k), true, 1.)).collect();
        let spokes = (0..n).filter_map(|i| stroke_path(&[at(c), at(vertex(c, r, i, n))], false, 1.)).collect();
        let mut labels = Vec::with_capacity(n);
        for (i, &(one, split)) in measured.iter().enumerate() {
            let q = vertex(c, r + LABEL_GAP, i, n);
            let align = match label_side(i, n) {
                Side::Right => Align::Left,
                Side::Centre => Align::Center,
                Side::Left => Align::Right,
            };
            let room = label_room(c, r, LABEL_GAP, i, n, f32::from(b.left()), f32::from(b.right()));
            // Va a capo solo l'etichetta che su una riga non entra.
            let lines: Vec<SharedString> = match split {
                Some((k, _)) if one > room => {
                    let mut words = self.axes[i].split(' ');
                    let first = words.by_ref().take(k).collect::<Vec<_>>().join(" ");
                    vec![first.into(), words.collect::<Vec<_>>().join(" ").into()]
                }
                _ => vec![self.axes[i].clone()],
            };
            let rows = lines.len() as f32;
            let dy = match angle(i, n).sin() {
                s if s < -0.5 => -rows * line_h,
                s if s > 0.5 => 0.,
                _ => -rows * line_h * 0.5,
            };
            for (row, line) in lines.iter().enumerate() {
                labels.push((i, point(px(q.0), px(q.1 + dy + row as f32 * line_h)), align, fit_text(win, ink, line, px(room))));
            }
        }
        let top = self.top();
        let built = self
            .visible()
            .map(|(index, s)| {
                let poly = polygon(c, r, (0..n).map(|i| fraction(s.values.get(i).copied().unwrap_or(f64::NAN), top)));
                let pts: Vec<Point<Pixels>> = poly.iter().copied().map(at).collect();
                let fill = {
                    let mut pb = PathBuilder::fill();
                    pb.add_polygon(&pts, true);
                    pb.build().ok()
                };
                let lines = if s.dashed {
                    let mut closed = poly.clone();
                    closed.push(poly[0]);
                    dash_polyline(&closed, DASH.0, DASH.1).iter().filter_map(|d| stroke_path(&d.iter().copied().map(at).collect::<Vec<_>>(), false, LINE_WIDTH)).collect()
                } else {
                    stroke_path(&pts, true, LINE_WIDTH).into_iter().collect()
                };
                Built { index, fill, lines, pts }
            })
            .collect();
        self.cache = Some(Cache { key, rings, spokes, labels, built });
    }

    fn paint(&mut self, b: Bounds<Pixels>, ink: &Ink, m: Motion, w: &mut Window, cx: &mut Context<Self>) {
        self.frame = Some(b);
        self.rebuild(b, ink, w);
        let Some(cache) = &self.cache else { return };
        let p = ink.p;
        let born = *self.born.get_or_insert_with(Instant::now);
        let t = if cx.reduce_motion() { 1. } else { born.elapsed().as_secs_f32() / m.slow.as_secs_f32() };
        if t < 1. {
            w.request_animation_frame();
        }
        let k = if t >= 1. { 1. } else { m.appear.apply(t).clamp(0., 1.) };
        let last = cache.rings.len().saturating_sub(1);
        for (i, r) in cache.rings.iter().enumerate() {
            w.paint_path(r.clone(), if i == last { p.line_strong } else { p.line });
        }
        cache.spokes.iter().for_each(|s| w.paint_path(s.clone(), p.line));
        for (i, at, align, shown) in &cache.labels {
            let color = if self.hover == Some(*i) { p.fg } else { p.fg2 };
            text(w, cx, ink, shown, *at, color, *align);
        }
        for built in &cache.built {
            let (c, dashed) = (self.color(built.index, p), self.series[built.index].dashed);
            if let Some(f) = &built.fill {
                w.paint_path(f.clone(), c.opacity(if dashed { FILL_ALPHA_DASHED } else { FILL_ALPHA } * k));
            }
            built.lines.iter().for_each(|l| w.paint_path(l.clone(), c.opacity(k)));
            for (axis, q) in built.pts.iter().enumerate() {
                let r = px(if self.hover == Some(axis) { DOT_R + 2. } else { DOT_R });
                w.paint_quad(quad(Bounds::new(point(q.x - r, q.y - r), size(r * 2., r * 2.)), r, c.opacity(k), px(1.5), p.surface, BorderStyle::default()));
            }
        }
    }

    /// Scheda del vertice: nome dell'asse e il valore di ogni serie visibile.
    fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (axis, frame, cache) = (self.hover?, self.frame?, self.cache.as_ref()?);
        let dec = Labels::get(cx).decimal;
        let rows: Vec<_> = self.visible().map(|(i, s)| (self.color(i, p), s.name.clone(), self.value_text(s.values.get(axis).copied().unwrap_or(f64::NAN), dec))).collect();
        let q = cache.built.first()?.pts.get(axis)?;
        Some(floating(card(self.axes.get(axis)?.to_string(), rows, p, mono), f32::from(q.x - frame.origin.x), 14., (f32::from(q.y - frame.origin.y) - 14.).max(0.), frame.size.width, true, cx))
    }
}

impl Render for RadarChart {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let id = cx.entity_id();
        if self.is_empty() {
            return empty_view(self.empty.as_ref(), id, cx);
        }
        let (me, leave) = (cx.entity(), cx.entity());
        // Le etichette degli assi sono nomi, non numeri: carattere dell'interfaccia.
        let (ink_font, ink_size) = (font(k.theme.fonts.ui), k.theme.type_scale.small.size);
        let items = self.series.iter().enumerate().map(|(i, r)| (r.name.clone(), self.color(i, &p), self.hidden[i]));
        let legend = legend(items, 0.., id, &p, s.r_sm, window, cx, Self::toggle_series);
        div()
            .probe(|| super::shared::figure_probe(self.series.iter().map(|s| &s.name), cx))
            .size_full()
            .flex()
            .flex_col()
            .gap_1()
            .when(self.series.len() > 1, |d| d.child(legend))
            .child(
                div()
                    .id(("kosmos-radar", id))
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

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, VisualTestContext};

    use super::super::env_tests::{open, redraw};
    use super::{Radar, RadarChart};

    #[gpui_kit::test]
    fn axis_labels_follow_the_text_scale(cx: &mut TestAppContext) {
        let one = || RadarChart::new().axes(["Limiti", "Derivate", "Serie"]).series(vec![Radar::new("Ora", vec![60., 45., 30.])]);
        let (c, mut v) = open(cx, one());
        let at = |v: &VisualTestContext| c.read_with(v, |c, _| c.cache.as_ref().map(|c| c.labels.iter().map(|l| l.1).collect::<Vec<_>>()));
        let small = at(&v);
        v.update(|_, cx| crate::set_accessibility(false, 2., cx));
        redraw(&mut v);
        let scaled = at(&v);
        assert_ne!(scaled, small);
        c.update(&mut v, |c, _| c.version += 1);
        redraw(&mut v);
        assert_eq!(at(&v), scaled, "come un grafico appena calcolato");
    }

    fn chart() -> RadarChart {
        RadarChart::new().axes(["Limiti", "Derivate", "Integrali", "Serie", "Vettori"]).series(vec![Radar::new("Ora", vec![60., 45., 30., 20., 55.]), Radar::new("Obiettivo", vec![80.; 5]).dashed()])
    }

    #[test]
    fn needs_three_axes_and_a_series() {
        assert!(!chart().is_empty());
        assert!(RadarChart::new().axes(["a", "b"]).series(vec![Radar::new("x", vec![1., 2.])]).is_empty());
        assert!(RadarChart::new().axes(["a", "b", "c"]).is_empty());
    }

    #[test]
    fn top_is_given_or_a_nice_ceiling_of_the_data() {
        assert_eq!(chart().top(), 100.);
        assert_eq!(chart().max(90.).top(), 90.);
        assert_eq!(RadarChart::new().series(vec![Radar::new("x", vec![0.3, 0.7, 0.1])]).top(), 1.);
    }

    #[test]
    fn rings_are_limited_and_unknown_values_read_as_dash() {
        assert_eq!((chart().rings(1).rings, chart().rings(20).rings), (2, 8));
        assert_eq!(chart().value_text(f64::NAN, ','), "—");
        assert_eq!(chart().value_format(|v| format!("{v} %")).value_text(60., ','), "60 %");
    }

    #[test]
    fn values_beyond_the_axes_do_not_set_the_scale() {
        let c = RadarChart::new().axes(["a", "b", "c"]).series(vec![Radar::new("x", vec![10., 20., 30., 1000.])]);
        assert_eq!(c.top(), 50.);
        assert_eq!(c.series(vec![Radar::new("x", vec![0.3, 0.7, 0.1])]).top(), 1.);
    }
}
