//! Righe interattive di [`DataTable`]: selezione multipla per chiave, azioni in hover, menu contestuale per riga e di
//! sfondo, decorazione per riga, doppio clic. Opzionali: senza [`DataTable::rows`] la tabella resta quella di gpui-component.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;
use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};

use super::table::{cell_view, next_sort};
use super::{Column, DataTable, DataTableEvent, Selection};
use super::table::SelectionChanged;
use crate::panels::{MenuEntry, context_menu, menu_from_entries};
use crate::{IconName, Kosmos, icon, mix};

type Run = Rc<dyn Fn(usize, &mut Window, &mut App)>;
/// Voci del menu di una riga: chiave cliccata e selezione corrente (se la riga non è selezionata, il clic destro l'ha già
/// resa l'unica selezionata).
type RowMenu = Rc<dyn Fn(usize, &Selection) -> Vec<MenuEntry>>;
/// Azioni visibili solo sulla riga sotto il mouse.
pub type RowActions = Rc<dyn Fn(usize) -> Vec<AnyElement>>;
type DecorateBg = Rc<dyn Fn(Stateful<Div>) -> Stateful<Div>>;
type Decorate = Rc<dyn Fn(usize, Stateful<Div>) -> Stateful<Div>>;

/// Lo spazio sotto le righe: un suo menu del tasto destro e, se serve, ciò che lo rende un bersaglio (per esempio di un trascinamento).
#[derive(Clone)]
pub struct RowBackground {
    id: &'static str,
    menu: Rc<dyn Fn() -> Vec<MenuEntry>>,
    decorate: Option<DecorateBg>,
}

impl RowBackground {
    pub fn new(id: &'static str, menu: impl Fn() -> Vec<MenuEntry> + 'static) -> Self {
        Self { id, menu: Rc::new(menu), decorate: None }
    }

    pub fn decorate(mut self, f: impl Fn(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.decorate = Some(Rc::new(f));
        self
    }
}

/// Opzioni della tabella a righe interattive. Tutte facoltative; la selezione è multipla (Ctrl/Shift) salvo [`RowOptions::single_select`].
#[derive(Clone, Default)]
pub struct RowOptions {
    on_primary: Option<Run>,
    menu: Option<RowMenu>,
    actions: Option<RowActions>,
    decorate: Option<Decorate>,
    background: Option<RowBackground>,
    single: bool,
}

impl RowOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Doppio clic: l'azione primaria della riga (riceve la chiave).
    pub fn on_primary(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_primary = Some(Rc::new(f));
        self
    }

    /// Menu del tasto destro. Le voci si calcolano all'apertura, con la selezione di quel momento.
    pub fn menu(mut self, f: impl Fn(usize, &Selection) -> Vec<MenuEntry> + 'static) -> Self {
        self.menu = Some(Rc::new(f));
        self
    }

    /// Elementi (di solito `IconButton`) mostrati a destra solo con il mouse sulla riga.
    pub fn actions(mut self, f: impl Fn(usize) -> Vec<AnyElement> + 'static) -> Self {
        self.actions = Some(Rc::new(f));
        self
    }

    /// L'app aggiunge ciò che la tabella non sa (trascinamento, bersagli) a ogni riga.
    pub fn decorate(mut self, f: impl Fn(usize, Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.decorate = Some(Rc::new(f));
        self
    }

    pub fn background(mut self, b: RowBackground) -> Self {
        self.background = Some(b);
        self
    }

    /// Una sola riga selezionata: Ctrl e Shift valgono come un clic semplice.
    pub fn single_select(mut self) -> Self {
        self.single = true;
        self
    }

    pub fn is_single(&self) -> bool {
        self.single
    }
}

fn sized<E: Styled>(c: &Column, d: E) -> E {
    if c.grow { d.flex_1().min_w(c.width / 2.) } else { d.w(c.width).flex_none() }
}

fn cols(d: Div, pad: Pixels, gap: Pixels) -> Div {
    d.flex().items_center().gap(gap).px(pad)
}

impl DataTable {
    /// Passa alla tabella a righe interattive (stesso aspetto della tabella di Riftgate). I dati restano un `TableSource`;
    /// la chiave di riga è `TableSource::key`.
    pub fn rows(mut self, options: RowOptions) -> Self {
        self.rows = Some(options);
        self
    }

    pub fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Imposta la selezione (per esempio ricostruita dall'app dopo una rilettura): non emette eventi.
    pub fn set_selection(&mut self, selection: Selection, cx: &mut Context<Self>) {
        self.selection = selection;
        cx.notify();
    }

    fn order_keys(&self, cx: &App) -> Vec<usize> {
        let g = self.state.read(cx).delegate();
        (0..g.source.rows()).map(|v| g.source.key(g.original(v))).collect()
    }

    /// Clic su una riga: semplice = solo questa; Ctrl aggiunge o toglie; Shift estende dall'ancora.
    pub fn select_key(&mut self, key: usize, ctrl: bool, shift: bool, cx: &mut Context<Self>) {
        let single = self.rows.as_ref().is_some_and(RowOptions::is_single);
        let order = self.order_keys(cx);
        let before = self.selection.clone();
        let (ctrl, shift) = if single { (false, false) } else { (ctrl, shift) };
        self.selection.click(key, &order, ctrl, shift);
        if self.selection != before {
            cx.emit(SelectionChanged);
            if self.selection.primary() != before.primary()
                && let Some(k) = self.selection.primary()
            {
                cx.emit(DataTableEvent::Selected(k));
            }
            cx.notify();
        }
    }

    fn toggle_sort(&mut self, col: usize, cx: &mut Context<Self>) {
        let two_state = Kosmos::get(cx).theme.controls.table_sort == crate::SortCycle::TwoState;
        self.state.update(cx, |s, _| {
            let g = s.delegate_mut();
            g.sort = next_sort(g.sort, col, two_state);
            g.resort();
        });
        cx.notify();
    }

    pub(super) fn render_rows(&mut self, o: &RowOptions, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let this = cx.entity();
        let state = self.state.clone();
        let (columns, sort, n) = {
            let g = self.state.read(cx).delegate();
            (g.cols.clone(), g.sort, g.source.rows())
        };
        let (pad, gap) = (sp.s3, sp.s3);

        let header = cols(div(), pad, gap).h(s.control_h_sm + sp.s1_5).flex_none().border_b_1().border_color(p.line).children(columns.iter().enumerate().map(|(i, col)| {
            let active = sort.filter(|(sc, _)| *sc == i);
            let (fg, hover) = (if active.is_some() { p.fg } else { p.fg3 }, p.fg2);
            let this = this.clone();
            let (title, arrow) = (col.title.clone(), active.map(|(_, asc)| icon(if asc { IconName::ArrowUp } else { IconName::ArrowDown }).size(s.icon_xs).color(p.fg2)));
            if col.sortable {
                let activate: crate::components::OnClick = Box::new(move |_, _, cx| this.update(cx, |t, cx| t.toggle_sort(i, cx)));
                let ctl = Control::new(("kosmos-th", i).into(), title.clone(), Role::Button).activate(Some(activate));
                sized(col, ctl.build(s.r_sm, window, cx, |lv, d| {
                    d.flex()
                        .items_center()
                        .justify_start()
                        .gap(sp.s1)
                        .type_style(k.theme.type_scale.eyebrow, Some(k.theme.type_scale.eyebrow.size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(mix(fg, hover, lv.hover))
                        .child(title)
                        .children(arrow)
                }))
                .into_any_element()
            } else {
                let th = title.clone();
                sized(col, div().id(("kosmos-th", i))).probe(|| Probe::new(Role::ColumnHeader).text(th)).flex().items_center().gap(sp.s1).type_style(k.theme.type_scale.eyebrow, Some(k.theme.type_scale.eyebrow.size)).font_weight(FontWeight::MEDIUM).text_color(fg).child(title).children(arrow).into_any_element()
            }
        }));

        let id = ElementId::from(("kosmos-rows", this.entity_id().as_u64()));
        let opts = o.clone();
        let has_background = opts.background.is_some();
        let body = uniform_list(id, n, {
            let this = this.clone();
            let opts = opts.clone();
            move |range, window, cx| {
                let keys: Vec<_> = {
                    let g = state.read(cx).delegate();
                    range.clone().map(|vr| g.source.key(g.original(vr))).collect()
                };
                let mut hovers: std::collections::VecDeque<_> =
                    keys.iter().map(|key| crate::components::hover_level(&ElementId::from(("kosmos-row", *key)), window, cx)).collect();
                let no_hover = crate::components::hover_off(window);
                let g = state.read(cx).delegate();
                let selection = this.read(cx).selection.clone();
                let decimal = crate::Labels::get(cx).decimal;
                range
                    .map(|vr| {
                        let orig = g.original(vr);
                        let key = g.source.key(orig);
                        let sel = selection.contains(key);
                        let group = SharedString::from(format!("kosmos-row-{key}"));
                        let (hover_bg, raised) = (p.surface, p.raised);
                        let (t_click, t_ctx) = (this.clone(), this.clone());
                        let (hover, on_hover) = hovers.pop_front().expect("un livello per riga");
                        let on_primary = opts.on_primary.clone();
                        let row = cols(div(), pad, gap)
                            .id(("kosmos-row", key))
                            .group(group.clone())
                            .relative()
                            .w_full()
                            .h(s.row_h)
                            .flex_none()
                            .rounded(s.r_md)
                            .type_style(k.theme.type_scale.body, None)
                            .text_color(p.fg)
                            .border_b_1()
                            .border_color(p.line)
                            .cursor_pointer()
                            .when(sel, |d| d.bg(raised))
                            // La selezione porta l'accento: una tacca a sinistra, il fondo resta neutro.
                            .when(sel, |d| d.child(div().absolute().left_0().top(sp.s3).bottom(sp.s3).w(s.stroke).rounded_full().bg(p.accent)))
                            .when(!sel, |d| d.bg(hover_bg.opacity(hover)).on_hover(on_hover))
                            .on_click(move |ev: &ClickEvent, w, cx| {
                                let m = ev.modifiers();
                                t_click.update(cx, |t, cx| t.select_key(key, m.control, m.shift, cx));
                                if ev.click_count() == 2
                                    && !m.control
                                    && !m.shift
                                    && let Some(f) = &on_primary
                                {
                                    f(key, w, cx);
                                }
                            })
                            .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                                t_ctx.update(cx, |t, cx| {
                                    if !t.selection.contains(key) {
                                        t.select_key(key, false, false, cx);
                                    }
                                });
                            });
                        let row = match &opts.decorate {
                            Some(f) => f(key, row),
                            None => row,
                        };
                        let mut row = row.children(columns_of(g).iter().enumerate().map(|(ci, col)| {
                            let cell = g.source.element(orig, ci).unwrap_or_else(|| cell_view(g.source.cell(orig, ci), col.kind, &k, decimal));
                            sized(col, div().id(("kosmos-cell", ci))).flex().items_center().overflow_hidden().child(cell)
                        }));
                        if let Some(actions) = &opts.actions {
                            row = row.child(
                                div()
                                    .absolute()
                                    .right(sp.s2)
                                    .top_0()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .gap(sp.s0_5)
                                    .pl(sp.s2)
                                    .bg(if sel { raised } else { hover_bg })
                                    .invisible()
                                    .group_hover(group, |st| if !no_hover { st.visible() } else { st })
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                    .children(actions(key)),
                            );
                        }
                        match &opts.menu {
                            Some(f) => {
                                let (f, t) = (f.clone(), this.clone());
                                context_menu(row, move |pm, w, cx| {
                                    let current = t.read(cx).selection.clone();
                                    let sel = if current.contains(key) { current } else { Selection::only(key) };
                                    menu_from_entries(f(key, &sel))(pm, w, cx)
                                })
                                .into_any_element()
                            }
                            None => row.into_any_element(),
                        }
                    })
                    .collect::<Vec<_>>()
            }
        })
        .when(!has_background, |l| l.size_full())
        .when(has_background, |l| l.with_sizing_behavior(ListSizingBehavior::Infer).w_full().min_h_0());

        // Lo spazio vuoto è un fratello della lista, non un genitore: un menu annidato aprirebbe quello della riga e
        // quello dello sfondo insieme.
        let filler = opts.background.map(|bg| {
            let menu = bg.menu.clone();
            let el = div().id(bg.id).flex_1().min_h(s.row_h - sp.s1).w_full();
            let el = match &bg.decorate {
                Some(f) => f(el),
                None => el,
            };
            context_menu(el, move |pm, w, cx| menu_from_entries(menu())(pm, w, cx))
        });
        let list = if has_background {
            div().flex_1().min_h_0().flex().flex_col().child(body).children(filler)
        } else {
            div().flex_1().min_h_0().child(body)
        };
        let tpl = crate::Labels::get(cx).chart.table.clone();
        div().size_full().probe(|| Probe::new(Role::Table).text(crate::labels::fill(&tpl, "n", n))).flex().flex_col().px(c.table_outer_pad_x).child(header).child(crate::inspect::scroll_area(list, "kosmos-rows", crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Height(s.row_h * n as f32)))
    }
}

fn columns_of(g: &super::table::Grid) -> &[Column] {
    &g.cols
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` esporta un attributo `test` che nasconde quello di std.
    use core::prelude::v1::test;
    use crate::{StringRows, TableSource};

    #[test]
    fn options_are_empty_by_default_and_builders_set_them() {
        let d = RowOptions::new();
        assert!(d.on_primary.is_none() && d.menu.is_none() && d.actions.is_none() && d.decorate.is_none() && d.background.is_none() && !d.is_single());
        let o = RowOptions::new()
            .on_primary(|_, _, _| {})
            .menu(|k, s| if s.contains(k) { vec![MenuEntry::Separator] } else { Vec::new() })
            .actions(|_| Vec::new())
            .decorate(|_, r| r)
            .background(RowBackground::new("sfondo", Vec::new).decorate(|d| d))
            .single_select();
        assert!(o.on_primary.is_some() && o.menu.is_some() && o.actions.is_some() && o.decorate.is_some() && o.is_single());
        let bg = o.background.as_ref().expect("sfondo");
        assert_eq!(bg.id, "sfondo");
        assert!(bg.decorate.is_some());
        assert_eq!(o.menu.as_ref().map(|f| f(1, &Selection::only(1)).len()), Some(1));
    }

    #[test]
    fn column_grow_and_default_key() {
        assert!(!Column::text("a").grow && Column::text("a").grow().grow);
        assert_eq!(StringRows::new(vec![vec!["x"]]).key(0), 0);
    }

    fn setup(cx: &mut gpui_kit::TestAppContext, single: bool) -> (gpui_kit::VisualTestContext, Entity<DataTable>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::install(crate::presets::riftgate_mono(), true, cx);
        });
        let window = cx.add_window(|_, _| gpui_kit::Empty);
        let mut vcx = gpui_kit::VisualTestContext::from_window(window.into(), cx);
        let table = vcx.update(|w, cx| {
            cx.new(|cx| {
                let rows = (0..5).map(|i| vec![format!("r{i}")]).collect();
                let o = if single { RowOptions::new().single_select() } else { RowOptions::new() };
                DataTable::from_strings(["Nome"], rows, w, cx).rows(o)
            })
        });
        (vcx, table)
    }

    #[gpui_kit::test]
    fn select_key_extends_with_ctrl_and_shift(cx: &mut gpui_kit::TestAppContext) {
        let (mut vcx, t) = setup(cx, false);
        let got = vcx.update(|_, cx| {
            t.update(cx, |t, cx| {
                t.select_key(1, false, false, cx);
                t.select_key(3, false, true, cx);
                let range: Vec<usize> = t.selection().keys().collect();
                t.select_key(0, true, false, cx);
                (range, t.selection().keys().collect::<Vec<_>>(), t.selection().primary())
            })
        });
        assert_eq!(got, (vec![1, 2, 3], vec![0, 1, 2, 3], Some(0)));
    }

    struct Keyed(Vec<usize>);

    impl TableSource for Keyed {
        fn rows(&self) -> usize {
            self.0.len()
        }
        fn cell(&self, row: usize, _: usize) -> crate::Cell {
            crate::Cell::text(format!("k{}", self.0[row]))
        }
        fn key(&self, row: usize) -> usize {
            self.0[row]
        }
        fn element(&self, row: usize, col: usize) -> Option<AnyElement> {
            (col == 0 && self.0[row] == 1).then(|| div().child("custom").into_any_element())
        }
    }

    #[test]
    fn element_is_optional_and_column_sortable_defaults_to_true() {
        let s = Keyed(vec![1, 2]);
        assert!(s.element(0, 0).is_some() && s.element(1, 0).is_none() && s.element(0, 1).is_none());
        assert!(StringRows::new(vec![vec!["x"]]).element(0, 0).is_none());
        assert!(Column::text("a").sortable && !Column::text("a").sortable(false).sortable);
    }

    #[gpui_kit::test]
    fn set_source_keep_selection_keeps_only_surviving_keys(cx: &mut gpui_kit::TestAppContext) {
        let (mut vcx, t) = setup(cx, false);
        let got = vcx.update(|_, cx| {
            t.update(cx, |t, cx| {
                t.set_source(Keyed(vec![10, 11, 12, 13]), cx);
                t.set_selection(Selection::of([10, 12, 13], Some(12)), cx);
                t.set_source_keep_selection(Keyed(vec![13, 12, 99]), cx);
                let kept = (t.selection().keys().collect::<Vec<_>>(), t.selection().primary());
                t.set_source(Keyed(vec![13]), cx);
                (kept, t.selection().len())
            })
        });
        assert_eq!(got, ((vec![12, 13], Some(12)), 0));
    }

    #[gpui_kit::test]
    fn set_source_keep_selection_drops_primary_when_its_key_is_gone(cx: &mut gpui_kit::TestAppContext) {
        let (mut vcx, t) = setup(cx, false);
        let got = vcx.update(|_, cx| {
            t.update(cx, |t, cx| {
                t.set_source(Keyed(vec![1, 2, 3]), cx);
                t.set_selection(Selection::of([1, 2], Some(2)), cx);
                t.set_source_keep_selection(Keyed(vec![1, 3]), cx);
                (t.selection().keys().collect::<Vec<_>>(), t.selection().primary())
            })
        });
        assert_eq!(got, (vec![1], Some(1)));
    }

    #[gpui_kit::test]
    fn single_select_ignores_modifiers(cx: &mut gpui_kit::TestAppContext) {
        let (mut vcx, t) = setup(cx, true);
        let got = vcx.update(|_, cx| {
            t.update(cx, |t, cx| {
                t.select_key(1, false, false, cx);
                t.select_key(3, true, true, cx);
                t.selection().keys().collect::<Vec<_>>()
            })
        });
        assert_eq!(got, vec![3]);
    }
}
