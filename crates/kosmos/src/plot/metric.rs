//! Tile metrica: valore grande in mono, variazione con freccia, andamento in sparkline.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::spark_cells::{SparkBars, SparkStrip};
use super::sparkline::Sparkline;
use super::ticks::localize;
use crate::{IconName, IconTile, Kosmos, Labels, Level, MetricStyle, Pill, TileSize, Tone};

/// Testo del valore: separatore decimale `decimal` (`Labels.decimal`), fra le migliaia l'altro dei due (`.` o `,`),
/// decimali minimi necessari (11,5 non 11,50; 18 non 18,00), circa 3 cifre significative; ignoto = «—».
pub fn metric_text(v: Option<f64>, decimal: char) -> String {
    let Some(v) = v.filter(|v| v.is_finite()) else { return "—".into() };
    if v.abs() >= 1e6 || (v != 0. && v.abs() < 1e-3) {
        return localize(format!("{v:.3e}"), decimal);
    }
    let group = if decimal == '.' { ',' } else { '.' };
    let decimals = if v.abs() >= 100. { 1 } else { 2 };
    let fixed = format!("{:.decimals$}", v.abs());
    let fixed = if fixed.contains('.') { fixed.trim_end_matches('0').trim_end_matches('.') } else { &fixed };
    let (int, frac) = fixed.split_once('.').map_or((fixed, None), |(i, f)| (i, Some(f)));
    let mut out = String::new();
    if v < 0. && fixed.bytes().any(|b| matches!(b, b'1'..=b'9')) {
        out.push('-');
    }
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(group);
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push(decimal);
        out.push_str(f);
    }
    out
}

/// Variazione con segno ("+1,2" / "−0,4"), `None` se ignota o nulla.
pub fn delta_text(d: Option<f64>, decimal: char) -> Option<(String, bool)> {
    let d = d.filter(|d| d.is_finite() && *d != 0.)?;
    let up = d > 0.;
    Some((format!("{}{}", if up { "+" } else { "−" }, metric_text(Some(d.abs()), decimal)), up))
}

/// Valore nella tile compatta: intero da 100 in su, altrimenti le cifre di `metric_text` (0,31 non diventa 0).
fn compact_text(v: f64, decimal: char) -> String {
    if v.abs() >= 100. { format!("{v:.0}") } else { metric_text(Some(v), decimal) }
}

/// Larghezza massima di una tile con valore testuale: oltre, il testo va a capo dentro la tile.
const TEXT_TILE_MAX_W: f32 = 320.;

/// Misura del valore: il testo (simbolico, anche lungo) sta sulla misura dei titoli; il numero su quella in evidenza del tema.
fn value_style(textual: bool, ts: crate::TypeScale) -> crate::TypeStyle {
    if textual { ts.title } else { ts.display }
}

/// Testo mostrato e se il valore è noto: il testo non vuoto vince sul numero; ignoto = «—».
fn display(text: Option<&SharedString>, value: Option<f64>, decimal: char) -> (SharedString, bool) {
    match text.filter(|t| !t.trim().is_empty()) {
        Some(t) => (t.clone(), true),
        None => (metric_text(value.filter(|_| text.is_none()), decimal).into(), text.is_none() && value.is_some_and(f64::is_finite)),
    }
}

/// Barra di percentuale: traccia `press`, riempimento `fg` (`warn` oltre 80); senza valore resta la sola traccia.
fn bar(percent: Option<u32>, p: &crate::Palette) -> Div {
    let pct = percent.unwrap_or(0).min(100);
    let fill = if pct > 80 { p.warn } else { p.fg };
    div().h(px(3.)).rounded(px(3.)).bg(p.press).when(percent.is_some(), |d| d.child(div().h_full().rounded(px(3.)).w(relative(pct as f32 / 100.)).bg(fill)))
}

#[derive(Clone, Copy, PartialEq)]
enum TrendShape {
    Line,
    Bars,
    Strip,
}

#[derive(IntoElement)]
pub struct MetricTile {
    label: SharedString,
    value: Option<f64>,
    text: Option<SharedString>,
    unit: SharedString,
    delta: Option<f64>,
    trend: Option<Arc<[f64]>>,
    trend_shape: TrendShape,
    trend_tone: Option<Tone>,
    series: Option<usize>,
    level: Level,
    bar: Option<Option<u32>>,
    icon: Option<IconTile>,
    animate: Option<ElementId>,
    caption: Option<SharedString>,
    slot: Option<AnyElement>,
    style: StyleRefinement,
}

impl MetricTile {
    /// Larghezza minima della tile (`Dashboard` ne ricava quante ne stanno in una riga).
    pub(crate) const MIN_W: f32 = 152.;

    /// `unit` vuota (`""`) = nessuna unità: non si disegna nulla accanto al valore.
    pub fn new(label: impl Into<SharedString>, value: Option<f64>, unit: impl Into<SharedString>) -> Self {
        Self { label: label.into(), value, text: None, unit: unit.into(), delta: None, trend: None, trend_shape: TrendShape::Line, trend_tone: None, series: None, level: Level::Surface, bar: None, icon: None, animate: None, caption: None, slot: None, style: StyleRefinement::default() }
    }

    /// Valore testuale o simbolico («min (−1, −1/e)», «verificato») al posto del numero; l'unità, se c'è, resta accanto.
    /// Un testo vuoto è il valore ignoto («—»).
    pub fn text(label: impl Into<SharedString>, text: impl Into<SharedString>, unit: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        Self { label: label.into(), value: None, text: Some(text), unit: unit.into(), delta: None, trend: None, trend_shape: TrendShape::Line, trend_tone: None, series: None, level: Level::Surface, bar: None, icon: None, animate: None, caption: None, slot: None, style: StyleRefinement::default() }
    }

    /// Variazione rispetto al riferimento: positiva `ok`, negativa `err`, ignota o nulla non si mostra.
    pub fn delta(mut self, d: Option<f64>) -> Self {
        self.delta = d;
        self
    }

    pub fn trend(mut self, t: Arc<[f64]>) -> Self {
        self.trend = Some(t);
        self.trend_shape = TrendShape::Line;
        self
    }

    /// Andamento a barre (`SparkBars`, es. 7 giorni; NaN = giorno da venire) al posto della linea, in fondo alla tile.
    pub fn trend_bars(mut self, t: Arc<[f64]>) -> Self {
        self.trend = Some(t);
        self.trend_shape = TrendShape::Bars;
        self
    }

    /// Andamento a strisce di celle (`SparkStrip`, es. 14 giorni sì/no o a intensità) al posto della linea.
    pub fn trend_strip(mut self, t: Arc<[f64]>) -> Self {
        self.trend = Some(t);
        self.trend_shape = TrendShape::Strip;
        self
    }

    /// Tono del grafico dell'andamento (`ok` per una striscia di giorni di fila); `series` ha la precedenza.
    pub fn trend_tone(mut self, t: Tone) -> Self {
        self.trend_tone = Some(t);
        self
    }

    /// Livello della superficie: `Level::Raised` quando la tile sta dentro una card (altrimenti, in chiaro, bianco su bianco).
    pub fn level(mut self, l: Level) -> Self {
        self.level = l;
        self
    }

    /// Tinta `series(i)` della sparkline (la stessa dell'icona della tile); senza, resta neutra.
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    /// Il numero conta dal valore vecchio al nuovo in `Motion::slow` (`CountUp`); `id` unico per tile. Il primo valore
    /// compare senza animazione, l'ignoto «—» mai animato, il testo (`MetricTile::text`) nemmeno.
    pub fn animate(mut self, id: impl Into<ElementId>) -> Self {
        self.animate = Some(id.into());
        self
    }

    /// Riquadro d'icona (taglia `Sm`) davanti all'etichetta: `IconTile::new(IconName::Flame).series(1)`.
    pub fn icon(mut self, i: IconTile) -> Self {
        self.icon = Some(i.size(TileSize::Sm));
        self
    }

    /// Riga di spiegazione sotto il valore (`fg3`, a capo se serve).
    pub fn caption(mut self, c: impl Into<SharedString>) -> Self {
        self.caption = Some(c.into());
        self
    }

    /// Elemento libero in fondo alla tile (traccia a barre, striscia dei giorni, legenda): sotto la sparkline.
    pub fn slot(mut self, e: impl IntoElement) -> Self {
        self.slot = Some(e.into_any_element());
        self
    }

    /// Barra sottile di percentuale (0-100) sotto il valore: `fg`, `warn` oltre 80. `None` = non misurato: la barra resta vuota.
    pub fn bar(mut self, percent: Option<u32>) -> Self {
        self.bar = Some(percent);
        self
    }
}

/// Margini e dimensioni di layout (`.h_full()`, `.w_full()`) per riempire la cella di una griglia.
impl Styled for MetricTile {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MetricTile {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, c) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.controls);
        let compact = c.metric == MetricStyle::Compact;
        let value = match (&self.animate, self.text.is_none()) {
            (Some(id), true) => crate::components::count_value(id, self.value, window, cx),
            _ => self.value,
        };
        let dec = Labels::get(cx).decimal;
        let (mut shown, known) = display(self.text.as_ref(), value, dec);
        if compact && known && self.text.is_none() {
            shown = compact_text(value.unwrap_or_default(), dec).into();
        }
        let delta = delta_text(self.delta, dec).filter(|_| known);
        let textual = self.text.is_some();
        let style = std::mem::take(&mut self.style);
        let mut tile = div()
            .flex()
            .flex_col()
            .gap(sp.s1)
            .p(sp.s3)
            .when(compact, |d| d.flex_1())
            .when(!compact, |d| d.min_w(px(Self::MIN_W)))
            .when(textual, |d| d.max_w(px(TEXT_TILE_MAX_W)))
            .rounded(s.r_lg)
            .bg(self.level.color(&p))
            .border_1()
            .border_color(p.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(self.icon)
                    .child(div().min_w_0().type_style(k.theme.type_scale.small, None).when_some(c.note_ink.color(&p), |d, c| d.text_color(c)).child(self.label)),
            )
            .child(
                div()
                    .flex()
                    .when(!compact, |d| d.flex_wrap())
                    .items_baseline()
                    .gap_x(sp.s1)
                    .child(
                        div()
                            .type_style(value_style(textual, k.theme.type_scale), (compact && !textual).then_some(k.theme.type_scale.heading.size))
                            .min_w_0()
                            .when(!compact && textual, |d| d.font_family(k.theme.fonts.mono))
                            .when(known || !compact, |d| d.font_weight(FontWeight::SEMIBOLD))
                            .text_color(if known { p.fg } else { p.fg3 })
                            .child(if !compact && !textual { crate::mono_number(&shown, k.theme.fonts.mono).into_any_element() } else { shown.into_any_element() }),
                    )
                    .when(known && !self.unit.is_empty(), |d| d.child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(self.unit)))
                    .when_some(delta, |d, (text, up)| {
                        let (tone, arrow) = if up { (Tone::Ok, IconName::ArrowUp) } else { (Tone::Err, IconName::ArrowDown) };
                        d.child(Pill::new(text).tone(tone).icon(arrow).mono(true).ml_auto())
                    }),
            )
            .when_some(self.bar, |d, percent| d.child(bar(percent, &p)))
            .when_some(self.caption, |d, t| d.child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(t)))
            .when_some(self.trend, |d, t| {
                // Il grafico dell'andamento sta in fondo alla tile; la linea ha l'area a gradiente solo dove il tema ha
                // decorazioni (il tema denso tiene l'area piatta tenue).
                let (shape, tone, series) = (self.trend_shape, self.trend_tone, self.series);
                let chart = match shape {
                    TrendShape::Line => {
                        let line = Sparkline::new(t).tone(tone.unwrap_or(Tone::Neutral)).end_dot();
                        let line = if let Some(i) = series { line.series(i) } else { line };
                        (if p.has_surface_gradient() { line.area() } else { line }).into_any_element()
                    }
                    TrendShape::Bars => {
                        let bars = SparkBars::new(t).tone(tone.unwrap_or(Tone::Neutral));
                        (if let Some(i) = series { bars.series(i) } else { bars }).into_any_element()
                    }
                    TrendShape::Strip => {
                        let strip = SparkStrip::new(t).tone(tone.unwrap_or(Tone::Neutral));
                        (if let Some(i) = series { strip.series(i) } else { strip }).into_any_element()
                    }
                };
                d.child(div().mt_auto().pt_1().child(chart))
            })
            .children(self.slot);
        tile.style().refine(&style);
        tile
    }
}

#[cfg(test)]
mod tests {

    use super::{compact_text, delta_text, display, metric_text, value_style};

    #[test]
    fn text_wins_over_number_and_empty_text_is_unknown() {
        assert_eq!(display(Some(&"min (−1, −1/e)".into()), Some(3.), ','), ("min (−1, −1/e)".into(), true));
        assert_eq!(display(Some(&"  ".into()), Some(3.), ','), ("—".into(), false));
        assert_eq!(display(None, Some(3.), ','), ("3".into(), true));
        assert_eq!(display(None, None, ','), ("—".into(), false));
    }

    #[test]
    fn unknown_is_dash_never_zero() {
        assert_eq!(metric_text(None, ','), "—");
        assert_eq!(metric_text(Some(f64::NAN), ','), "—");
        assert_eq!(metric_text(Some(0.), ','), "0");
    }

    #[test]
    fn value_formats() {
        assert_eq!(metric_text(Some(42.), ','), "42");
        assert_eq!(metric_text(Some(3.14259), ','), "3,14");
        assert_eq!(metric_text(Some(1234.56), ','), "1.234,6");
        assert_eq!(metric_text(Some(-1234.56), ','), "-1.234,6");
        assert!(metric_text(Some(2.5e7), ',').contains('e'));
    }

    #[test]
    fn minimal_decimals_italian() {
        assert_eq!(metric_text(Some(11.5), ','), "11,5");
        assert_eq!(metric_text(Some(18.), ','), "18");
        assert_eq!(metric_text(Some(18.001), ','), "18");
        assert_eq!(metric_text(Some(0.25), ','), "0,25");
        assert_eq!(metric_text(Some(-0.001), ','), "0");
        assert_eq!(metric_text(Some(999999.), ','), "999.999");
        assert_eq!(metric_text(Some(2.5e7), ','), "2,500e7");
    }

    #[test]
    fn english_swaps_decimal_and_group_separators() {
        assert_eq!(metric_text(Some(1234.56), '.'), "1,234.6");
        assert_eq!(metric_text(Some(0.25), '.'), "0.25");
        assert_eq!(metric_text(Some(2.5e7), '.'), "2.500e7");
        assert_eq!(delta_text(Some(-0.4), '.'), Some(("−0.4".into(), false)));
        assert_eq!(compact_text(0.31, '.'), "0.31");
    }

    #[test]
    fn compact_keeps_decimals_below_one_hundred() {
        assert_eq!(compact_text(0.31, ','), "0,31");
        assert_eq!(compact_text(42.5, ','), "42,5");
        assert_eq!(compact_text(-0.05, ','), "-0,05");
        assert_eq!(compact_text(1284.6, ','), "1285");
        assert_eq!(compact_text(100., ','), "100");
    }

    #[test]
    fn delta_has_sign_and_direction() {
        assert_eq!(delta_text(Some(1.5), ','), Some(("+1,5".into(), true)));
        assert_eq!(delta_text(Some(-0.4), ','), Some(("−0,4".into(), false)));
        assert_eq!(delta_text(Some(0.), ','), None);
        assert_eq!(delta_text(None, ','), None);
    }

    #[test]
    fn textual_value_is_smaller_than_numeric() {
        for t in [crate::presets::athena(), crate::presets::riftgate_mono()] {
            let ts = t.type_scale;
            assert_eq!(value_style(false, ts), ts.display);
            assert_eq!(value_style(true, ts), ts.title);
            assert!(ts.title.size < ts.display.size);
        }
    }
}
