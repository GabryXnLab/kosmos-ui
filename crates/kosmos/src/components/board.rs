//! `Board` (P-13e): bacheca a colonne di carte che si spostano fra colonne (e dentro la colonna) trascinando o con
//! Alt+←/→/↑/↓ sulla carta a fuoco. Un solo evento `on_move` con origine e destinazione `(colonna, indice)`; l'ordine
//! lo cambia l'app. Le carte hanno altezza uguale: ogni colonna disegna solo quelle visibili (500 carte restano
//! leggere). Si appoggia ai calcoli del riordino di P-12 (`drop_slot`).

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;

use super::interact::{Control, FocusGroup};
use super::mix;
use super::scroll_area::{VeilLevel, veil_x};
use super::reorder::{MoveDown, MoveUp, drop_slot};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Elevation, Ink, Kosmos, Labels, Palette, Shape, Text};

actions!(kosmos_board, [
    /// Sposta la carta a fuoco nella colonna a sinistra.
    MoveLeft,
    /// Sposta la carta a fuoco nella colonna a destra.
    MoveRight
]);

const KEY_CONTEXT: &str = "kosmos-board";

/// Registra Alt+←/→/↑/↓ nelle bacheche (chiamata da `install`).
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("alt-left", MoveLeft, Some(KEY_CONTEXT)),
        KeyBinding::new("alt-right", MoveRight, Some(KEY_CONTEXT)),
        KeyBinding::new("alt-up", MoveUp, Some(KEY_CONTEXT)),
        KeyBinding::new("alt-down", MoveDown, Some(KEY_CONTEXT)),
    ]);
}

/// Un posto della bacheca: colonna e indice nella colonna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardPos {
    pub col: usize,
    pub idx: usize,
}

/// Spostamento di una carta. `from`: dov'era; `to`: dove va, con l'indice che la carta avrà nella colonna d'arrivo
/// dopo lo spostamento (stessa colonna: come in `ReorderList`, `remove(from.idx)` poi `insert(to.idx)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardMove {
    pub card: SharedString,
    pub from: BoardPos,
    pub to: BoardPos,
}

#[derive(Clone, Copy)]
pub(crate) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Posto d'arrivo della carta in `from` mossa da tastiera; `lens` sono le lunghezze delle colonne. `None` ai bordi.
/// Verso un'altra colonna la carta tiene l'indice, limitato alla fine della colonna d'arrivo.
pub(crate) fn key_target(from: BoardPos, dir: Dir, lens: &[usize]) -> Option<BoardPos> {
    let n = *lens.get(from.col)?;
    match dir {
        Dir::Up if from.idx > 0 => Some(BoardPos { col: from.col, idx: from.idx - 1 }),
        Dir::Down if from.idx + 1 < n => Some(BoardPos { col: from.col, idx: from.idx + 1 }),
        Dir::Left if from.col > 0 => Some(BoardPos { col: from.col - 1, idx: from.idx.min(lens[from.col - 1]) }),
        Dir::Right if from.col + 1 < lens.len() => Some(BoardPos { col: from.col + 1, idx: from.idx.min(lens[from.col + 1]) }),
        _ => None,
    }
}

/// Indice d'arrivo di una carta con il bordo superiore a `top` (carte con passo `pitch`) in una colonna di `n` carte;
/// `same`: è la colonna d'origine (la carta presa non conta, quindi non c'è il posto in fondo).
pub(crate) fn target_slot(top: f32, pitch: f32, n: usize, same: bool) -> usize {
    drop_slot(top, pitch, if same { n } else { n + 1 })
}

/// La carta `card` presa in `from` si può lasciare nella colonna `col` (senza regola: sì).
pub(crate) fn allowed(accepts: Option<&Accepts>, card: &SharedString, from: BoardPos, col: usize) -> bool {
    accepts.is_none_or(|f| f(card, from, col))
}

/// Bordo della carta: sale a `line_strong` con l'hover, perché in Mono lo sfondo da solo cambia di poco (contrasto ~1,15:1).
pub(crate) fn card_border(p: &Palette, hover: f32) -> Hsla {
    mix(p.line, p.line_strong, hover)
}

/// Intervallo di carte da disegnare: quelle che toccano `[scroll, scroll + view]` più un margine di `pad` carte.
pub(crate) fn visible(scroll: f32, view: f32, pitch: f32, n: usize, pad: usize) -> std::ops::Range<usize> {
    if pitch <= 0. {
        return 0..n;
    }
    // Una colonna che si è accorciata ha ancora lo scorrimento di prima: si ferma alla fine.
    let scroll = scroll.min((n as f32 * pitch - view).max(0.));
    let first = ((scroll / pitch).floor().max(0.) as usize).saturating_sub(pad).min(n);
    let last = (((scroll + view) / pitch).ceil().max(0.) as usize + pad).min(n);
    first..last.max(first)
}

/// Carta di una colonna: chiave stabile, nome accessibile e contenuto.
pub struct BoardCard {
    key: SharedString,
    label: SharedString,
    content: AnyElement,
}

impl BoardCard {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self { key: key.into(), label: label.into(), content: content.into_any_element() }
    }
}

/// Colonna: chiave, titolo e carte.
pub struct BoardColumn {
    key: SharedString,
    title: SharedString,
    len: usize,
    cards: Cards,
}

/// Le carte già pronte si prendono una volta sola; quelle a richiesta si possono ricostruire.
enum Cards {
    Ready(Vec<Option<BoardCard>>),
    Lazy(Box<dyn FnMut(usize) -> BoardCard>),
}

impl Cards {
    fn build(&mut self, i: usize) -> BoardCard {
        match self {
            Cards::Ready(v) => v[i].take().expect("carta chiesta una sola volta"),
            Cards::Lazy(f) => f(i),
        }
    }

    fn is_at(&mut self, i: usize, key: &SharedString) -> bool {
        match self {
            Cards::Ready(v) => v[i].as_ref().is_some_and(|c| c.key == *key),
            Cards::Lazy(f) => f(i).key == *key,
        }
    }
}

impl BoardColumn {
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { key: key.into(), title: title.into(), len: 0, cards: Cards::Ready(Vec::new()) }
    }

    /// Le carte della colonna, già pronte.
    pub fn cards(mut self, cards: impl IntoIterator<Item = BoardCard>) -> Self {
        let cards: Vec<Option<BoardCard>> = cards.into_iter().map(Some).collect();
        self.len = cards.len();
        self.cards = Cards::Ready(cards);
        self
    }

    /// `len` carte costruite a richiesta: `build(i)` si chiama solo per quelle in vista (colonne lunghe senza costo
    /// per le carte fuori schermo).
    pub fn lazy_cards(mut self, len: usize, build: impl FnMut(usize) -> BoardCard + 'static) -> Self {
        self.len = len;
        self.cards = Cards::Lazy(Box::new(build));
        self
    }
}

type OnMove = Rc<dyn Fn(&BoardMove, &mut Window, &mut App)>;
type Accepts = Rc<dyn Fn(&SharedString, BoardPos, usize) -> bool>;

/// Bacheca. Riempie l'altezza del contenitore; ogni colonna scorre da sé e, se non stanno tutte, la bacheca scorre di lato.
///
/// ```ignore
/// Board::new("bacheca").columns(cols.iter().map(|c| BoardColumn::new(c.id.clone(), c.nome.clone())
///     .cards(c.carte.iter().map(|k| BoardCard::new(k.id.clone(), k.titolo.clone(), Text::body(k.titolo.clone()))))))
///     .on_move(cx.listener(|this, m: &BoardMove, _, cx| { this.sposta(m); cx.notify(); }))
/// ```
#[derive(IntoElement)]
pub struct Board {
    id: ElementId,
    columns: Vec<BoardColumn>,
    column_w: Option<Pixels>,
    card_h: Option<Pixels>,
    level: VeilLevel,
    on_move: Option<OnMove>,
    accepts: Option<Accepts>,
}

impl Board {
    /// Livello su cui poggia la bacheca (default `Desk`): il velo laterale, che segnala le colonne oltre il bordo, sfuma verso questo colore.
    pub fn over(mut self, level: VeilLevel) -> Self {
        self.level = level;
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), columns: Vec::new(), column_w: None, card_h: None, level: VeilLevel::Desk, on_move: None, accepts: None }
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = BoardColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Larghezza delle colonne, se diversa da quella predefinita (7 volte `Shape::control_h`).
    pub fn column_width(mut self, w: Pixels) -> Self {
        self.column_w = Some(w);
        self
    }

    /// Altezza di ogni carta (tutte uguali), se diversa da una volta e mezza `Shape::control_h_lg`.
    pub fn card_height(mut self, h: Pixels) -> Self {
        self.card_h = Some(h);
        self
    }

    pub fn on_move(mut self, f: impl Fn(&BoardMove, &mut Window, &mut App) + 'static) -> Self {
        self.on_move = Some(Rc::new(f));
        self
    }

    /// Dove una carta si può lasciare: `f(carta, da dove, colonna d'arrivo)`; di solito «esiste un'azione per questo
    /// passaggio». Senza, ovunque. Una colonna che rifiuta non mostra la linea d'inserimento né riceve il drop (né la
    /// mossa da tastiera); durante il trascinamento quelle che accettano hanno il bordo `accent`.
    pub fn accepts(mut self, f: impl Fn(&SharedString, BoardPos, usize) -> bool + 'static) -> Self {
        self.accepts = Some(Rc::new(f));
        self
    }
}

/// Carta presa: da dove, dove aveva il punto di presa (px dal bordo alto della carta).
#[derive(Clone)]
struct Drag {
    card: SharedString,
    from: BoardPos,
    grab: f32,
}

#[derive(Default)]
struct State {
    drag: Option<Drag>,
    target: Option<BoardPos>,
}

/// Valore trascinato: la bacheca d'origine (le altre lo ignorano), la carta e il suo posto.
struct CardDrag {
    board: ElementId,
    card: SharedString,
    from: BoardPos,
    label: SharedString,
    size: Size<Pixels>,
}

/// Il fantasma che segue il puntatore: la carta con il suo nome, sollevata.
struct Ghost {
    label: SharedString,
    size: Size<Pixels>,
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        div()
            .w(self.size.width)
            .h(self.size.height)
            .px(sp.s3)
            .flex()
            .items_center()
            .rounded(Shape::inner(s.r_md, sp.s2))
            .border_1()
            .border_color(p.accent)
            .bg(p.raised)
            .shadow(p.shadow(Elevation::Float, s.card_shadow))
            .child(Text::body(self.label.clone()))
    }
}

impl RenderOnce for Board {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let col_w = self.column_w.unwrap_or(s.control_h * 7.);
        let card_h = self.card_h.unwrap_or(s.control_h_lg * 1.5);
        let pitch = card_h + sp.s2;
        let pf = f32::from(pitch);
        let state = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "board".into()), cx, |_, _| State::default());
        // Rilasciato fuori da ogni colonna: GPUI ha chiuso il trascinamento senza `on_drop`.
        if state.read(cx).drag.is_some() && !cx.has_active_drag() {
            state.update(cx, |st, _| *st = State::default());
        }
        // Il posto della carta presa segue le carte di adesso (si ricerca solo se non è più lì); se non c'è più il
        // trascinamento finisce senza eventi.
        if let Some(d) = state.read(cx).drag.clone() {
            let mut is_at = |p: BoardPos| self.columns.get_mut(p.col).is_some_and(|c| p.idx < c.len && c.cards.is_at(p.idx, &d.card));
            if !is_at(d.from) {
                let lens: Vec<usize> = self.columns.iter().map(|c| c.len).collect();
                let mut all = lens.iter().enumerate().flat_map(|(col, &n)| (0..n).map(move |idx| BoardPos { col, idx }));
                let found = all.find(|&p| self.columns[p.col].cards.is_at(p.idx, &d.card));
                state.update(cx, |st, _| {
                    st.drag = found.map(|from| Drag { from, ..d });
                    st.target = st.target.filter(|_| found.is_some());
                });
            }
        }
        let (drag, target) = {
            let st = state.read(cx);
            (st.drag.clone(), st.target)
        };
        let lens: Rc<Vec<usize>> = Rc::new(self.columns.iter().map(|c| c.len).collect());
        let empty = Labels::get(cx).board.empty.clone();
        let card_r = Shape::inner(s.r_md, sp.s2);
        let mut cols: Vec<AnyElement> = Vec::with_capacity(self.columns.len());
        for (ci, col) in self.columns.into_iter().enumerate() {
            let (n, mut built) = (col.len, col.cards);
            let scroll = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), format!("scroll-{}", col.key).into()), cx, |_, _| ScrollHandle::new()).read(cx).clone();
            let view = f32::from(scroll.bounds().size.height);
            let range = visible(-f32::from(scroll.offset().y), if view > 0. { view } else { 1000. }, pf, n, 1);
            let mut group = FocusGroup::new(ElementId::NamedChild(self.id.clone().into(), format!("col-{}", col.key).into())).vertical();
            let title = col.title.clone();
            let cards: Vec<AnyElement> = group.within(window, cx, |window, cx| {
                let mut v = Vec::with_capacity(range.len());
                for i in range.clone() {
                    let card = built.build(i);
                    let pos = BoardPos { col: ci, idx: i };
                    let held = drag.as_ref().is_some_and(|d| d.from == pos);
                    let rid = ElementId::NamedChild(self.id.clone().into(), card.key.clone());
                    let (st_down, board, key, label) = (state.clone(), self.id.clone(), card.key.clone(), card.label.clone());
                    let moves = |dir: Dir| {
                        let (f, lens, key, ok) = (self.on_move.clone(), lens.clone(), card.key.clone(), self.accepts.clone());
                        move |_: &dyn Action, w: &mut Window, cx: &mut App| {
                            let to = key_target(pos, dir, &lens).filter(|t| allowed(ok.as_ref(), &key, pos, t.col));
                            if let (Some(f), Some(to)) = (&f, to) {
                                f(&BoardMove { card: key.clone(), from: pos, to }, w, cx);
                            }
                        }
                    };
                    let (up, down, left, right) = (moves(Dir::Up), moves(Dir::Down), moves(Dir::Left), moves(Dir::Right));
                    let el = Control::new(rid, card.label, Role::ListItem)
                        .roving()
                        .build(card_r, window, cx, |lv, d| {
                            d.w_full()
                                .h(card_h)
                                .flex()
                                .items_center()
                                .px(sp.s3)
                                .rounded(card_r)
                                .border_1()
                                .when(held, |d| d.bg(p.bg).border_dashed().border_color(p.accent))
                                .when(!held, |d| d.bg(mix(p.surface, p.hover, lv.hover)).border_color(card_border(&p, lv.hover)))
                                .cursor_grab()
                                .child(div().flex_1().min_w_0().max_h_full().overflow_hidden().child(card.content))
                        })
                        .on_action(move |a: &MoveUp, w, cx| up(a, w, cx))
                        .on_action(move |a: &MoveDown, w, cx| down(a, w, cx))
                        .on_action(move |a: &MoveLeft, w, cx| left(a, w, cx))
                        .on_action(move |a: &MoveRight, w, cx| right(a, w, cx))
                        .on_drag(CardDrag { board, card: key, from: pos, label, size: size(col_w - sp.s2 * 2., card_h) }, move |d, grab, _, cx| {
                            let (card, from, grab) = (d.card.clone(), d.from, f32::from(grab.y));
                            st_down.update(cx, |st, _| {
                                st.drag = Some(Drag { card, from, grab });
                                st.target = None;
                            });
                            let (label, size) = (d.label.clone(), d.size);
                            cx.new(|_| Ghost { label, size })
                        });
                    v.push(div().absolute().left_0().right_0().top(pitch * i as f32).h(card_h).child(el).into_any_element());
                }
                v
            });
            // Linea d'inserimento: fra due carte, nel posto in cui la carta presa andrebbe lasciata.
            let marker = drag.as_ref().zip(target).filter(|(_, t)| t.col == ci && n > 0).map(|(d, t)| {
                let at = if d.from.col == ci && t.idx > d.from.idx { t.idx + 1 } else { t.idx };
                div().absolute().left_0().right_0().top(pitch * at as f32 - sp.s1).h(k.theme.controls.focus_ring_w).rounded_full().bg(p.accent)
            });
            let (st_move, st_drop) = (state.clone(), state.clone());
            let (b_move, b_drop) = (self.id.clone(), self.id.clone());
            let (sc_move, on_move) = (scroll.clone(), self.on_move.clone());
            let ok_move = self.accepts.clone();
            let open = drag.as_ref().is_some_and(|d| allowed(self.accepts.as_ref(), &d.card, d.from, ci));
            let body = div()
                .id(ElementId::NamedChild(self.id.clone().into(), format!("body-{}", col.key).into()))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .p(sp.s2)
                .on_drag_move(move |e: &DragMoveEvent<CardDrag>, w: &mut Window, cx: &mut App| {
                    if e.drag(cx).board != b_move {
                        return;
                    }
                    let inside = e.bounds.contains(&e.event.position);
                    let y = f32::from(e.event.position.y - e.bounds.top() - sc_move.offset().y);
                    st_move.update(cx, |st, _| {
                        let Some(d) = st.drag.as_ref() else { return };
                        if inside {
                            // Su una colonna che rifiuta nessun posto: il drop lì non fa nulla.
                            let slot = target_slot(y - d.grab, pf, n, d.from.col == ci);
                            st.target = allowed(ok_move.as_ref(), &d.card, d.from, ci).then_some(BoardPos { col: ci, idx: slot });
                        } else if st.target.is_some_and(|t| t.col == ci) {
                            st.target = None;
                        }
                    });
                    w.refresh();
                })
                .on_drop(move |d: &CardDrag, w, cx| {
                    if d.board != b_drop {
                        return;
                    }
                    let (drag, to) = st_drop.update(cx, |st, _| (st.drag.take(), st.target.take()));
                    if let (Some(dr), Some(to), Some(f)) = (drag, to, &on_move)
                        && to != dr.from
                        && to.col == ci
                    {
                        f(&BoardMove { card: dr.card, from: dr.from, to }, w, cx);
                    }
                    w.refresh();
                })
                .child(
                    group
                        .key_context(KEY_CONTEXT)
                        .relative()
                        .w_full()
                        .h(pitch * n as f32)
                        .probe(move || Probe::new(Role::List).text(title.clone()))
                        .children(cards)
                        .children(marker),
                )
                .when(n == 0, |d| {
                    let hot = target.is_some_and(|t| t.col == ci);
                    let slot = div()
                            .w_full()
                            .h(card_h)
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(card_r)
                            .border_1()
                            .border_dashed()
                            .border_color(if hot { p.accent } else { p.line_strong })
                            .child(Text::caption(empty.clone()).ink(Ink::Fg3));
                    #[cfg(test)]
                    let slot = slot.debug_selector(|| "board-empty".into());
                    d.child(slot)
                });
            cols.push(
                div()
                    .w(col_w)
                    .flex_none()
                    .h_full()
                    .flex()
                    .flex_col()
                    .rounded(s.r_md)
                    .border_1()
                    .border_color(if open && self.accepts.is_some() { p.accent } else { p.line })
                    .bg(p.bg)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .h(s.control_h_lg)
                            .px(sp.s3)
                            .child(Text::body_strong(col.title))
                            .child(Text::caption(n.to_string()).ink(Ink::Fg3)),
                    )
                    .child(body)
                    .into_any_element(),
            );
        }
        let hs = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "hscroll".into()), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        let veil = self.level.color(k.palette(), false);
        let scroller = div().id(self.id).size_full().flex().gap(sp.s3).overflow_x_scroll().track_scroll(&hs).children(cols).horizontal_scrollbar(&hs);
        // Le colonne oltre il bordo non si vedono: velo verso `desk` (su cui poggiano le colonne) dove c'è altro contenuto, come `ScrollArea` in verticale.
        div().relative().size_full().child(scroller).child(veil_x(hs.clone(), veil, sp.s6, true)).child(veil_x(hs, veil, sp.s6, false))
    }
}

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
