use std::rc::Rc;

use gpui_kit::component::input::InputEvent;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::tokens::mix;
use crate::labels::Labels;

use crate::{
    Button, Cell, Column, DataTable, DataTableEvent, EmptyState, ErrorState, Field, IconName, InputState, Kosmos, PageState, Skeleton, Split,
    TableSource,
};

/// Chip di filtro a scelta multipla: `id` stabile, `label` visibile.
#[derive(Clone, Debug)]
pub struct FilterChip {
    pub id: SharedString,
    pub label: SharedString,
}

impl FilterChip {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into() }
    }
}

/// Indici delle righe `0..rows` per cui `pred(riga, ricerca, chip attivi)` è vero; senza ricerca né chip tutte.
/// Gli indici sono quelli della sorgente originale: la tabella filtrata li rimappa su di essi.
pub fn apply_filters(rows: usize, query: &str, chips: &[usize], pred: impl Fn(usize, &str, &[usize]) -> bool) -> Vec<usize> {
    let q = query.trim();
    if q.is_empty() && chips.is_empty() {
        return (0..rows).collect();
    }
    (0..rows).filter(|&r| pred(r, q, chips)).collect()
}

/// Filtro predefinito sul testo: la ricerca deve comparire (senza maiuscole) in almeno una cella di testo o di stato.
pub fn text_matches(cells: impl IntoIterator<Item = Cell>, query: &str) -> bool {
    let q = query.to_lowercase();
    cells.into_iter().any(|c| match c {
        Cell::Text(t) | Cell::Status(_, t) => t.to_lowercase().contains(&q),
        _ => false,
    })
}

struct Filtered {
    inner: Rc<dyn TableSource>,
    map: Vec<usize>,
}

impl TableSource for Filtered {
    fn rows(&self) -> usize {
        self.map.len()
    }

    fn cell(&self, row: usize, col: usize) -> Cell {
        self.inner.cell(self.map[row], col)
    }
}

type RowFilter = Box<dyn Fn(usize, &str, &[usize]) -> bool>;
type RowDetail = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type EmptyAction = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Barra filtri (ricerca, chip, «N di M») sopra una [`DataTable`], con dettaglio opzionale della riga scelta in un
/// pannello a destra e stati vuoto/caricamento/errore. Senza `.filter(..)` la ricerca cerca nelle celle di testo.
pub struct DataView {
    id: SharedString,
    ncols: usize,
    source: Rc<dyn TableSource>,
    map: Vec<usize>,
    table: Entity<DataTable>,
    search: Entity<InputState>,
    chips: Vec<FilterChip>,
    active: Vec<usize>,
    filter: Option<RowFilter>,
    detail: Option<RowDetail>,
    selected: Option<usize>,
    state: PageState,
    empty_action: Option<EmptyAction>,
    _subs: Vec<Subscription>,
}

impl DataView {
    pub fn new(id: impl Into<SharedString>, columns: Vec<Column>, source: impl TableSource, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let source: Rc<dyn TableSource> = Rc::new(source);
        let map: Vec<usize> = (0..source.rows()).collect();
        let ncols = columns.len();
        let first = Filtered { inner: source.clone(), map: map.clone() };
        let table = cx.new(|cx| DataTable::new(columns, first, window, cx));
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(crate::labels::Labels::get(cx).common.search.clone()));
        let subs = vec![
            cx.subscribe(&table, |this, _, ev: &DataTableEvent, cx| {
                let DataTableEvent::Selected(row) = ev;
                this.selected = this.map.get(*row).copied();
                cx.notify();
            }),
            cx.subscribe_in(&search, window, |this, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    this.refilter(cx);
                }
            }),
        ];
        Self {
            id: id.into(),
            ncols,
            source,
            map,
            table,
            search,
            chips: Vec::new(),
            active: Vec::new(),
            filter: None,
            detail: None,
            selected: None,
            state: PageState::Ready,
            empty_action: None,
            _subs: subs,
        }
    }

    pub fn chips(mut self, chips: Vec<FilterChip>) -> Self {
        self.chips = chips;
        self
    }

    /// `f(riga originale, ricerca, indici dei chip attivi)`.
    pub fn filter(mut self, f: impl Fn(usize, &str, &[usize]) -> bool + 'static) -> Self {
        self.filter = Some(Box::new(f));
        self
    }

    /// Dettaglio della riga selezionata (indice originale) nel pannello a destra.
    pub fn detail(mut self, f: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.detail = Some(Box::new(f));
        self
    }

    /// Azione dello stato vuoto (di `PageState::Empty` e della tabella senza righe), di solito un `Button`. È una
    /// funzione perché un `AnyElement` si disegna una volta sola e lo stato si ridisegna a ogni fotogramma.
    pub fn empty_action(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.empty_action = Some(Box::new(f));
        self
    }

    /// Vuoto ed errore usano titolo e dettaglio di [`PageState`]; l'azione di `PageState` non si disegna (un `AnyElement` non si
    /// ridisegna a ogni fotogramma), come nel [`Workbench`].
    pub fn set_state(&mut self, state: PageState, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }

    /// Nuovi dati (stesse colonne); ricerca e chip restano applicati.
    pub fn set_source(&mut self, source: impl TableSource, cx: &mut Context<Self>) {
        self.source = Rc::new(source);
        self.refilter(cx);
    }

    /// Seleziona la riga originale `row` (apre il dettaglio); ignorata se il filtro la nasconde.
    pub fn select(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(pos) = self.map.iter().position(|&r| r == row) {
            self.table.update(cx, |t, cx| t.select(pos, cx));
        }
    }

    /// Riga originale selezionata.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).value();
        let (src, ncols) = (self.source.clone(), self.ncols);
        self.map = apply_filters(src.rows(), &query, &self.active, |r, q, chips| match &self.filter {
            Some(f) => f(r, q, chips),
            None => text_matches((0..ncols).map(|c| src.cell(r, c)), q),
        });
        self.selected = None;
        let next = Filtered { inner: self.source.clone(), map: self.map.clone() };
        self.table.update(cx, |t, cx| t.set_source(next, cx));
        cx.notify();
    }

    fn toggle_chip(&mut self, i: usize, cx: &mut Context<Self>) {
        match self.active.iter().position(|&c| c == i) {
            Some(p) => {
                self.active.remove(p);
            }
            None => self.active.push(i),
        }
        self.refilter(cx);
    }

    fn bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let search_label = crate::labels::Labels::get(cx).common.search.clone();
        let chips = self.chips.iter().enumerate().map(|(i, c)| {
            let on = self.active.contains(&i);
            let activate: crate::components::OnClick = Box::new(cx.listener(move |t, _, _, cx| t.toggle_chip(i, cx)));
            Control::new((self.id.clone(), i).into(), c.label.clone(), Role::Toggle).selected(on).activate(Some(activate)).build(s.control_radius(), window, cx, |lv, d| {
                d.flex()
                    .items_center()
                    .h(s.control_h_sm)
                    .px(sp.s3)
                    .rounded(s.control_radius())
                    .type_style(k.theme.type_scale.small, None)
                    .font_weight(FontWeight::MEDIUM)
                    .border_1()
                    .when(on, |d| d.bg(p.soft(p.accent)).border_color(p.accent).text_color(p.accent))
                    .when(!on, |d| d.bg(mix(p.raised, p.hover, lv.hover)).border_color(p.line).text_color(p.fg2))
                    .child(c.label.clone())
            })
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(sp.s2)
            .child(Field::new(&self.search).label(search_label).icon(IconName::Search))
            .children(chips)
            .child(
                div()
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg3)
                    .child(crate::labels::fill(&crate::labels::fill(&crate::labels::Labels::get(cx).common.count_of, "a", self.map.len()), "b", self.source.rows())),
            )
    }

    fn with_action(&self, e: EmptyState, window: &mut Window, cx: &mut App) -> EmptyState {
        match &self.empty_action {
            Some(f) => e.action(f(window, cx)),
            None => e,
        }
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let sp = Kosmos::get(cx).theme.space;
        match &self.state {
            PageState::Loading => div()
                .flex()
                .flex_col()
                .gap(sp.s3)
                .p(sp.s4)
                .children((0..8usize).map(|i| Skeleton::new((self.id.clone(), 1000 + i)).h(Kosmos::get(cx).theme.shape.row_h * 0.6)))
                .into_any_element(),
            PageState::Error { title, detail, .. } => {
                let e = ErrorState::new(title.clone());
                if let Some(d) = detail { e.detail(d.clone()) } else { e }.into_any_element()
            }
            PageState::Empty { title, detail, .. } => {
                let e = EmptyState::new(title.clone());
                let e = if let Some(d) = detail { e.detail(d.clone()) } else { e };
                self.with_action(e, window, cx).into_any_element()
            }
            PageState::Ready if self.source.rows() == 0 => {
                self.with_action(EmptyState::new(crate::labels::Labels::get(cx).data_view.empty.clone()), window, cx).into_any_element()
            }
            PageState::Ready if self.map.is_empty() => {
                let l = Labels::get(cx);
                EmptyState::new(l.common.no_results.clone()).icon(IconName::Search).detail(l.data_view.no_results_hint.clone()).into_any_element()
            }
            PageState::Ready => {
                let table = div().size_full().child(self.table.clone());
                let panel = self.selected.zip(self.detail.as_ref()).map(|(row, f)| f(row, window, cx));
                match panel {
                    None => table.into_any_element(),
                    Some(panel) => Split::horizontal((self.id.clone(), 5000usize))
                        .ratio(0.62)
                        .min(280., 240.)
                        .first(table)
                        .second(self.detail_panel(panel, cx))
                        .into_any_element(),
                }
            }
        }
    }

    fn detail_panel(&self, content: AnyElement, cx: &mut Context<Self>) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        let panel = div()
            .id(SharedString::from(format!("{}-detail", self.id)))
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(sp.s3)
            .p(sp.s4)
            .type_style(Kosmos::get(cx).theme.type_scale.body, None)
            .child(div().flex().justify_end().child(Button::new("dv-close", crate::labels::Labels::get(cx).common.close.clone()).ghost().icon(IconName::X).on_click(cx.listener( // componente: Button
                |t, _, _, cx| {
                    t.selected = None;
                    cx.notify();
                },
            ))))
            .child(content);
        crate::inspect::tracked(panel, self.id.clone(), crate::inspect::ScrollAxis::Y)
    }
}

impl Render for DataView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        // Senza righe all'origine la barra non serve: l'attenzione va all'azione dello stato vuoto.
        let bare = self.source.rows() == 0 || matches!(self.state, PageState::Empty { .. });
        div().flex().flex_col().size_full().min_h_0().gap(sp.s3).when(!bare, |d| d.child(self.bar(window, cx))).child(div().flex_1().min_h_0().child(self.body(window, cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Filtered, apply_filters, text_matches};
    use crate::{Cell, TableSource};
    use std::rc::Rc;

    const NAMES: [&str; 5] = ["Dispense", "Appunti", "Libro", "Esercizi", "Slide"];
    const KINDS: [usize; 5] = [0, 1, 0, 2, 0];

    fn pred(r: usize, q: &str, chips: &[usize]) -> bool {
        (q.is_empty() || NAMES[r].to_lowercase().contains(&q.to_lowercase())) && (chips.is_empty() || chips.contains(&KINDS[r]))
    }

    #[test]
    fn no_filter_returns_all_without_calling_pred() {
        assert_eq!(apply_filters(5, "", &[], |_, _, _| false), vec![0, 1, 2, 3, 4]);
        assert_eq!(apply_filters(5, "   ", &[], |_, _, _| false), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn query_maps_to_original_rows() {
        assert_eq!(apply_filters(5, "es", &[], pred), vec![3]);
        assert_eq!(apply_filters(5, "LI", &[], pred), vec![2, 4]);
    }

    #[test]
    fn chips_are_or_within_pred_and_combine_with_query() {
        assert_eq!(apply_filters(5, "", &[0], pred), vec![0, 2, 4]);
        assert_eq!(apply_filters(5, "li", &[0], pred), vec![2, 4]);
        assert_eq!(apply_filters(5, "", &[1, 2], pred), vec![1, 3]);
    }

    #[test]
    fn empty_source_and_no_match() {
        assert_eq!(apply_filters(0, "x", &[], pred), Vec::<usize>::new());
        assert_eq!(apply_filters(5, "zzz", &[], pred), Vec::<usize>::new());
    }

    #[test]
    fn filtered_source_maps_to_original() {
        struct Src;
        impl TableSource for Src {
            fn rows(&self) -> usize {
                5
            }
            fn cell(&self, row: usize, _: usize) -> Cell {
                Cell::text(NAMES[row])
            }
        }
        let f = Filtered { inner: Rc::new(Src), map: vec![3, 1] };
        assert_eq!(f.rows(), 2);
        assert_eq!(f.cell(0, 0), Cell::text("Esercizi"));
        assert_eq!(f.cell(1, 0), Cell::text("Appunti"));
    }

    #[test]
    fn default_text_match_ignores_numbers_and_case() {
        let cells = || vec![Cell::number(42.), Cell::text("Analisi"), Cell::Empty];
        assert!(text_matches(cells(), "ANAL"));
        assert!(!text_matches(cells(), "42"));
        assert!(!text_matches(cells(), "xyz"));
    }
}
