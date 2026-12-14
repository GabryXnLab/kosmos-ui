//! Le tre forme dei grafici ad archi: `Donut` (parti di un tutto), `RadialBar` (anelli concentrici che si riempiono),
//! `Gauge` (quadrante a 270° con un valore e un obiettivo opzionale).

use std::f32::consts::TAU;
use std::rc::Rc;

use gpui_kit::*;

use super::arcs::{CENTRE_HOLE, GAUGE_START, GAUGE_SWEEP, centre_hole, fraction_span, ring_radii_hole, ring_radii_inset, slice_spans};
use super::round::{Arc, Form, Round, Tip};
use crate::plot::metric::metric_text;
use crate::labels::fill;
use crate::{Labels, Palette, Tone};

type Fmt = Rc<dyn Fn(f64) -> String>;

fn text_of(fmt: &Option<Fmt>, v: f64, decimal: char) -> String {
    fmt.as_ref().map_or_else(|| metric_text(Some(v), decimal), |f| f(v))
}

fn tint(color: Option<Hsla>, i: usize, p: &Palette) -> Hsla {
    color.unwrap_or_else(|| p.series(i))
}

/// Una fetta del `Donut`.
#[derive(Clone, Debug)]
pub struct Slice {
    pub name: SharedString,
    pub value: f64,
    pub color: Option<Hsla>,
}

impl Slice {
    pub fn new(name: impl Into<SharedString>, value: f64) -> Self {
        Self { name: name.into(), value, color: None }
    }

    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }
}

pub struct DonutData {
    slices: Vec<Slice>,
    centre: Option<(String, String)>,
    fmt: Option<Fmt>,
}

/// Ciambella: parti di un tutto, con un testo al centro.
pub type Donut = Round<DonutData>;

impl Default for Donut {
    fn default() -> Self {
        Self::new()
    }
}

impl Donut {
    pub fn new() -> Self {
        Self::with(DonutData { slices: Vec::new(), centre: None, fmt: None })
    }

    pub fn slices(mut self, slices: Vec<Slice>) -> Self {
        self.data.slices = slices;
        self.sync();
        self
    }

    /// Testo grande e piccolo al centro (il totale e cosa conta).
    pub fn centre(mut self, big: impl Into<String>, small: impl Into<String>) -> Self {
        self.data.centre = Some((big.into(), small.into()));
        self
    }

    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.data.fmt = Some(Rc::new(f));
        self
    }

    pub fn set_slices(&mut self, slices: Vec<Slice>, cx: &mut Context<Self>) {
        self.data.slices = slices;
        self.sync();
        cx.notify();
    }
}

impl DonutData {
    fn shown(&self, hidden: &[bool]) -> Vec<f64> {
        self.slices.iter().zip(hidden).map(|(s, h)| if *h { 0. } else { s.value }).collect()
    }
}

impl Form for DonutData {
    fn is_empty(&self) -> bool {
        !self.slices.iter().any(|s| s.value.is_finite() && s.value > 0.)
    }

    fn len(&self) -> usize {
        self.slices.len()
    }

    fn entries(&self, p: &Palette) -> Vec<(SharedString, Hsla)> {
        self.slices.iter().enumerate().map(|(i, s)| (s.name.clone(), tint(s.color, i, p))).collect()
    }

    fn arcs(&self, hidden: &[bool], radius: f32, p: &Palette) -> Vec<Arc> {
        let thick = (radius * 0.3).clamp(8., 40.);
        let spans = slice_spans(&self.shown(hidden), 3.5 / (radius - thick * 0.5));
        spans
            .into_iter()
            .enumerate()
            .map(|(i, span)| Arc { slot: Some(i), color: tint(self.slices[i].color, i, p), alpha: 1., r_in: radius - thick, r_out: radius, span, round: false, fixed: false })
            .collect()
    }

    fn tip(&self, slot: usize, hidden: &[bool], p: &Palette, l: &Labels) -> Option<Tip> {
        let s = self.slices.get(slot)?;
        let total: f64 = self.shown(hidden).iter().sum();
        let color = tint(s.color, slot, p);
        let mut rows = vec![(color, l.chart.value.clone(), text_of(&self.fmt, s.value, l.decimal))];
        if total > 0. {
            rows.push((color, l.chart.share.clone(), format!("{} %", (s.value / total * 100.).round() as i64)));
        }
        Some((s.name.to_string(), rows))
    }

    fn centre(&self, _: &Labels) -> Option<(String, String)> {
        self.centre.clone()
    }
}

/// Un anello del `RadialBar`: `value` su `max`, più un livello chiaro `soft` (es. «visti» sotto «consolidati»).
#[derive(Clone, Debug)]
pub struct Ring {
    pub name: SharedString,
    pub value: f64,
    pub max: f64,
    pub soft: Option<f64>,
    pub color: Option<Hsla>,
    pub detail: Option<SharedString>,
    pub value_text: Option<SharedString>,
}

impl Ring {
    pub fn new(name: impl Into<SharedString>, value: f64, max: f64) -> Self {
        Self { name: name.into(), value, max, soft: None, color: None, detail: None, value_text: None }
    }

    /// Valore in mono semibold, allineato a destra della voce di legenda a lato («67%»): `Tempo trascorso ........ 67%`.
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// Seconda riga della voce di legenda a lato (`RadialBar::legend_beside`), per esempio «52/94 consolidati · 86 % visti».
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }

    /// Livello chiaro sotto il valore, sulla stessa scala.
    pub fn soft(mut self, v: f64) -> Self {
        self.soft = Some(v);
        self
    }

    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }
}

pub struct RadialData {
    rings: Vec<Ring>,
    labels: Option<(SharedString, SharedString)>,
    centre: Option<(String, String)>,
    centre_large: bool,
    thickness: f32,
    fmt: Option<Fmt>,
}

/// Barre radiali: un anello per voce, dal più esterno, ciascuno pieno in proporzione a `value / max`.
pub type RadialBar = Round<RadialData>;

impl Default for RadialBar {
    fn default() -> Self {
        Self::new()
    }
}

impl RadialBar {
    pub fn new() -> Self {
        Self::with(RadialData { rings: Vec::new(), labels: None, centre: None, centre_large: false, thickness: 12., fmt: None })
    }

    pub fn rings(mut self, rings: Vec<Ring>) -> Self {
        self.data.rings = rings;
        self.sync();
        self
    }

    /// Nomi del valore e del livello chiaro nella scheda («Consolidati», «Visti»).
    pub fn labels(mut self, value: impl Into<SharedString>, soft: impl Into<SharedString>) -> Self {
        self.data.labels = Some((value.into(), soft.into()));
        self
    }

    /// Testo al centro: il numero (`big`) e la riga d'etichetta sotto (`small`). Il buco si restringe nei grafici piccoli,
    /// perché resti anche con 4-5 anelli; se nemmeno così ci sta il testo non si disegna.
    pub fn centre(mut self, big: impl Into<String>, small: impl Into<String>) -> Self {
        self.data.centre = Some((big.into(), small.into()));
        self
    }

    /// Centro «conto alla rovescia»: numero nel corpo `Hero` e etichetta maiuscola (`Eyebrow`) invece di `Heading`/`Small`.
    pub fn centre_large(mut self) -> Self {
        self.data.centre_large = true;
        self
    }

    /// Spessore massimo di un anello in px (di base 12; si riduce da solo se gli anelli non ci stanno).
    pub fn ring_thickness(mut self, px: f32) -> Self {
        self.data.thickness = px.max(2.);
        self
    }

    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.data.fmt = Some(Rc::new(f));
        self
    }

    pub fn set_rings(&mut self, rings: Vec<Ring>, cx: &mut Context<Self>) {
        self.data.rings = rings;
        self.sync();
        cx.notify();
    }
}

impl Form for RadialData {
    fn is_empty(&self) -> bool {
        !self.rings.iter().any(|r| r.max.is_finite() && r.max > 0.)
    }

    fn len(&self) -> usize {
        self.rings.len()
    }

    fn entries(&self, p: &Palette) -> Vec<(SharedString, Hsla)> {
        self.rings.iter().enumerate().map(|(i, r)| (r.name.clone(), tint(r.color, i, p))).collect()
    }

    fn details(&self) -> Vec<Option<SharedString>> {
        self.rings.iter().map(|r| r.detail.clone()).collect()
    }

    fn value_texts(&self) -> Vec<Option<SharedString>> {
        self.rings.iter().map(|r| r.value_text.clone()).collect()
    }

    fn centre_large(&self) -> bool {
        self.centre_large
    }

    /// Nel buco ridotto dei grafici piccoli c'è posto per il numero, non per l'etichetta.
    fn centre_small_fits(&self, radius: f32) -> bool {
        centre_hole(radius) >= CENTRE_HOLE
    }

    fn centre_fits(&self, radius: f32) -> bool {
        self.centre.is_none() || ring_radii_hole(self.rings.len(), radius, self.thickness, centre_hole(radius)).2
    }

    fn arcs(&self, hidden: &[bool], radius: f32, p: &Palette) -> Vec<Arc> {
        let radii = if self.centre.is_some() { ring_radii_hole(self.rings.len(), radius, self.thickness, centre_hole(radius)).1 } else { ring_radii_inset(self.rings.len(), radius, self.thickness).1 };
        let mut out = Vec::new();
        for (i, (r, (r_in, r_out))) in self.rings.iter().zip(radii).enumerate() {
            let arc = |color, alpha, span, round, fixed| Arc { slot: Some(i), color, alpha, r_in, r_out, span, round, fixed };
            out.push(arc(p.raised, 1., fraction_span(0., TAU, 1.), false, true));
            if hidden[i] || r.max <= 0. {
                continue;
            }
            let c = tint(r.color, i, p);
            if let Some(soft) = r.soft {
                out.push(arc(c, 0.34, fraction_span(0., TAU, soft / r.max), true, false));
            }
            out.push(arc(c, 1., fraction_span(0., TAU, r.value / r.max), true, false));
        }
        out
    }

    fn tip(&self, slot: usize, _: &[bool], p: &Palette, l: &Labels) -> Option<Tip> {
        let r = self.rings.get(slot)?;
        let c = tint(r.color, slot, p);
        let of = |v: f64| fill(&fill(&l.common.count_of, "a", text_of(&self.fmt, v, l.decimal)), "b", text_of(&self.fmt, r.max, l.decimal));
        let (value, soft) = self.labels.clone().unwrap_or_else(|| (l.chart.value.clone(), l.chart.partial.clone()));
        let mut rows = vec![(c, value, of(r.value))];
        rows.extend(r.soft.map(|s| (crate::mix(p.float, c, 0.4), soft, of(s))));
        Some((r.name.to_string(), rows))
    }

    fn centre(&self, _: &Labels) -> Option<(String, String)> {
        self.centre.clone()
    }
}

pub struct GaugeData {
    value: f64,
    range: (f64, f64),
    caption: String,
    tone: Tone,
    target: Option<f64>,
    fmt: Option<Fmt>,
}

/// Quadrante a 270° con il valore al centro: `Gauge::new(72.).range(0., 100.).caption("Padronanza")`.
pub type Gauge = Round<GaugeData>;

impl Gauge {
    /// Valore ignoto (NaN): il quadrante resta vuoto e al centro compare «—».
    pub fn new(value: f64) -> Self {
        Self::with(GaugeData { value, range: (0., 100.), caption: String::new(), tone: Tone::Accent, target: None, fmt: None })
    }

    pub fn range(mut self, lo: f64, hi: f64) -> Self {
        self.data.range = (lo, hi);
        self
    }

    pub fn caption(mut self, c: impl Into<String>) -> Self {
        self.data.caption = c.into();
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.data.tone = t;
        self
    }

    /// Un indicatore sul quadrante a un valore (l'obiettivo).
    pub fn target(mut self, v: f64) -> Self {
        self.data.target = Some(v);
        self
    }

    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.data.fmt = Some(Rc::new(f));
        self
    }

    pub fn set_value(&mut self, v: f64, cx: &mut Context<Self>) {
        self.data.value = v;
        self.sync();
        cx.notify();
    }
}

impl GaugeData {
    fn frac(&self, v: f64) -> f64 {
        let (lo, hi) = self.range;
        if hi > lo { (v - lo) / (hi - lo) } else { 0. }
    }
}

impl Form for GaugeData {
    fn is_empty(&self) -> bool {
        false
    }

    fn len(&self) -> usize {
        0
    }

    fn entries(&self, _: &Palette) -> Vec<(SharedString, Hsla)> {
        Vec::new()
    }

    fn arcs(&self, _: &[bool], radius: f32, p: &Palette) -> Vec<Arc> {
        let thick = (radius * 0.16).clamp(8., 18.);
        let (r_out, r_in) = (radius - 3., radius - 3. - thick);
        let arc = |color, span, round, fixed, r_in, r_out| Arc { slot: None, color, alpha: 1., r_in, r_out, span, round, fixed };
        let mut out = vec![arc(p.raised, fraction_span(GAUGE_START, GAUGE_SWEEP, 1.), true, true, r_in, r_out)];
        if self.value.is_finite() {
            out.push(arc(self.tone.color(p), fraction_span(GAUGE_START, GAUGE_SWEEP, self.frac(self.value)), true, false, r_in, r_out));
        }
        if let Some(t) = self.target.filter(|t| t.is_finite()) {
            let at = GAUGE_START + GAUGE_SWEEP * self.frac(t).clamp(0., 1.) as f32;
            let half = 1.2 / r_out;
            out.push(arc(p.fg, (at - half, at + half), false, true, r_in - 3., r_out + 3.));
        }
        out
    }

    fn tip(&self, _: usize, _: &[bool], _: &Palette, _: &Labels) -> Option<Tip> {
        None
    }

    fn centre(&self, l: &Labels) -> Option<(String, String)> {
        let big = if self.value.is_finite() { text_of(&self.fmt, self.value, l.decimal) } else { "—".into() };
        Some((big, self.caption.clone()))
    }
}
