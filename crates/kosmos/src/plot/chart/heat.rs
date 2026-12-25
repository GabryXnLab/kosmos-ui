//! `CalendarHeatmap`: attività giornaliera in stile contribuzioni GitHub. Colonne = settimane (da lunedì), righe = giorni,
//! cinque livelli dalla tinta d'accento, etichette dei mesi sopra e dei giorni a sinistra, scheda al passaggio.
//! La griglia (rettangoli e livelli) si ricostruisce solo se cambiano dati o dimensioni; il fotogramma la ridisegna.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::heat_geom::{Grid, Metrics, Ymd, civil_from_days, days_from_civil, is_valid, level_of, quantile_levels, weekday};
use super::shared::{Empty, card, empty_view, floating};
use crate::plot::metric::metric_text;
use crate::plot::render::{Align, Ink, text};
use crate::inspect::Inspect;
use crate::{Kosmos, Labels, Motion, Palette, TypeRole, TypeStyled};

/// Giorni scritti a sinistra: lunedì, mercoledì, venerdì (indici di `CalLabels::weekdays`).
const AXIS_DAYS: [usize; 3] = [0, 2, 4];

/// Abbreviazione di un mese: le prime 3 lettere del nome intero, come in `CalLabels::week_title`.
fn short_month(name: &str) -> &str {
    name.char_indices().nth(3).map_or(name, |(i, _)| &name[..i])
}

/// Giorno dell'asse con l'iniziale maiuscola («lun» → «Lun»), scritto in `buf` per non allocare a ogni fotogramma.
fn axis_day<'a>(name: &str, buf: &'a mut [u8; 48]) -> &'a str {
    let mut n = 0;
    for (i, c) in name.chars().take(6).enumerate() {
        if n + 12 > buf.len() {
            break;
        }
        if i == 0 {
            for u in c.to_uppercase() {
                n += u.encode_utf8(&mut buf[n..]).len();
            }
        } else {
            n += c.encode_utf8(&mut buf[n..]).len();
        }
    }
    std::str::from_utf8(&buf[..n]).unwrap_or("")
}
/// Opacità della tinta per i livelli 1-4 (il livello 0 è `raised`).
const LEVEL_ALPHA: [f32; 4] = [0.24, 0.46, 0.72, 1.];
/// Frazione del lato che arrotonda gli angoli di una cella.
const CORNER: f32 = 0.26;
/// Quadratini della legenda «meno / più»: lato e raggio (quadrati con gli angoli smussati, mai cerchi).
const LEGEND_SWATCH: f32 = 11.;
const LEGEND_SWATCH_RADIUS: f32 = 3.;
/// Opacità del filo di una cella senza dato.
const UNKNOWN_EDGE: f32 = 0.28;

type Fmt = Rc<dyn Fn(f64) -> String>;

struct Cell {
    rect: Bounds<Pixels>,
    day: i64,
    /// `None` = giorno senza dato.
    level: Option<u8>,
}

struct Cache {
    key: (Bounds<Pixels>, u64),
    metrics: Metrics,
    cells: Vec<Cell>,
}

/// Vista con stato: `cx.new(|_| CalendarHeatmap::new().days(..))` in un contenitore di **altezza fissa**.
pub struct CalendarHeatmap {
    raw: Vec<(Ymd, f64)>,
    range: Option<(Ymd, Ymd)>,
    levels: Option<[f64; 3]>,
    today: Option<Ymd>,
    fmt: Option<Fmt>,
    label: Option<SharedString>,
    tint: Option<Hsla>,
    fit_width: bool,
    /// Altezza che riempie la larghezza misurata (0 = non ancora misurata); solo con `fit_width`.
    natural: f32,
    empty: Option<Empty>,
    grid: Option<Grid>,
    /// Un valore per giorno dell'intervallo (NaN = ignoto).
    values: Vec<f64>,
    thresholds: [f64; 3],
    version: u64,
    hover: Option<i64>,
    frame: Option<Bounds<Pixels>>,
    cache: Option<Cache>,
    born: Option<Instant>,
}

impl Default for CalendarHeatmap {
    fn default() -> Self {
        Self::new()
    }
}

impl CalendarHeatmap {
    pub fn new() -> Self {
        Self {
            raw: Vec::new(),
            range: None,
            levels: None,
            today: None,
            fmt: None,
            label: None,
            tint: None,
            fit_width: false,
            natural: 0.,
            empty: None,
            grid: None,
            values: Vec::new(),
            thresholds: [0.; 3],
            version: 0,
            hover: None,
            frame: None,
            cache: None,
            born: None,
        }
    }

    /// Un valore per data: `(anno, mese, giorno)` o `CalDate`. Una data inesistente si ignora, una ripetuta vale l'ultima; un NaN o un
    /// giorno assente dentro l'intervallo è una cella vuota.
    pub fn days<D: Into<Ymd>>(mut self, days: impl IntoIterator<Item = (D, f64)>) -> Self {
        self.raw = days.into_iter().map(|(d, v)| (d.into(), v)).collect();
        self.sync();
        self
    }

    /// Intervallo mostrato (estremi inclusi); senza, dal primo all'ultimo giorno dei dati.
    pub fn range(mut self, from: impl Into<Ymd>, to: impl Into<Ymd>) -> Self {
        self.range = Some((from.into(), to.into()));
        self.sync();
        self
    }

    /// Soglie dei livelli 2, 3 e 4 (sotto la prima il livello è 1, `0` o meno è il livello 0); senza, i quartili dei dati.
    pub fn levels(mut self, thresholds: [f64; 3]) -> Self {
        self.levels = Some(thresholds);
        self.sync();
        self
    }

    /// Cerchia il giorno di oggi.
    pub fn highlight_today(mut self, today: Ymd) -> Self {
        self.today = Some(today);
        self
    }

    /// Formato del valore nella scheda (es. «1 h 30»).
    pub fn value_format(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.fmt = Some(Rc::new(f));
        self
    }

    /// Cosa misura il valore, nella riga della scheda («Studio»).
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// La griglia riempie la larghezza e l'altezza ne segue (celle quadrate, lato non oltre 40 px): il contenitore non
    /// ha bisogno di un'altezza fissa. Senza, la vista riempie l'altezza che le si dà e le celle stanno nel lato corto.
    pub fn fit_width(mut self) -> Self {
        self.fit_width = true;
        self
    }

    /// Tinta dei livelli al posto dell'accento.
    pub fn tint(mut self, c: Hsla) -> Self {
        self.tint = Some(c);
        self
    }

    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    pub fn set_days(&mut self, days: Vec<(Ymd, f64)>, cx: &mut Context<Self>) {
        self.raw = days;
        self.sync();
        cx.notify();
    }

    /// Ricalcola griglia, valori per giorno e soglie dopo un cambio di dati o di intervallo.
    fn sync(&mut self) {
        self.version += 1;
        self.hover = None;
        let valid = || self.raw.iter().filter(|(d, _)| is_valid(*d)).map(|(d, v)| (days_from_civil(*d), *v));
        let bounds = match self.range {
            Some((a, b)) if is_valid(a) && is_valid(b) => Some((days_from_civil(a), days_from_civil(b))),
            Some(_) => None,
            None => valid().map(|(d, _)| d).fold(None, |a: Option<(i64, i64)>, d| Some(a.map_or((d, d), |(lo, hi)| (lo.min(d), hi.max(d))))),
        };
        self.grid = bounds.and_then(|(a, b)| Grid::new(a, b));
        self.values.clear();
        if let Some(g) = self.grid {
            self.values.resize((g.last - g.first + 1) as usize, f64::NAN);
            for (d, v) in valid().filter(|(d, _)| (g.first..=g.last).contains(d)) {
                self.values[(d - g.first) as usize] = v;
            }
        }
        self.thresholds = self.levels.unwrap_or_else(|| quantile_levels(self.values.iter().copied()));
    }

    fn value(&self, day: i64) -> Option<f64> {
        let g = self.grid?;
        self.values.get((day - g.first) as usize).copied().filter(|v| v.is_finite())
    }

    fn has_data(&self) -> bool {
        self.values.iter().any(|v| v.is_finite())
    }

    fn hover_at(&mut self, pos: Point<Pixels>, cx: &mut Context<Self>) {
        let hit = (|| {
            let (frame, cache, grid) = (self.frame?, self.cache.as_ref()?, self.grid?);
            let (col, row) = cache.metrics.cell_at(f32::from(pos.x - frame.origin.x), f32::from(pos.y - frame.origin.y), grid.weeks)?;
            grid.day_at(col, row)
        })();
        if hit != self.hover {
            self.hover = hit;
            cx.notify();
        }
    }

    fn rebuild(&mut self, b: Bounds<Pixels>) {
        let key = (b, self.version);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let Some(grid) = self.grid else { return };
        let m = Metrics::fit(f32::from(b.size.width), f32::from(b.size.height), grid.weeks);
        let mut cells = Vec::with_capacity(self.values.len());
        for col in 0..grid.weeks {
            for row in 0..7 {
                let Some(day) = grid.day_at(col, row) else { continue };
                let (x, y) = m.origin(col, row);
                let rect = Bounds::new(point(b.origin.x + px(x), b.origin.y + px(y)), size(px(m.cell), px(m.cell)));
                cells.push(Cell { rect, day, level: self.value(day).map(|v| level_of(v, &self.thresholds)) });
            }
        }
        self.cache = Some(Cache { key, metrics: m, cells });
    }

    fn ink_tint(&self, p: &Palette) -> Hsla {
        self.tint.unwrap_or(p.accent)
    }

    fn paint(&mut self, b: Bounds<Pixels>, ink: &Ink, m: Motion, w: &mut Window, cx: &mut Context<Self>) {
        self.frame = Some(b);
        if let (true, Some(g)) = (self.fit_width, self.grid) {
            let want = Metrics::natural_height(f32::from(b.size.width), g.weeks);
            if (want - self.natural).abs() > 0.5 {
                self.natural = want;
                cx.notify();
            }
        }
        self.rebuild(b);
        let (Some(cache), Some(grid)) = (&self.cache, self.grid) else { return };
        let p = ink.p;
        let (tint, mt) = (self.ink_tint(p), cache.metrics);
        // Clonati (conteggio di riferimenti, nessuna allocazione) perché `text` prende `cx` in scrittura.
        let (months, axis_days) = {
            let c = &Labels::get(cx).calendar;
            (c.months.clone(), AXIS_DAYS.map(|d| c.weekdays[d].clone()))
        };
        let origin = |x: f32, y: f32| point(b.origin.x + px(x), b.origin.y + px(y));
        for (col, month) in grid.month_labels() {
            text(w, cx, ink, short_month(&months[month as usize - 1]), origin(mt.left + col as f32 * (mt.cell + mt.gap), 2.), p.fg2, Align::Left);
        }
        let mut buf = [0u8; 48];
        for (row, name) in AXIS_DAYS.into_iter().zip(&axis_days) {
            let y = mt.top + row as f32 * (mt.cell + mt.gap) + (mt.cell - f32::from(ink.size) * 1.3) * 0.5;
            text(w, cx, ink, axis_day(name, &mut buf), origin(0., y), p.fg3, Align::Left);
        }

        let born = *self.born.get_or_insert_with(Instant::now);
        let t = if cx.reduce_motion() { 1. } else { born.elapsed().as_secs_f32() / m.slow.as_secs_f32() };
        if t < 1. {
            w.request_animation_frame();
        }
        let reveal = if t >= 1. { 1. } else { m.appear.apply(t).clamp(0., 1.) };
        let clip = Bounds::new(b.origin, size(b.size.width * reveal, b.size.height));
        let today = self.today.filter(|d| is_valid(*d)).map(days_from_civil);
        let radius = px(mt.cell * CORNER);
        w.with_content_mask(Some(ContentMask { bounds: clip }), |w| {
            for c in &cache.cells {
                let (bg, border, line) = match c.level {
                    Some(l) => (level_color(l, tint, p), gpui_kit::transparent_black(), px(0.)),
                    // Ignoto ≠ zero: senza riempimento e con un filo appena visibile, non un riquadro.
                    None => (gpui_kit::transparent_black(), p.fg3.opacity(UNKNOWN_EDGE), px(1.)),
                };
                w.paint_quad(quad(c.rect, radius, bg, line, border, BorderStyle::default()));
                if Some(c.day) == today || Some(c.day) == self.hover {
                    w.paint_quad(quad(c.rect, radius, gpui_kit::transparent_black(), px(1.5), p.fg, BorderStyle::default()));
                }
            }
        });
    }

    fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (day, frame, cache) = (self.hover?, self.frame?, self.cache.as_ref()?);
        let cell = cache.cells.iter().find(|c| c.day == day)?;
        let (y, m, d) = civil_from_days(day);
        let l = Labels::get(cx);
        let header = format!("{} {d} {} {y}", l.calendar.weekdays[weekday(day)], short_month(&l.calendar.months[m as usize - 1]));
        let label = self.label.clone().unwrap_or_else(|| l.chart.value.clone());
        let row = match self.value(day) {
            Some(v) => (self.ink_tint(p), label, self.fmt.as_ref().map_or_else(|| metric_text(Some(v), l.decimal), |f| f(v))),
            None => (p.fg3, label, "—".to_string()),
        };
        let (x, top) = (f32::from(cell.rect.center().x - frame.origin.x), f32::from(cell.rect.origin.y - frame.origin.y));
        Some(floating(card(header, vec![row], p, mono), x, 14., (top - 10.).max(0.), frame.size.width, true, cx))
    }
}

/// Colore di un livello: 0 = `raised`, 1-4 = la tinta con opacità crescente.
fn level_color(level: u8, tint: Hsla, p: &Palette) -> Hsla {
    match level {
        0 => p.raised,
        l => tint.opacity(LEVEL_ALPHA[usize::from(l.min(4)) - 1]),
    }
}

impl Render for CalendarHeatmap {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, m) = (*k.palette(), k.theme.motion);
        if !self.has_data() {
            return empty_view(self.empty.as_ref(), cx.entity_id(), cx);
        }
        let (me, leave) = (cx.entity(), cx.entity());
        let (ink_font, ink_size) = (font(k.theme.fonts.mono), k.theme.type_scale.small.size);
        let tint = self.ink_tint(&p);
        let swatches = (0..5u8).map(|l| div().size(px(LEGEND_SWATCH)).rounded(px(LEGEND_SWATCH_RADIUS)).bg(level_color(l, tint, &p)));
        let own_height = self.fit_width && self.natural > 0.;
        div()
            .probe(|| super::shared::figure_probe([], cx))
            .map(|d| if self.fit_width { d.w_full() } else { d.size_full() })
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .id(("kosmos-heatmap", cx.entity_id()))
                    .relative()
                    .map(|d| if own_height { d.h(px(self.natural)) } else { d.flex_1().min_h(px(80.)) })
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
            .child(
                div()
                    .role(TypeRole::Small, cx) // componente: TypeStyled::role (stile del testo, non accessibilità)
                    .flex()
                    .items_center()
                    .justify_start()
                    .gap_2()
                    .text_color(p.fg3)
                    .child(Labels::get(cx).chart.less.clone())
                    .child(div().flex().gap(px(3.)).children(swatches))
                    .child(Labels::get(cx).chart.more.clone()),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{CalendarHeatmap, days_from_civil, level_of};

    #[test]
    fn range_follows_the_data_unless_given_and_invalid_dates_are_ignored() {
        let h = CalendarHeatmap::new().days(vec![((2026, 11, 3), 5.), ((2026, 2, 30), 9.), ((2026, 11, 10), 7.)]);
        let g = h.grid.unwrap();
        assert_eq!((g.last - g.first, h.values.len()), (7, 8));
        assert_eq!(h.value(g.first), Some(5.));
        assert_eq!(h.value(g.first + 3), None, "giorno assente = ignoto");
        let h = h.range((2026, 11, 1), (2026, 11, 14));
        assert_eq!(h.values.len(), 14);
        assert_eq!(h.value(days_from_civil((2026, 11, 10))), Some(7.));
    }

    #[test]
    fn nan_and_unknown_days_have_no_level_and_quartiles_come_from_data() {
        let h = CalendarHeatmap::new().days((1..=8).map(|d| ((2026, 11, d), if d == 4 { f64::NAN } else { f64::from(d) * 10. })).collect::<Vec<_>>());
        assert!(h.has_data());
        assert_eq!(h.value(days_from_civil((2026, 11, 4))), None);
        assert_eq!(level_of(10., &h.thresholds), 1);
        assert_eq!(level_of(80., &h.thresholds), 4);
        let fixed = h.levels([45., 90., 150.]);
        assert_eq!(fixed.thresholds, [45., 90., 150.]);
    }

    #[test]
    fn empty_input_has_no_grid_and_all_nan_is_empty() {
        assert!(CalendarHeatmap::new().grid.is_none());
        let h = CalendarHeatmap::new().days(vec![((2026, 11, 1), f64::NAN)]);
        assert!(!h.has_data());
    }

    #[test]
    fn duplicated_day_keeps_the_last_value() {
        let h = CalendarHeatmap::new().days(vec![((2026, 11, 1), 1.), ((2026, 11, 1), 2.)]);
        assert_eq!(h.value(days_from_civil((2026, 11, 1))), Some(2.));
    }

    #[test]
    fn an_infinite_value_is_unknown_and_a_single_value_gets_the_top_level() {
        let h = CalendarHeatmap::new().days(vec![((2026, 11, 1), f64::INFINITY), ((2026, 11, 2), 7.)]);
        assert_eq!(h.value(days_from_civil((2026, 11, 1))), None);
        assert_eq!(level_of(7., &h.thresholds), 4);
    }
}
