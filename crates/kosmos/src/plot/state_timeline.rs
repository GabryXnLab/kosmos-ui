//! Timeline di stati categorici: righe × tempo, ogni riga con l'etichetta a sinistra e segmenti contigui di stato
//! (disponibilità di servizi e host, esecuzioni pianificate, tunnel). Ogni segmento è largo quanto la sua durata sul
//! totale della riga; lo stato ignoto è un tratteggio diagonale `fg3` con contorno tratteggiato `fg3`, mai zero, vuoto o rosso.
//! Nessuno stato interno: si ricostruisce a ogni render come `SparkStrip`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::render::{Align, Ink, text};
use crate::inspect::Inspect;
use crate::{Kosmos, Palette, TypeRole, TypeStyled};

/// Altezza di una riga e della barra al suo interno (mockup di Iris: 22 e 12).
const ROW_H: f32 = 22.;
const BAR_H: f32 = 12.;
/// Spazio fra due segmenti contigui e larghezza minima di un segmento, perché uno stato breve resti visibile.
const SEG_GAP: f32 = 1.;
const SEG_MIN: f32 = 1.;
/// Altezza della riga delle tacche dell'asse x sotto le righe.
const TICKS_H: f32 = 18.;
/// Colonna delle etichette di base; `label_width(px(0.))` la toglie.
const LABEL_W: Pixels = px(104.);
/// Passo, spessore e opacità (su `fg3`) del tratteggio dello stato ignoto: il motivo `k-hatch` del mockup di Iris.
const HATCH_STEP: f32 = 6.;
const HATCH_W: f32 = 2.;
const HATCH_ALPHA: f32 = 0.55;
/// Opacità di `fg3` per lo stato spento: presente ma in secondo piano.
const OFF_ALPHA: f32 = 0.35;

/// Stato di un segmento. `Unknown` = non letto (tratteggio), `Off` = spento di proposito (`fg3` tenue),
/// `Run` = in esecuzione (accento; se il preset ha `info` uguale all'accento, come Athena, `series(5)` per non
/// confonderlo con `Info`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateKind {
    Ok,
    Warn,
    Err,
    Off,
    Unknown,
    Info,
    Run,
}

impl StateKind {
    /// Riempimento del segmento; `None` per `Unknown`, che si disegna tratteggiato (anche nelle legende dell'app).
    pub fn color(self, p: &Palette) -> Option<Hsla> {
        match self {
            StateKind::Ok => Some(p.ok),
            StateKind::Warn => Some(p.warn),
            StateKind::Err => Some(p.err),
            StateKind::Off => Some(p.fg3.opacity(OFF_ALPHA)),
            StateKind::Unknown => None,
            StateKind::Info => Some(p.info),
            StateKind::Run => Some(if p.accent == p.info { p.series(5) } else { p.accent }),
        }
    }
}

/// Riga della timeline: etichetta e segmenti `(stato, durata)` in ordine di tempo; la durata è in qualunque unità,
/// conta solo la proporzione sul totale della riga.
#[derive(Clone, Debug)]
pub struct StateRow {
    label: SharedString,
    segments: Vec<(StateKind, f32)>,
}

impl StateRow {
    pub fn new(label: impl Into<SharedString>, segments: impl IntoIterator<Item = (StateKind, f32)>) -> Self {
        Self { label: label.into(), segments: segments.into_iter().collect() }
    }
}

/// Segmenti di una riga larga `width` px: `(stato, x, larghezza)` dal bordo sinistro. Durate non finite o non positive
/// si scartano; una riga senza durate è tutta ignota (non vuota). Fra due segmenti resta `SEG_GAP`, ognuno è largo
/// almeno `SEG_MIN`.
pub fn state_spans(segments: &[(StateKind, f32)], width: f32) -> Vec<(StateKind, f32, f32)> {
    let valid = |d: f32| d.is_finite() && d > 0.;
    let total: f32 = segments.iter().map(|s| s.1).filter(|d| valid(*d)).sum();
    if total <= 0. || width <= 0. {
        return vec![(StateKind::Unknown, 0., width.max(0.))];
    }
    let mut x = 0.;
    let mut out = Vec::with_capacity(segments.len());
    for &(kind, d) in segments.iter().filter(|s| valid(s.1)) {
        let w = width * d / total;
        out.push((kind, x, (w - SEG_GAP).max(SEG_MIN)));
        x += w;
    }
    out
}

/// Tratti del tratteggio a 45° (dal basso a sinistra all'alto a destra) che attraversano il rettangolo
/// `(x, y, larghezza, altezza)`, già tagliati ai bordi: `((x0, y0), (x1, y1))`, un tratto ogni `step` px in orizzontale.
pub fn hatch_lines(x: f32, y: f32, w: f32, h: f32, step: f32) -> Vec<((f32, f32), (f32, f32))> {
    let mut out = Vec::new();
    if w <= 0. || h <= 0. || step <= 0. {
        return out;
    }
    // Rette x + y = c nel riquadro (y verso il basso, quindi «/»): c da 0 (angolo in alto a sinistra) a w + h.
    let mut c = step / 2.;
    while c < w + h {
        let (a, b) = ((c - h).max(0.), c.min(w));
        out.push(((x + a, y + c - a), (x + b, y + c - b)));
        c += step;
    }
    out
}

fn paint_unknown(w: &mut Window, b: Bounds<Pixels>, r: Pixels, p: &Palette) {
    paint_hatch(w, b, r, p);
    w.paint_quad(quad(b, r, transparent_black(), px(1.), p.fg3, BorderStyle::Dashed));
}

/// Riempimento dell'ignoto senza contorno: `surface` e tratteggio `fg3` al 55 %, tagliato a `b` (anche per `Heatmap`).
pub(super) fn paint_hatch(w: &mut Window, b: Bounds<Pixels>, r: Pixels, p: &Palette) {
    w.paint_quad(fill(b, p.surface).corner_radii(r));
    let (x, y) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let lines = hatch_lines(x, y, f32::from(b.size.width), f32::from(b.size.height), HATCH_STEP);
    w.with_content_mask(Some(ContentMask { bounds: b }), |w| {
        for (a, c) in lines {
            let mut path = PathBuilder::stroke(px(HATCH_W));
            path.move_to(point(px(a.0), px(a.1)));
            path.line_to(point(px(c.0), px(c.1)));
            if let Ok(path) = path.build() {
                w.paint_path(path, p.fg3.opacity(HATCH_ALPHA));
            }
        }
    });
}

/// Timeline di stati: `StateTimeline::new(vec![StateRow::new("api", [(StateKind::Ok, 90.), (StateKind::Err, 10.)])])`
/// `.ticks([(0., "24 h fa"), (1., "ora")])`. Altezza = righe × 22 px (+ 18 con le tacche): niente altezza fissa attorno.
#[derive(IntoElement)]
pub struct StateTimeline {
    rows: Vec<StateRow>,
    ticks: Vec<(f32, SharedString)>,
    label_width: Pixels,
}

impl StateTimeline {
    pub fn new(rows: impl IntoIterator<Item = StateRow>) -> Self {
        Self { rows: rows.into_iter().collect(), ticks: Vec::new(), label_width: LABEL_W }
    }

    /// Tacche dell'asse x sotto le righe: `(frazione 0-1 della larghezza, testo)`; 0 si allinea a sinistra, 1 a destra,
    /// le altre al centro.
    pub fn ticks<S: Into<SharedString>>(mut self, ticks: impl IntoIterator<Item = (f32, S)>) -> Self {
        self.ticks = ticks.into_iter().map(|(f, t)| (f.clamp(0., 1.), t.into())).collect();
        self
    }

    /// Larghezza della colonna delle etichette (104 px di base); `px(0.)` la toglie (una riga sola in una card).
    pub fn label_width(mut self, w: Pixels) -> Self {
        self.label_width = w;
        self
    }
}

impl RenderOnce for StateTimeline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let radius = k.theme.shape.r_xs * 0.25;
        let (label_w, gap) = (self.label_width, k.theme.space.s2);
        let names: Vec<SharedString> = self.rows.iter().map(|r| r.label.clone()).collect();
        let label_cell = move |d: Div| d.flex_none().w(label_w).overflow_hidden();
        let rows = self.rows.into_iter().map(move |row| {
            let segments = row.segments;
            let bar = canvas(
                |_, _, _| (),
                move |b, _, w, _| {
                    for (kind, x, sw) in state_spans(&segments, f32::from(b.size.width)) {
                        let sb = Bounds::new(point(b.origin.x + px(x), b.origin.y), size(px(sw), b.size.height));
                        let r = radius.min(px(sw / 2.));
                        match kind.color(&p) {
                            Some(c) => w.paint_quad(fill(sb, c).corner_radii(r)),
                            None => paint_unknown(w, sb, r, &p),
                        }
                    }
                },
            )
            .flex_1()
            .min_w_0()
            .h(px(BAR_H));
            div()
                .flex()
                .items_center()
                .h(px(ROW_H))
                .when(label_w > px(0.), |d| d.child(label_cell(div()).pr(gap).text_color(p.fg2).child(div().truncate().child(crate::inspect::text(row.label)))))
                .child(bar)
        });
        let tick_row = (!self.ticks.is_empty()).then(|| tick_axis(self.ticks, label_w, &k, TICKS_H));
        div()
            .probe(|| super::chart::shared::figure_probe(names.iter(), cx))
            .w_full()
            .flex()
            .flex_col()
            .role(TypeRole::Small, cx) // componente: TypeStyled::role (stile del testo, non accessibilità)
            .children(rows)
            .children(tick_row)
    }
}

/// Riga delle tacche sotto un grafico a righe (`StateTimeline`, `Heatmap`): una colonna vuota larga `label_w` e
/// l'asse con `(frazione, testo)` in mono `fg3`; 0 a sinistra, 1 a destra, le altre centrate.
pub(super) fn tick_axis(ticks: Vec<(f32, SharedString)>, label_w: Pixels, k: &crate::Kosmos, height: f32) -> Div {
    let p = *k.palette();
    let ink_font = font(k.theme.fonts.mono);
    let size = k.theme.type_scale.small.size;
    let axis = canvas(
        |_, _, _| (),
        move |b, _, w, cx| {
            let ink = Ink { p: &p, font: ink_font.clone(), size };
            for (f, t) in &ticks {
                let align = if *f <= 0. { Align::Left } else if *f >= 1. { Align::Right } else { Align::Center };
                let at = point(b.origin.x + b.size.width * *f, b.origin.y + (b.size.height - size * 1.3) * 0.5);
                text(w, cx, &ink, t, at, p.fg3, align);
            }
        },
    )
    .flex_1()
    .min_w_0()
    .h_full();
    div().flex().h(px(height)).when(label_w > px(0.), |d| d.child(div().flex_none().w(label_w))).child(axis)
}

#[cfg(test)]
mod tests {
    use super::{StateKind::*, hatch_lines, state_spans};

    #[test]
    fn spans_are_proportional_with_a_gap() {
        let s = state_spans(&[(Ok, 75.), (Err, 25.)], 400.);
        assert_eq!(s, vec![(Ok, 0., 299.), (Err, 300., 99.)]);
    }

    #[test]
    fn short_states_stay_visible() {
        let s = state_spans(&[(Ok, 999.), (Err, 1.)], 200.);
        assert_eq!(s.len(), 2);
        assert!(s[1].2 >= 1.);
    }

    #[test]
    fn no_data_is_unknown_not_empty() {
        assert_eq!(state_spans(&[], 120.), vec![(Unknown, 0., 120.)]);
        assert_eq!(state_spans(&[(Ok, 0.), (Warn, f32::NAN), (Err, -3.)], 50.), vec![(Unknown, 0., 50.)]);
        // Le durate non valide si scartano, le altre restano proporzionali.
        assert_eq!(state_spans(&[(Ok, 1.), (Warn, f32::NAN), (Off, 1.)], 10.), vec![(Ok, 0., 4.), (Off, 5., 4.)]);
    }

    #[test]
    fn unknown_has_no_status_colour() {
        let p = *crate::presets::athena().palette(true);
        assert_eq!(Unknown.color(&p), None);
        assert_eq!(Err.color(&p), Some(p.err));
        assert_ne!(Run.color(&p), Info.color(&p), "in esecuzione ≠ informazione anche con info = accento");
        let mono = *crate::presets::riftgate_mono().palette(true);
        assert_eq!(Run.color(&mono), Some(mono.accent));
        assert!(Off.color(&p).is_some_and(|c| c.a < p.fg3.a));
    }

    #[test]
    fn hatch_stays_inside_the_box() {
        let l = hatch_lines(10., 20., 30., 12., 6.);
        assert_eq!(l.len(), 7); // c = 3, 9, …, 39 < 42
        for ((x0, y0), (x1, y1)) in &l {
            for (x, y) in [(x0, y0), (x1, y1)] {
                assert!((10. ..=40.).contains(x) && (20. ..=32.).contains(y), "{x},{y}");
            }
            assert!(((x1 - x0) - (y0 - y1)).abs() < 1e-4, "45°");
        }
        assert!(hatch_lines(0., 0., 0., 12., 6.).is_empty());
    }
}
