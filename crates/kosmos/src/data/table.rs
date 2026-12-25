use gpui_kit::component::table::{Column as GcColumn, ColumnSort, DataTable as GcTable, TableDelegate, TableEvent, TableState};
use gpui_kit::component::{Sizable, Size};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::rows::RowOptions;
use super::{Cell, Column, ColumnKind, Selection, TableSource, format_number_in, sort_order};
use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Labels, Pill};

/// Il delegate di gpui-component: tiene colonne, sorgente e la permutazione d'ordinamento (vuota = ordine dell'app).
pub(super) struct Grid {
    pub(super) cols: Vec<Column>,
    pub(super) source: Box<dyn TableSource>,
    pub(super) order: Vec<usize>,
    pub(super) sort: Option<(usize, bool)>,
}

impl Grid {
    pub(super) fn original(&self, view_row: usize) -> usize {
        self.order.get(view_row).copied().unwrap_or(view_row)
    }

    pub(super) fn resort(&mut self) {
        self.order = match self.sort {
            Some((col, asc)) => sort_order(self.source.as_ref(), col, asc),
            None => Vec::new(),
        };
    }
}

/// Giro dei clic sull'intestazione: crescente, decrescente, ordine dell'app.
/// Con `two_state` il clic dopo il decrescente torna al crescente, senza passare dall'ordine dell'app.
pub(super) fn next_sort(current: Option<(usize, bool)>, col: usize, two_state: bool) -> Option<(usize, bool)> {
    match current {
        Some((c, true)) if c == col => Some((col, false)),
        Some((c, false)) if c == col => {
            if two_state {
                Some((col, true))
            } else {
                None
            }
        }
        _ => Some((col, true)),
    }
}

impl TableDelegate for Grid {
    fn columns_count(&self, _: &App) -> usize {
        self.cols.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.source.rows()
    }

    fn column(&self, col_ix: usize, _: &App) -> GcColumn {
        let c = &self.cols[col_ix];
        let g = GcColumn::new(c.title.clone(), c.title.clone()).width(c.width);
        let mut g = if c.sortable { g.sortable() } else { g };
        g.align = c.align;
        match self.sort {
            Some((col, true)) if col == col_ix => g.sort(ColumnSort::Ascending),
            Some((col, false)) if col == col_ix => g.sort(ColumnSort::Descending),
            _ => g,
        }
    }

    // gpui-component ordina solo dal clic sull'icona; il clic sul titolo seleziona la colonna: qui l'intero titolo ordina.
    fn render_th(&mut self, col_ix: usize, window: &mut Window, cx: &mut Context<TableState<Self>>) -> impl IntoElement {
        let title = self.cols[col_ix].title.clone();
        if !self.cols[col_ix].sortable {
            let th = title.clone();
            return div().id(("kosmos-th", col_ix)).size_full().probe(|| Probe::new(Role::ColumnHeader).text(th)).child(title).into_any_element();
        }
        let me = cx.entity();
        let activate: crate::components::OnClick = Box::new(move |_, _, cx| {
            me.update(cx, |state, cx| {
                let g = state.delegate_mut();
                g.sort = next_sort(g.sort, col_ix, false);
                g.resort();
                state.refresh(cx);
                cx.notify();
            })
        });
        let radius = Kosmos::get(cx).theme.shape.r_sm;
        Control::new(("kosmos-th", col_ix).into(), title.clone(), Role::Button)
            .activate(Some(activate))
            .build(radius, window, cx, |_, d| d.size_full().items_center().child(div().w_full().child(title)))
            .into_any_element()
    }

    fn perform_sort(&mut self, col_ix: usize, sort: ColumnSort, _: &mut Window, cx: &mut Context<TableState<Self>>) {
        self.sort = match sort {
            ColumnSort::Default => None,
            ColumnSort::Ascending => Some((col_ix, true)),
            ColumnSort::Descending => Some((col_ix, false)),
        };
        self.resort();
        cx.notify();
    }

    fn render_td(&mut self, row_ix: usize, col_ix: usize, _: &mut Window, cx: &mut Context<TableState<Self>>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let cell = self.source.cell(self.original(row_ix), col_ix);
        cell_view(cell, self.cols[col_ix].kind, &k, Labels::get(cx).decimal)
    }
}

/// Il contenuto di una cella secondo il suo tipo di colonna: lo stesso nella tabella di gpui-component e in quella a righe.
pub(super) fn cell_view(cell: Cell, kind: ColumnKind, k: &Kosmos, decimal: char) -> AnyElement {
    let p = *k.palette();
    let decimals = match kind {
        ColumnKind::Number { decimals } => decimals,
        _ => 3,
    };
    let base = div().size_full().flex().items_center().overflow_hidden().whitespace_nowrap();
    match cell {
        Cell::Text(s) => base.text_ellipsis().child(crate::inspect::text(s)).into_any_element(),
        Cell::Number { value: Some(v), unit } if v.is_finite() => {
            base.justify_end().font_family(k.theme.fonts.mono).child(format_number_in(v, decimals, unit.as_deref(), decimal)).into_any_element()
        }
        Cell::Number { .. } => base.justify_end().font_family(k.theme.fonts.mono).text_color(p.fg3).child("—").into_any_element(),
        Cell::Status(tone, label) => base.child(Pill::new(label).tone(tone)).into_any_element(),
        Cell::Empty => base.into_any_element(),
    }
}

/// Evento di [`DataTable`]: `Selected` porta la riga **originale** (indice della sorgente), non la posizione ordinata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataTableEvent {
    Selected(usize),
}

/// Cambia la selezione della tabella a righe ([`DataTable::rows`]); la selezione è in [`DataTable::selection`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionChanged;

/// Tabella virtualizzata: ordinamento al clic sull'intestazione, colonne ridimensionabili, selezione di riga,
/// numeri a destra in font mono, righe alte `shape.row_h`. La permutazione si calcola una volta per clic.
pub struct DataTable {
    pub(super) state: Entity<TableState<Grid>>,
    pub(super) rows: Option<RowOptions>,
    pub(super) selection: Selection,
}

impl EventEmitter<DataTableEvent> for DataTable {}
impl EventEmitter<SelectionChanged> for DataTable {}

impl DataTable {
    pub fn new(columns: Vec<Column>, source: impl TableSource, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let grid = Grid { cols: columns, source: Box::new(source), order: Vec::new(), sort: None };
        let state = cx.new(|cx| TableState::new(grid, window, cx).col_resizable(true).sortable(true).row_selectable(true).col_selectable(false).col_movable(false));
        cx.subscribe(&state, |this, _, ev: &TableEvent, cx| match ev {
            TableEvent::SelectRow(view_row) => {
                let row = this.state.read(cx).delegate().original(*view_row);
                cx.emit(DataTableEvent::Selected(row));
            }
            // `refresh` rilegge le larghezze dal delegate: senza questo un ordinamento annullerebbe il ridimensionamento.
            TableEvent::ColumnWidthsChanged(widths) => this.state.update(cx, |s, _| {
                for (c, w) in s.delegate_mut().cols.iter_mut().zip(widths) {
                    c.width = *w;
                }
            }),
            _ => {}
        })
        .detach();
        Self { state, rows: None, selection: Selection::default() }
    }

    /// Seleziona la riga `row` (indice della sorgente, come in [`DataTableEvent::Selected`], che viene emesso).
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| {
            let g = s.delegate();
            let view = if g.order.is_empty() { row } else { g.order.iter().position(|&o| o == row).unwrap_or(row) };
            s.set_selected_row(view, cx);
        });
    }

    /// Sostituisce i dati (es. dopo un filtro) mantenendo l'ordinamento attivo.
    pub fn set_source(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
        self.replace_source(source, cx);
        self.selection = Selection::default();
        cx.notify();
    }

    /// Come [`set_source`](Self::set_source) ma tiene la selezione della tabella a righe per le chiavi
    /// ([`TableSource::key`]) ancora presenti; se ne perde, emette [`SelectionChanged`]. Per impostarla dall'app: [`DataTable::set_selection`].
    pub fn set_source_keep_selection(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
        self.replace_source(source, cx);
        let before = std::mem::take(&mut self.selection);
        let alive: std::collections::BTreeSet<usize> = {
            let g = self.state.read(cx).delegate();
            (0..g.source.rows()).map(|r| g.source.key(r)).collect()
        };
        self.selection = before.retain_keys(&alive);
        if self.selection != before {
            cx.emit(SelectionChanged);
        }
        cx.notify();
    }

    fn replace_source(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
        self.state.update(cx, |s, cx| {
            let g = s.delegate_mut();
            g.source = Box::new(source);
            g.resort();
            s.clear_selection(cx);
            s.refresh(cx);
        });
    }
}

impl Render for DataTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(o) = self.rows.clone() {
            return self.render_rows(&o, window, cx).into_any_element();
        }
        let k = *Kosmos::get(cx);
        let p = k.palette();
        // Righe alternate solo con superfici a livelli: senza, la tinta non si distinguerebbe dal fondo.
        let layered = p.surface != p.bg;
        let n = self.state.read(cx).delegate().source.rows();
        let tpl = Labels::get(cx).chart.table.clone();
        div().size_full().probe(|| Probe::new(Role::Table).text(crate::labels::fill(&tpl, "n", n))).child(GcTable::new(&self.state).stripe(layered).bordered(true).with_size(Size::Size(k.theme.shape.row_h))).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::next_sort;

    #[test]
    fn header_clicks_cycle_asc_desc_none() {
        let a = next_sort(None, 1, false);
        assert_eq!(a, Some((1, true)));
        let d = next_sort(a, 1, false);
        assert_eq!(d, Some((1, false)));
        assert_eq!(next_sort(d, 1, false), None);
        assert_eq!(next_sort(d, 2, false), Some((2, true)));
    }

    #[test]
    fn two_state_sort_goes_back_to_ascending() {
        let d = next_sort(next_sort(None, 1, true), 1, true);
        assert_eq!(d, Some((1, false)));
        assert_eq!(next_sort(d, 1, true), Some((1, true)));
    }
}
