//! Elenco di [`MasterDetail`]: righe standard o dell'app, selezione, menu contestuale, barra di gruppo e stati.

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;
use crate::components::interact::{Control, FocusGroup};
use crate::inspect::Role;
use crate::panels::{context_menu, menu_from_entries};
use crate::tokens::mix;

use crate::labels::Labels;
use crate::{EmptyState, ErrorState, Field, IconName, Kosmos, Pill, ScrollArea, Spinner, icon};

use crate::components::tree::DragGhost;
use super::master_detail::MasterDetail;
use super::master_detail_columns::{self as columns, ColsCtx};
use super::master_detail_dnd::MdDrag;
use super::master_detail_tree::{DropAt, TreeRow};

/// Stato di riga dell'app: `selected` = nell'insieme selezionato, `active` = voce del dettaglio,
/// `depth` = livello di rientro (Kosmos lo disegna), `open` = `Some` per le cartelle (chevron di Kosmos), `count` =
/// voci contenute in una cartella (cartelle escluse, ignorando la ricerca).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MasterRowState {
    pub selected: bool,
    pub active: bool,
    pub depth: u16,
    pub open: Option<bool>,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum StatusKind {
    Loading,
    Unknown,
    Error,
}

/// Stato dell'elenco dato dall'app, al posto delle righe: il testo è suo (lessico dell'app). «Ignoto» (non ho potuto
/// chiedere) e «vuoto» (non c'è) restano due cose diverse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListStatus {
    kind: StatusKind,
    title: SharedString,
    detail: Option<SharedString>,
}

impl ListStatus {
    fn of(kind: StatusKind, title: impl Into<SharedString>) -> Self {
        Self { kind, title: title.into(), detail: None }
    }

    /// Attesa: indicatore che gira e il testo.
    pub fn loading(title: impl Into<SharedString>) -> Self {
        Self::of(StatusKind::Loading, title)
    }

    /// Dato non ottenuto, né «vuoto» né errore dell'app (archivio assente, nessuna risposta).
    pub fn unknown(title: impl Into<SharedString>) -> Self {
        Self::of(StatusKind::Unknown, title)
    }

    pub fn error(title: impl Into<SharedString>) -> Self {
        Self::of(StatusKind::Error, title)
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    fn view(&self, id: &'static str, cx: &App) -> AnyElement {
        let k = *Kosmos::get(cx);
        match self.kind {
            StatusKind::Loading => div()
                .flex()
                .flex_col()
                .items_center()
                .gap(k.theme.space.s3)
                .p(k.theme.space.s6)
                .child(Spinner::new((id, usize::MAX - 2)))
                .child(div().type_style(k.theme.type_scale.small, None).text_color(k.palette().fg3).child(self.title.clone()))
                .into_any_element(),
            StatusKind::Unknown => {
                let e = EmptyState::new(self.title.clone()).icon(IconName::CircleQuestionMark);
                match self.detail.clone() {
                    Some(d) => e.detail(d).into_any_element(),
                    None => e.into_any_element(),
                }
            }
            StatusKind::Error => {
                let e = ErrorState::new(self.title.clone());
                match self.detail.clone() {
                    Some(d) => e.detail(d).into_any_element(),
                    None => e.into_any_element(),
                }
            }
        }
    }
}

/// Linea del bersaglio di rilascio a cavallo del bordo alto o basso della riga, come in `TreeView`: fuori dalla riga,
/// così non taglia gli angoli arrotondati.
fn drop_line(k: &Kosmos, top: bool) -> Div {
    let (s, line) = (k.theme.shape, div().absolute().left_0().right_0().h(k.theme.shape.stroke).bg(k.palette().accent));
    if top { line.top(-s.hairline) } else { line.bottom(-s.hairline) }
}

/// Colonne dell'albero: `(rientro per livello, colonna del chevron con il suo gap)`. Il rientro è la colonna dell'icona
/// della cartella più il gap, così un figlio senza icona parte dove la cartella ha il titolo.
pub(super) fn tree_columns(s: &crate::Shape, sp: &crate::Space) -> (Pixels, Pixels) {
    (s.icon + sp.s3, s.icon_xs + sp.s3)
}

fn child_id(parent: &'static str, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(std::sync::Arc::new(ElementId::Name(parent.into())), name.into())
}

impl MasterDetail {
    /// Una riga: voce standard o disegno dell'app dentro l'involucro di Kosmos (fuoco, selezione, menu).
    fn row_element(&self, row: TreeRow, drops: &[DropAt], cols: Option<&ColsCtx>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let ix = row.item;
        let it = &self.items[ix];
        let on = self.sel.contains(ix);
        let state = MasterRowState { selected: on, active: self.sel.primary() == Some(ix), depth: row.depth, open: row.open, count: row.count };
        let (before, after, into) = (drops.contains(&DropAt::Before(ix)), drops.contains(&DropAt::After(ix)), drops.contains(&DropAt::Into(ix)));
        let (view, from) = (cx.entity_id(), ix);
        let custom = self.row.clone().map(|f| f(it, state, window, cx));
        let cols = cols.filter(|_| custom.is_none() && !it.group);
        let host = child_id(self.id, format!("menu-{}", it.id));
        let menu_open = self.menu.is_some() && crate::panels::context_menu_is_open(&host, window, cx);
        let cells = cols.map(|c| columns::row_cells(it, c, &row, (on, menu_open), &format!("{}-{}", self.id, it.id), window, cx));
        let actions = cols.and_then(|_| self.actions.clone()).map(|f| f(it, state, window, cx));
        let kbd = self.cursor == Some(ix);
        let eid = child_id(self.id, it.id.clone());
        let this = cx.entity();
        // I gesti cercano la voce per id: i dati possono cambiare prima del ridisegno.
        let id = it.id.clone();
        let el = if it.group {
            let body = custom.unwrap_or_else(|| {
                div().px(sp.s3).pt(sp.s2).type_style(k.theme.type_scale.eyebrow, None).text_color(p.fg3).child(it.title.clone()).into_any_element()
            });
            let el = div().id(eid).w_full().child(body);
            match self.reorder {
                true => el.on_drag_move(cx.listener(move |t, e: &DragMoveEvent<MdDrag>, _, cx| {
                    if e.drag(cx).view == view && e.bounds.contains(&e.event.position) {
                        t.set_drop(None, cx);
                    }
                })).into_any_element(),
                false => el.into_any_element(),
            }
        } else {
            let (id_click, id_ctx, id_ghost, id_over) = (id.clone(), id.clone(), id.clone(), id.clone());
            let activate: crate::components::OnClick = Box::new(cx.listener(move |t, ev: &ClickEvent, _, cx| {
                let Some(ix) = t.item_at(ix, &id_click) else { return };
                let m = ev.modifiers();
                if t.items[ix].folder {
                    t.cursor = Some(ix);
                    t.toggle(ix, None, cx);
                } else {
                    t.pick(ix, m.control || m.platform, m.shift, cx);
                    if !ev.is_keyboard() && ev.click_count() >= 2 {
                        t.activate(ix, cx);
                    }
                }
            }));
            let t_ghost = this.clone();
            let t_ctx = this.clone();
            let chevron = row.open.map(|o| icon(if o { IconName::ChevronDown } else { IconName::ChevronRight }).size(s.icon_xs).color(p.fg3));
            let (level, slot) = tree_columns(&s, &sp);
            let indent = level * if cols.is_some() { 0. } else { f32::from(row.depth) };
            // Righe senza chevron in un albero: la colonna del chevron resta riservata, il titolo sta sotto quello della cartella.
            let spacer = (self.tree && cols.is_none() && !it.folder).then(|| div().flex_none().w(slot - sp.s3));
            let name = row.open.map(|o| {
                let l = &Labels::get(cx).master_detail;
                let t = if o { &l.folder_open } else { &l.folder_closed };
                crate::labels::fill(&crate::labels::fill(t, "title", &it.title), "n", row.count)
            });
            let mut ctl = Control::new(eid, it.title.clone(), Role::ListItem).roving().take_focus(self.focus_row.get() == Some(ix));
            if let Some(n) = name {
                ctl = ctl.named(n);
            }
            let el = ctl
                .selected(on)
                .level(u8::try_from(row.depth + 1).unwrap_or(u8::MAX))
                .activate(Some(activate))
                .build(s.r_md, window, cx, |lv, d| {
                    let rest = mix(transparent_black(), p.hover, lv.hover);
                    let d = d.relative().flex().items_center().min_h(s.row_h).rounded(s.r_md).bg(if into || on { p.soft(p.accent) } else { rest });
                    let d = d.when(it.folder, |d| d.border_1().border_color(if into { p.accent } else { transparent_black() }));
                    let d = match custom {
                        None if cells.is_some() => {
                            let shown = if on || lv.focus || kbd { 1. } else { lv.hover };
                            d.gap(sp.s3)
                                .px(sp.s3)
                                .py(sp.s1_5)
                                .children(cells.into_iter().flatten())
                                .children(actions.map(|a| columns::actions_slot(a, shown, self.actions_w.clone(), self.actions_fixed.is_some(), sp.s1)))
                        }
                        Some(c) => d.gap(sp.s2).children(chevron).child(div().flex_1().min_w_0().child(c)),
                        None if it.folder => d
                            .gap(sp.s3)
                            .px(sp.s3)
                            .py(sp.s1_5)
                            .children(chevron)
                            .child(icon(if row.open == Some(true) { IconName::FolderOpen } else { IconName::Folder }).color(it.folder_ink(&p, p.fg3)))
                            .child(div().flex_1().min_w_0().truncate().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::MEDIUM).text_color(p.fg).child(crate::inspect::text(it.title.clone())))
                            .child(div().type_style(k.theme.type_scale.small, None).tabular().text_color(p.fg3).child(row.count.to_string())),
                        None => d
                            .gap(sp.s3)
                            .px(sp.s3)
                            .py(sp.s1_5)
                            .children(spacer)
                            .children(it.icon.map(|n| icon(n).color(if on { p.accent } else { p.fg3 })))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().truncate().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::MEDIUM).text_color(p.fg).child(crate::inspect::text(it.title.clone())))
                                    .children(it.subtitle.clone().map(|t| div().truncate().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(crate::inspect::text(t)))),
                            )
                            .children(it.trailing.clone().map(|(l, tone)| {
                                let numeric = l.chars().any(|c| c.is_ascii_digit());
                                Pill::new(l).tone(tone).mono(numeric)
                            })),
                    };
                    d.when(before, |d| d.child(drop_line(&k, true))).when(after, |d| d.child(drop_line(&k, false)))
                });
            let el = el
                .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                    t_ctx.update(cx, |t, cx| {
                        let Some(ix) = t.item_at(ix, &id_ctx) else { return };
                        if !t.sel.contains(ix) {
                            t.pick(ix, false, false, cx);
                        }
                    });
                });
            let el = match self.reorder {
                true => el
                    .on_drag(MdDrag { view, item: it.id.clone() }, move |_, _, window, cx| {
                        // Esc annulla il trascinamento solo se il focus sta sul contenitore che ascolta i tasti.
                        let focus = t_ghost.read(cx).focus.clone();
                        window.focus(&focus, cx);
                        let t = t_ghost.read(cx);
                        let (label, more) = t.item_at(from, &id_ghost).map(|i| t.ghost_data(i)).unwrap_or_default();
                        cx.new(|_| DragGhost { label, more })
                    })
                    .on_drag_move(cx.listener(move |t, e: &DragMoveEvent<MdDrag>, _, cx| {
                        let d = e.drag(cx).clone();
                        if let Some(over) = t.item_at(from, &id_over).filter(|_| d.view == view) {
                            t.over_row(&d.item, over, e.event.position, e.bounds, cx);
                        }
                    }))
                    .into_any_element(),
                false => el.into_any_element(),
            };
            div().w_full().pl(indent).child(el).into_any_element()
        };
        let Some(menu) = self.menu.clone() else { return el };
        let host = div().id(host).w_full().child(el);
        context_menu(host, move |pm, w, cx| {
            let t = this.read(cx);
            let Some(ix) = t.item_at(ix, &id) else { return pm };
            let item = t.items[ix].clone();
            let ids = if t.sel.contains(ix) { t.selected_ids() } else { vec![item.id.clone()] };
            menu_from_entries(menu(&item, &ids))(pm, w, cx)
        })
        .into_any_element()
    }

    /// Righe, zone di rilascio e stati dentro l'area che scorre; `cols` = piano delle colonne di questo fotogramma.
    fn scroll_body(&self, cols: Option<&ColsCtx>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let drops = self.drops();
        // Una sola fermata di Tab per l'elenco; le frecce le gestisce `key_down` (selezione e cursore), qui solo il focus.
        let mut group = FocusGroup::new(child_id(self.id, "righe")).no_arrows().flex().flex_col().w_full().gap(sp.s0_5);
        let rows = {
            let _scope = group.enter(window, cx);
            if self.status.is_some() { Vec::new() } else { self.rows.clone().into_iter().map(|r| self.row_element(r, &drops, cols, window, cx)).collect::<Vec<_>>() }
        };
        self.focus_row.set(None);
        let group = (!rows.is_empty()).then(|| group.children(rows));
        let root_zone = (self.reorder && !self.rows.is_empty() && self.status.is_none()).then(|| {
            let root = drops.contains(&DropAt::Root);
            div()
                .id((self.id, usize::MAX - 3))
                .relative()
                .flex_1()
                .min_h(k.theme.shape.row_h)
                .on_drag_move(cx.listener(|t, e: &DragMoveEvent<MdDrag>, _, cx| {
                    if e.drag(cx).view == cx.entity_id() {
                        t.over_root(e.event.position, e.bounds, cx);
                    }
                }))
                .when(root, |d| d.child(drop_line(&k, true)))
        });
        // Durante un trascinamento la radice resta raggiungibile anche se l'albero scorre: striscia sul fondo dell'area visibile.
        let root_strip = (self.reorder && self.drop.is_some() && !self.rows.is_empty() && self.status.is_none()).then(|| {
            let (p, s) = (*k.palette(), k.theme.shape);
            let root = drops.contains(&DropAt::Root);
            div()
                .id((self.id, usize::MAX - 4))
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(s.row_h)
                .rounded(s.r_md)
                .bg(if root { p.soft(p.accent) } else { p.raised })
                .on_drag_move(cx.listener(|t, e: &DragMoveEvent<MdDrag>, _, cx| {
                    if e.drag(cx).view == cx.entity_id() {
                        t.strip = Some(e.bounds);
                        t.over_root(e.event.position, e.bounds, cx);
                    }
                }))
                .when(root, |d| d.child(drop_line(&k, true)))
        });
        let l = Labels::get(cx);
        let empty = if let Some(st) = &self.status {
            Some(st.view(self.id, cx))
        } else if self.items.is_empty() {
            Some(EmptyState::new(l.master_detail.empty.clone()).into_any_element())
        } else if self.rows.is_empty() {
            Some(EmptyState::new(l.common.no_results.clone()).icon(IconName::Search).detail(l.master_detail.no_results_hint.clone()).into_any_element())
        } else {
            None
        };
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(ScrollArea::new((self.id, usize::MAX - 1)).handle(&self.scroll).over(self.veil).gap(sp.s0_5).children(group).children(root_zone).children(empty))
            .children(root_strip)
    }

    /// Elenco a colonne: il piano nasce dalla larghezza del contenitore (container query), intestazione e righe lo condividono.
    fn columns_body(&self, width: Pixels, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let sp = Kosmos::get(cx).theme.space;
        let aw = f32::from(self.actions_w.begin_frame(self.actions_fixed.map(|e| e.pixels(&sp))));
        let slot = if aw > 0. { px(aw) + sp.s3 } else { Pixels::ZERO };
        let ctx = ColsCtx::new(&self.columns, width - sp.s3 * 2. - slot, sp.s3, &sp);
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(columns::header(&ctx, if aw > 0. { px(aw) } else { Pixels::ZERO }, cx))
            .child(self.scroll_body(Some(&ctx), window, cx))
            .into_any_element()
    }

    pub(super) fn list(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        let body = if self.columns.is_empty() {
            self.scroll_body(None, window, cx).into_any_element()
        } else {
            let this = cx.entity();
            div().relative().flex_1().min_h_0().child(container_query(move |size, window, cx| this.update(cx, |t, cx| t.columns_body(size.width, window, cx)))).into_any_element()
        };
        let ids = self.selected_ids();
        let footer = self.footer.clone().and_then(|f| f(&ids, window, cx));
        div()
            .id((self.id, usize::MAX))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|t, ev: &KeyDownEvent, w, cx| t.key_down(ev, w, cx)))
            .when(self.reorder, |d| {
                d.on_drag_move(cx.listener(|t, e: &DragMoveEvent<MdDrag>, _, cx| {
                    if e.drag(cx).view == cx.entity_id() && !e.bounds.contains(&e.event.position) {
                        t.set_drop(None, cx);
                    }
                }))
                .on_drop(cx.listener(|t, d: &MdDrag, _, cx| {
                    if d.view == cx.entity_id() {
                        t.drop_now(&d.item, cx);
                    }
                }))
            })
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .gap(sp.s2)
            .py(sp.s2)
            .children(self.search.as_ref().map(|i| Field::new(i).label(Labels::get(cx).common.search.clone()).icon(IconName::Search).clearable(true)))
            .child(body)
            .children(footer)
    }
}
