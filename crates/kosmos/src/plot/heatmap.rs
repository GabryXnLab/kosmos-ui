//! Mappa di calore generica: righe × colonne con l'etichetta a sinistra (carico per giorno e ora, host × metrica).
//! Ogni cella è il colore del grafico con opacità `0,08 + 0,92 · v` (v in 0-1); il valore ignoto è il tratteggio `fg3`
//! di `StateTimeline`, mai zero né colore di stato. Nessuno stato interno: si ricostruisce a ogni render.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::state_timeline::{paint_hatch, tick_axis};
use crate::inspect::Inspect;
use crate::{Kosmos, TypeRole, TypeStyled};

/// Altezza di base di una cella e spazio verticale fra due righe (mockup di Iris: 18 e 2).
const CELL_H: Pixels = px(18.);
const ROW_GAP: f32 = 2.;
/// Spazio fra due celle contigue.
const CELL_GAP: f32 = 1.;
/// Opacità della cella a valore 0 e quanto ne aggiunge il valore 1: anche lo zero misurato resta visibile.
const ALPHA_MIN: f32 = 0.08;
const ALPHA_SPAN: f32 = 0.92;
/// Altezza della riga delle tacche sotto le righe e colonna delle etichette di base (mockup: 16 e 92).
const TICKS_H: f32 = 16.;
const LABEL_W: Pixels = px(92.);

/// Riga della mappa: etichetta e un valore per colonna, 0-1 (fuori intervallo si taglia), `None` = ignoto.
#[derive(Clone, Debug)]
pub struct HeatRow {
    label: SharedString,
    values: Vec<Option<f32>>,
}

impl HeatRow {
    pub fn new(label: impl Into<SharedString>, values: impl IntoIterator<Item = Option<f32>>) -> Self {
        Self { label: label.into(), values: values.into_iter().collect() }
    }
}

/// Celle di una riga di `cols` colonne larga `width` px: `(x, larghezza, opacità)` dal bordo sinistro, `None` = ignoto
/// (anche un valore non finito e le colonne oltre la fine di `values`, così le righe corte restano allineate).
pub fn heat_cells(values: &[Option<f32>], cols: usize, width: f32) -> Vec<(f32, f32, Option<f32>)> {
    if cols == 0 || width <= 0. {
        return Vec::new();
    }
    let cw = width / cols as f32;
    (0..cols)
        .map(|j| {
            let v = values.get(j).copied().flatten().filter(|v| v.is_finite());
            (j as f32 * cw, (cw - CELL_GAP).max(CELL_GAP), v.map(|v| ALPHA_MIN + ALPHA_SPAN * v.clamp(0., 1.)))
        })
        .collect()
}

/// Mappa di calore: `Heatmap::new([HeatRow::new("lun", [Some(0.2), None, Some(0.9)])])`
/// `.ticks([(0., "00"), (0.5, "12"), (1., "24")])`. Colonne = la riga più lunga. Altezza = righe × (cella + 2 px)
/// (+ 16 con le tacche): niente altezza fissa attorno.
#[derive(IntoElement)]
pub struct Heatmap {
    rows: Vec<HeatRow>,
    ticks: Vec<(f32, SharedString)>,
    label_width: Pixels,
    cell_height: Pixels,
    color: Option<Hsla>,
}

impl Heatmap {
    pub fn new(rows: impl IntoIterator<Item = HeatRow>) -> Self {
        Self { rows: rows.into_iter().collect(), ticks: Vec::new(), label_width: LABEL_W, cell_height: CELL_H, color: None }
    }

    /// Tacche dell'asse x sotto le righe: `(frazione 0-1 della larghezza, testo)`; 0 a sinistra, 1 a destra, le altre
    /// al centro.
    pub fn ticks<S: Into<SharedString>>(mut self, ticks: impl IntoIterator<Item = (f32, S)>) -> Self {
        self.ticks = ticks.into_iter().map(|(f, t)| (f.clamp(0., 1.), t.into())).collect();
        self
    }

    /// Larghezza della colonna delle etichette (92 px di base); `px(0.)` la toglie.
    pub fn label_width(mut self, w: Pixels) -> Self {
        self.label_width = w;
        self
    }

    /// Altezza di una cella (18 px di base; 14 per una mappa compatta come 7 giorni × 24 ore).
    pub fn cell_height(mut self, h: Pixels) -> Self {
        self.cell_height = h;
        self
    }

    /// Colore pieno delle celle, da un token (`palette.series(1)`); di base l'accento del preset.
    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }
}

impl RenderOnce for Heatmap {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let color = self.color.unwrap_or(p.accent);
        let radius = k.theme.shape.r_xs * 0.25;
        let (label_w, gap, cell_h) = (self.label_width, k.theme.space.s2, self.cell_height);
        let cols = self.rows.iter().map(|r| r.values.len()).max().unwrap_or(0);
        let names: Vec<SharedString> = self.rows.iter().map(|r| r.label.clone()).collect();
        let rows = self.rows.into_iter().map(move |row| {
            let values = row.values;
            let cells = canvas(
                |_, _, _| (),
                move |b, _, w, _| {
                    for (x, cw, alpha) in heat_cells(&values, cols, f32::from(b.size.width)) {
                        let cb = Bounds::new(point(b.origin.x + px(x), b.origin.y), size(px(cw), b.size.height));
                        let r = radius.min(px(cw / 2.));
                        match alpha {
                            Some(a) => w.paint_quad(fill(cb, color.opacity(a)).corner_radii(r)),
                            None => paint_hatch(w, cb, r, &p),
                        }
                    }
                },
            )
            .flex_1()
            .min_w_0()
            .h_full();
            div()
                .flex()
                .items_center()
                .h(cell_h)
                .mb(px(ROW_GAP))
                .when(label_w > px(0.), |d| {
                    d.child(div().flex_none().w(label_w).overflow_hidden().pr(gap).text_color(p.fg2).child(div().truncate().child(crate::inspect::text(row.label))))
                })
                .child(cells)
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

#[cfg(test)]
mod tests {
    use super::heat_cells;

    #[test]
    fn cells_split_the_width_with_a_gap() {
        let c = heat_cells(&[Some(0.), Some(1.)], 2, 200.);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].0, c[0].1), (0., 99.));
        assert_eq!((c[1].0, c[1].1), (100., 99.));
    }

    #[test]
    fn opacity_follows_the_value_and_is_clamped() {
        let c = heat_cells(&[Some(0.), Some(0.5), Some(1.), Some(-2.), Some(7.)], 5, 50.);
        let a: Vec<f32> = c.iter().map(|c| c.2.unwrap()).collect();
        assert!((a[0] - 0.08).abs() < 1e-6, "lo zero misurato resta visibile");
        assert!((a[1] - 0.54).abs() < 1e-6);
        assert!((a[2] - 1.).abs() < 1e-6);
        assert_eq!((a[3], a[4]), (a[0], a[2]));
    }

    #[test]
    fn unknown_is_not_zero() {
        let c = heat_cells(&[None, Some(f32::NAN), Some(0.)], 3, 30.);
        assert_eq!(c[0].2, None);
        assert_eq!(c[1].2, None, "non finito = ignoto");
        assert!(c[2].2.is_some());
    }

    #[test]
    fn short_rows_pad_with_unknown() {
        let c = heat_cells(&[Some(0.3)], 4, 40.);
        assert_eq!(c.len(), 4);
        assert!(c[1..].iter().all(|c| c.2.is_none()));
        assert_eq!(c[3].0, 30.);
    }

    #[test]
    fn degenerate_sizes_draw_nothing_or_a_visible_cell() {
        assert!(heat_cells(&[Some(1.)], 0, 100.).is_empty());
        assert!(heat_cells(&[Some(1.)], 1, 0.).is_empty());
        assert!(heat_cells(&[Some(1.); 400], 400, 100.).iter().all(|c| c.1 >= 1.), "celle strette restano visibili");
    }
}
