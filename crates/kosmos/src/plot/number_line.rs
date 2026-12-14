//! Retta reale con insiemi di soluzioni: intervalli pieni, estremi aperti o chiusi, frecce verso ±∞, etichette dei punti.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::paint::{endpoint, span_bar};
use crate::{IconName, Kosmos, Labels, TypeStyled, icon};

/// Un intervallo della retta: `None` come estremo = illimitato (freccia). Un punto isolato è `Interval::point(x)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub closed_from: bool,
    pub closed_to: bool,
}

impl Interval {
    pub fn new(from: Option<f64>, to: Option<f64>, closed_from: bool, closed_to: bool) -> Self {
        Self { from, to, closed_from, closed_to }
    }

    /// `[a , b]`.
    pub fn closed(a: f64, b: f64) -> Self {
        Self::new(Some(a), Some(b), true, true)
    }

    /// `(a , b)`.
    pub fn open(a: f64, b: f64) -> Self {
        Self::new(Some(a), Some(b), false, false)
    }

    /// `(−∞ , b)` o `(−∞ , b]` se `closed`.
    pub fn below(b: f64, closed: bool) -> Self {
        Self::new(None, Some(b), false, closed)
    }

    /// `(a , +∞)` o `[a , +∞)` se `closed`.
    pub fn above(a: f64, closed: bool) -> Self {
        Self::new(Some(a), None, closed, false)
    }

    /// Il punto isolato `{x}`.
    pub fn point(x: f64) -> Self {
        Self::closed(x, x)
    }

    /// Tutta la retta.
    pub fn all() -> Self {
        Self::new(None, None, false, false)
    }
}

/// Un punto sulla retta: posizione in frazione della larghezza (0 = sinistra, 1 = destra) e se è pieno.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineMark {
    pub at: f32,
    pub filled: bool,
}

/// Un tratto pieno fra due frazioni della larghezza, con le frecce se arriva al bordo perché illimitato.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRun {
    pub from: f32,
    pub to: f32,
    pub arrow_left: bool,
    pub arrow_right: bool,
}

/// Disposizione calcolata: tratti, punti e valori da etichettare (in ordine crescente, senza doppioni), tutti in frazioni.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberLineLayout {
    pub runs: Vec<LineRun>,
    pub marks: Vec<LineMark>,
    pub ticks: Vec<(f32, f64)>,
}

/// Margine ai lati, in frazione: stretto se gli intervalli sono tutti limitati, largo se ce n'è uno illimitato, così la
/// semiretta ha un tratto leggibile prima della freccia.
const EDGE: f32 = 0.08;
const EDGE_UNBOUNDED: f32 = 0.27;

/// Disposizione pura: gli estremi finiti si distribuiscono linearmente fra i margini e `1 - margine`; gli illimitati vanno al bordo.
/// Lo 0 ha la sua tacca ed etichetta se sta fra gli estremi o nel tratto illimitato che li continua.
/// Con un solo valore finito (un punto isolato, estremi coincidenti) quel valore sta al centro.
pub fn number_line_layout(intervals: &[Interval]) -> NumberLineLayout {
    let mut values: Vec<f64> = intervals.iter().flat_map(|i| [i.from, i.to]).flatten().filter(|v| v.is_finite()).collect();
    values.sort_by(f64::total_cmp);
    values.dedup();
    let (lo, hi) = (values.first().copied(), values.last().copied());
    let edge = if intervals.iter().any(|i| i.from.is_none() || i.to.is_none()) { EDGE_UNBOUNDED } else { EDGE };
    let at = |v: f64| -> f32 {
        match (lo, hi) {
            (Some(lo), Some(hi)) if hi > lo => edge + (1. - 2. * edge) * ((v - lo) / (hi - lo)) as f32,
            _ => 0.5,
        }
    };
    let mut runs = Vec::new();
    let mut marks: Vec<LineMark> = Vec::new();
    for i in intervals {
        let from = i.from.filter(|v| v.is_finite());
        let to = i.to.filter(|v| v.is_finite());
        let (a, b) = (from.map_or(0., at), to.map_or(1., at));
        if let (Some(x), Some(y)) = (from, to)
            && x == y
        {
            marks.push(LineMark { at: at(x), filled: true });
            continue;
        }
        runs.push(LineRun { from: a, to: b, arrow_left: from.is_none(), arrow_right: to.is_none() });
        if let Some(x) = from {
            marks.push(LineMark { at: at(x), filled: i.closed_from });
        }
        if let Some(y) = to {
            marks.push(LineMark { at: at(y), filled: i.closed_to });
        }
    }
    // Un punto pieno copre uno vuoto nello stesso posto (es. (−∞,2) ∪ {2}), e un solo disco per posizione.
    marks.sort_by(|a, b| a.at.total_cmp(&b.at).then(b.filled.cmp(&a.filled)));
    marks.dedup_by(|b, a| a.at == b.at);
    // L'origine si etichetta quando cade fra gli estremi o nel tratto illimitato (la freccia) che li continua, per orientarsi.
    let mut ticks: Vec<(f32, f64)> = values.iter().map(|v| (at(*v), *v)).collect();
    let zero_at = match (lo, hi) {
        (Some(l), Some(h)) if l < 0. && h > 0. => Some(at(0.)),
        (Some(l), _) if l > 0. && intervals.iter().any(|i| i.from.is_none()) => Some(at(l) * 0.5),
        (_, Some(h)) if h < 0. && intervals.iter().any(|i| i.to.is_none()) => Some((at(h) + 1.) * 0.5),
        _ => None,
    };
    if let Some(f) = zero_at {
        let i = ticks.partition_point(|t| t.0 < f);
        ticks.insert(i, (f, 0.));
    }
    NumberLineLayout { runs, marks, ticks }
}

/// Retta reale con le soluzioni di una disequazione: `NumberLine::new([Interval::below(-2., false), Interval::above(2., false)])`.
/// Altezza propria (~56 px), larghezza del contenitore. Etichette numeriche automatiche; `.labels` le sostituisce per valore.
#[derive(IntoElement)]
pub struct NumberLine {
    intervals: Vec<Interval>,
    labels: Vec<(f64, SharedString)>,
}

impl NumberLine {
    pub fn new(intervals: impl IntoIterator<Item = Interval>) -> Self {
        Self { intervals: intervals.into_iter().collect(), labels: Vec::new() }
    }

    /// Testo al posto del numero per un valore («−1/e», «π»); gli altri restano numeri.
    pub fn labels(mut self, labels: impl IntoIterator<Item = (f64, impl Into<SharedString>)>) -> Self {
        self.labels = labels.into_iter().map(|(v, t)| (v, t.into())).collect();
        self
    }
}

fn number_text(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    let s = if s == "-0" { "0".into() } else { s };
    s.replacen('-', "−", 1)
}

impl RenderOnce for NumberLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let layout = number_line_layout(&self.intervals);
        let (disc, bar) = (14., 6.);
        let row_h = 22.;
        let tick_h = 12.;
        let arrow = f32::from(s.icon);
        let decimal = Labels::get(cx).clone();
        let at = |f: f32| relative(f);
        let axis = div().absolute().left_0().right_0().top(px((row_h - 1.) / 2.)).h(px(1.)).bg(p.line_strong);
        let runs = layout.runs.iter().map(|r| {
            let y = (row_h - bar) / 2.;
            let mut d = div().absolute().top(px(y)).left(at(r.from)).w(at(r.to - r.from)).child(span_bar(bar, cx));
            if r.arrow_left {
                d = d.child(div().absolute().left(px(-4.)).top(px(-(arrow - bar) / 2.)).child(icon(IconName::ChevronLeft).size(px(arrow)).color(p.accent)));
            }
            if r.arrow_right {
                d = d.child(div().absolute().right(px(-4.)).top(px(-(arrow - bar) / 2.)).child(icon(IconName::ChevronRight).size(px(arrow)).color(p.accent)));
            }
            d
        });
        let origin = layout.ticks.iter().filter(|t| t.1 == 0.).map(|(f, _)| div().absolute().top(px((row_h - tick_h) / 2.)).left(at(*f)).w(px(1.)).h(px(tick_h)).bg(p.fg3));
        let marks = layout.marks.iter().map(|m| div().absolute().top(px((row_h - disc) / 2.)).left(at(m.at)).ml(px(-disc / 2.)).child(endpoint(disc, m.filled, cx)));
        let ticks = layout.ticks.iter().map(|(f, v)| {
            let text = self.labels.iter().find(|(x, _)| x == v).map(|(_, t)| t.clone()).unwrap_or_else(|| decimal.decimal(number_text(*v)).into());
            div().absolute().top_0().left(at(*f)).w(px(0.)).flex().justify_center().type_style(k.theme.type_scale.small, None).font_family(k.theme.fonts.mono).text_color(p.fg2).whitespace_nowrap().child(text)
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().relative().w_full().h(px(row_h)).child(axis).children(origin).children(runs).children(marks))
            .child(div().relative().w_full().h(px(18.)).children(ticks))
    }
}

#[cfg(test)]
mod tests {
    use super::{Interval, LineMark, number_line_layout, number_text};

    #[test]
    fn unbounded_sides_reach_the_edge_with_arrows() {
        let l = number_line_layout(&[Interval::below(-2., false), Interval::above(2., false)]);
        assert_eq!(l.runs.len(), 2);
        assert_eq!((l.runs[0].from, l.runs[0].arrow_left, l.runs[0].arrow_right), (0., true, false));
        assert_eq!((l.runs[1].to, l.runs[1].arrow_left, l.runs[1].arrow_right), (1., false, true));
        assert!(l.runs[0].to < l.runs[1].from);
        assert_eq!(l.marks.len(), 2);
        assert!(l.marks.iter().all(|m| !m.filled));
        assert_eq!(l.ticks.iter().map(|t| t.1).collect::<Vec<_>>(), [-2., 0., 2.]);
        assert!((l.runs[0].to - 0.27).abs() < 1e-6 && (l.runs[1].from - 0.73).abs() < 1e-6);
    }

    #[test]
    fn isolated_point_is_one_filled_mark_in_the_middle() {
        let l = number_line_layout(&[Interval::point(3.)]);
        assert!(l.runs.is_empty());
        assert_eq!(l.marks, [LineMark { at: 0.5, filled: true }]);
        assert_eq!(l.ticks, [(0.5, 3.)]);
    }

    #[test]
    fn coinciding_endpoints_share_one_mark_and_one_tick_and_filled_wins() {
        let l = number_line_layout(&[Interval::below(2., false), Interval::point(2.), Interval::above(2., false)]);
        assert_eq!(l.marks.len(), 1);
        assert!(l.marks[0].filled);
        // Un tick per il 2 e uno per lo 0, che sta nel tratto (−∞, 2).
        assert_eq!(l.ticks.iter().map(|t| t.1).collect::<Vec<_>>(), [0., 2.]);
        assert_eq!(l.runs.len(), 2);
    }

    #[test]
    fn bounded_interval_spans_inside_the_margins_and_keeps_closure() {
        let l = number_line_layout(&[Interval::new(Some(0.), Some(10.), true, false)]);
        assert_eq!(l.runs.len(), 1);
        assert!((l.runs[0].from - 0.08).abs() < 1e-6 && (l.runs[0].to - 0.92).abs() < 1e-6);
        assert_eq!((l.marks[0].filled, l.marks[1].filled), (true, false));
        assert!(number_line_layout(&[Interval::all()]).marks.is_empty());
        let all = number_line_layout(&[Interval::all()]);
        assert_eq!((all.runs[0].from, all.runs[0].to, all.runs[0].arrow_left, all.runs[0].arrow_right), (0., 1., true, true));
    }

    #[test]
    fn zero_is_ticked_inside_the_range_or_on_the_unbounded_side_only() {
        let zero = |l: &super::NumberLineLayout| l.ticks.iter().find(|t| t.1 == 0.).map(|t| t.0);
        // Fra gli estremi: sulla scala lineare.
        let l = number_line_layout(&[Interval::closed(-2., 6.)]);
        assert!((zero(&l).unwrap() - (0.08 + 0.84 * 0.25)).abs() < 1e-6);
        // Semiretta (−∞, 5): lo 0 sta sul tratto, a metà fra il bordo e il 5; (−∞, −3) no.
        let l = number_line_layout(&[Interval::below(5., false)]);
        assert!((zero(&l).unwrap() - 0.25).abs() < 1e-6, "{:?}", l.ticks);
        assert_eq!(zero(&number_line_layout(&[Interval::below(-3., false)])), None);
        // [−4, +∞): lo 0 a destra del −4.
        let l = number_line_layout(&[Interval::above(-4., true)]);
        assert!((zero(&l).unwrap() - 0.75).abs() < 1e-6);
        assert_eq!(zero(&number_line_layout(&[Interval::closed(1., 3.)])), None);
        // Un estremo che è 0 non raddoppia la tacca.
        assert_eq!(number_line_layout(&[Interval::above(0., true)]).ticks.len(), 1);
        let l = number_line_layout(&[Interval::below(5., false)]);
        assert!(l.ticks.windows(2).all(|w| w[0].0 <= w[1].0));
    }

    #[test]
    fn numbers_are_trimmed_and_use_the_true_minus() {
        assert_eq!(number_text(-2.), "−2");
        assert_eq!(number_text(0.5), "0.5");
        assert_eq!(number_text(-0.00001), "0");
        assert_eq!(number_text(100.), "100");
    }
}
