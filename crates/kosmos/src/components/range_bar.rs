use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::Tone;
use crate::Kosmos;

/// Opacità della fascia (riempimento) e del suo bordo, sul colore del tono.
const BAND_FILL: f32 = 0.55;
/// Opacità alle due estremità della fascia: il riempimento sale verso il centro.
const BAND_FILL_EDGE: f32 = 0.25;
const BAND_EDGE: f32 = 0.5;

/// Posizioni sulla scala, in frazioni 0..1: fascia (già tagliata ai bordi) e punto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BandLayout {
    pub range: Option<(f32, f32)>,
    pub point: Option<f32>,
}

fn at(min: f32, max: f32, v: f32) -> f32 {
    ((v - min) / (max - min)).clamp(0., 1.)
}

/// Mette valore e intervallo sulla scala `min..max`. Scala non valida, valore o estremi NaN: assenti, mai zeri finti.
/// Un intervallo oltre i bordi si taglia; uno interamente fuori scala non si disegna; estremi invertiti si scambiano;
/// un valore fuori scala si ferma al bordo.
pub(crate) fn layout(min: f32, max: f32, value: Option<f32>, interval: Option<(f32, f32)>) -> BandLayout {
    if !(max - min).is_finite() || max <= min {
        return BandLayout { range: None, point: None };
    }
    let point = value.filter(|v| !v.is_nan()).map(|v| at(min, max, v));
    let range = interval.filter(|(a, b)| !a.is_nan() && !b.is_nan()).and_then(|(a, b)| {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        (hi >= min && lo <= max).then(|| (at(min, max, lo), at(min, max, hi)))
    });
    BandLayout { range, point }
}

/// Barra a intervallo con punto: su una scala `min..max` mostra un intervallo (valore ± incertezza, o `low..high`)
/// come fascia e il valore come punto, con etichette opzionali agli estremi. Senza intervallo resta il solo punto;
/// senza valore, la traccia vuota (non misurato).
#[derive(IntoElement)]
pub struct RangeBar {
    min: f32,
    max: f32,
    value: Option<f32>,
    interval: Option<(f32, f32)>,
    tone: Tone,
    ends: Option<(SharedString, SharedString)>,
}

impl RangeBar {
    pub fn new(min: f32, max: f32) -> Self {
        Self { min, max, value: None, interval: None, tone: Tone::Accent, ends: None }
    }

    pub fn value(mut self, v: f32) -> Self {
        self.value = Some(v);
        self
    }

    /// Come `value`, con `None` = non misurato.
    pub fn maybe_value(mut self, v: Option<f32>) -> Self {
        self.value = v;
        self
    }

    /// Fascia da `low` a `high` (tagliata ai bordi della scala).
    pub fn interval(mut self, low: f32, high: f32) -> Self {
        self.interval = Some((low, high));
        self
    }

    /// Fascia `value ± uncertainty`; senza valore non c'è fascia.
    pub fn uncertainty(mut self, u: f32) -> Self {
        self.interval = self.value.map(|v| (v - u.abs(), v + u.abs()));
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Etichette sotto la traccia, a sinistra e a destra (es. «15 min» e «90 min»).
    pub fn ends(mut self, left: impl Into<SharedString>, right: impl Into<SharedString>) -> Self {
        self.ends = Some((left.into(), right.into()));
        self
    }
}

impl RenderOnce for RangeBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let r = s.control_radius();
        let color = self.tone.color(&p);
        let track = (c.progress_h * 1.5).max(k.theme.space.s2); // il punto resta leggibile anche nei temi dalla barra sottile (Mono)
        let dot = track * 1.6;
        let lay = layout(self.min, self.max, self.value, self.interval);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(sp.s1_5)
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(dot)
                    .child(
                        div()
                            .absolute()
                            .top((dot - track) / 2.)
                            .left_0()
                            .right_0()
                            .h(track)
                            .rounded(r)
                            .bg(p.raised)
                            .border_1()
                            .border_color(p.line)
                            .child(div().relative().size_full().when_some(lay.range, |d, (lo, hi)| {
                                d.child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left(relative(lo))
                                        .w(relative(hi - lo))
                                        .rounded(r)
                                        .overflow_hidden()
                                        .flex()
                                        .border_1()
                                        .border_color(color.opacity(BAND_EDGE))
                                        // Gradiente del mockup (bordi tenui, centro pieno): GPUI ne ha a due fermate, due metà.
                                        .child(div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(color.opacity(BAND_FILL_EDGE), 0.), linear_color_stop(color.opacity(BAND_FILL), 1.))))
                                        .child(div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(color.opacity(BAND_FILL), 0.), linear_color_stop(color.opacity(BAND_FILL_EDGE), 1.)))),
                                )
                            })),
                    )
                    .when_some(lay.point, |d, f| {
                        d.child(
                            div()
                                .absolute()
                                .top_0()
                                .left(relative(f))
                                .ml(-(dot / 2.))
                                .size(dot)
                                .rounded_full()
                                .bg(p.fg)
                                .border_2()
                                .border_color(color),
                        )
                    }),
            )
            .when_some(self.ends, |d, (l, rt)| {
                d.child(
                    div()
                        .flex()
                        .justify_between()
                        .type_style(k.theme.type_scale.small, None)
                        .text_color(p.fg3)
                        .child(l)
                        .child(rt),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{BAND_FILL, BandLayout, RangeBar, Tone, layout};
    use crate::presets::{athena, riftgate_mono};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn value_and_interval_map_to_fractions() {
        let l = layout(0., 100., Some(36.), Some((26., 46.)));
        let (lo, hi) = l.range.unwrap();
        assert!(near(lo, 0.26) && near(hi, 0.46) && near(l.point.unwrap(), 0.36));
    }

    #[test]
    fn interval_is_cut_at_the_edges() {
        let l = layout(0., 10., Some(9.), Some((7., 14.)));
        assert_eq!(l.range, Some((0.7, 1.)));
        let l = layout(0., 10., Some(1.), Some((-4., 2.)));
        assert_eq!(l.range, Some((0., 0.2)));
        // interamente fuori scala: nessuna fascia
        assert_eq!(layout(0., 10., None, Some((11., 20.))).range, None);
        // invertito
        assert_eq!(layout(0., 10., None, Some((6., 4.))).range, Some((0.4, 0.6)));
    }

    #[test]
    fn missing_pieces_stay_missing() {
        assert_eq!(layout(0., 1., Some(0.5), None), BandLayout { range: None, point: Some(0.5) });
        assert_eq!(layout(0., 1., None, None), BandLayout { range: None, point: None });
        assert_eq!(layout(0., 1., Some(f32::NAN), Some((f32::NAN, 1.))), BandLayout { range: None, point: None });
    }

    #[test]
    fn out_of_scale_value_stops_at_the_edge_and_bad_scale_is_empty() {
        assert_eq!(layout(0., 10., Some(30.), None).point, Some(1.));
        assert_eq!(layout(0., 10., Some(-3.), None).point, Some(0.));
        assert_eq!(layout(5., 5., Some(5.), Some((4., 6.))), BandLayout { range: None, point: None });
        assert_eq!(layout(f32::NAN, 5., Some(1.), None).point, None);
    }

    #[test]
    fn uncertainty_needs_a_value() {
        assert_eq!(RangeBar::new(0., 1.).uncertainty(0.1).interval, None);
        let b = RangeBar::new(0., 1.).value(0.5).uncertainty(-0.1);
        assert_eq!(b.interval, Some((0.4, 0.6)));
    }

    /// In entrambi i preset e in entrambi i temi la fascia si stacca dalla traccia e il punto dalla fascia.
    #[test]
    fn band_is_visible_on_the_track_in_every_preset() {
        for t in [athena(), riftgate_mono()] {
            for p in [t.light, t.dark] {
                for tone in [Tone::Accent, Tone::Warn, Tone::Neutral] {
                    let c = tone.color(&p);
                    assert_ne!(c.opacity(BAND_FILL), p.raised, "{} fascia = traccia", t.name);
                    assert_ne!(p.fg, c, "{} punto = tono", t.name);
                }
            }
        }
    }

    #[test]
    fn an_infinite_scale_draws_nothing() {
        let none = BandLayout { range: None, point: None };
        assert_eq!(layout(f32::NEG_INFINITY, f32::INFINITY, Some(1.), Some((0., 2.))), none);
        assert_eq!(layout(0., f32::INFINITY, Some(f32::INFINITY), None), none);
    }
}
