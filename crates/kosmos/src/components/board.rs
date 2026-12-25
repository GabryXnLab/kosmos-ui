//! `Board` (P-13e): bacheca a colonne di carte che si spostano fra colonne (e dentro la colonna) trascinando o con
//! Alt+←/→/↑/↓ sulla carta a fuoco. Un solo evento `on_move` con origine e destinazione `(colonna, indice)`; l'ordine
//! lo cambia l'app. Le carte hanno altezza uguale: ogni colonna disegna solo quelle visibili (500 carte restano
//! leggere). Il trascinamento sta in `board_drag.rs`, la tastiera di una colonna lunga in `board_focus.rs`.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;

use self::drag::{CardDrag, DropZone, Held, State, draggable};
use self::focus::Drawn;
#[cfg(test)]
use self::drag::{target_now, target_slot};
use super::interact::{Control, FocusGroup, control_focus};
use super::mix;
use super::scroll_area::{VeilLevel, veil_x};
use super::reorder::{MoveDown, MoveUp};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Ink, Kosmos, Labels, Palette, Shape, Text};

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

impl RenderOnce for Board {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let col_w = self.column_w.unwrap_or(s.control_h * 7.);
        let card_h = self.card_h.unwrap_or(s.control_h_lg * 1.5);
        let pitch = card_h + sp.s2;
        let pf = f32::from(pitch);
        let state = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "board".into()), cx, |_, _| State::default());
        let Held { drag, target, lens } = drag::follow(&state, &mut self.columns, self.accepts.as_ref(), cx);
        let lens = Rc::new(lens);
        let moved = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "moved".into()), cx, |_, _| None);
        let arrived = focus::arrived(&moved, &mut self.columns, window, cx);
        let held_card = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "focused".into()), cx, |_, _| None);
        let carried = focus::carried(&held_card, &mut self.columns, window, cx);
        let empty = Labels::get(cx).board.empty.clone();
        let card_r = Shape::inner(s.r_md, sp.s2);
        let mut cols: Vec<AnyElement> = Vec::with_capacity(self.columns.len());
        let hs = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "hscroll".into()), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        for (ci, col) in self.columns.into_iter().enumerate() {
            let (n, mut built) = (col.len, col.cards);
            let scroll = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), format!("scroll-{}", col.key).into()), cx, |_, _| ScrollHandle::new()).read(cx).clone();
            let drawn = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), format!("drawn-{}", col.key).into()), cx, |_, _| Drawn::default());
            let here = arrived.filter(|p| p.col == ci).map(|p| p.idx);
            let (shown, reached) = drawn.update(cx, |d, _| {
                d.follow(n, &mut built, window);
                if let Some((p, h)) = carried.as_ref().filter(|(p, _)| p.col == ci) {
                    d.adopt(p.idx, h.card.clone(), h.focus.clone());
                }
                d.next(&scroll, n, pf, f32::from(sp.s2), here, window)
            });
            // La colonna della carta raggiunta da tastiera torna in vista anche di lato (il figlio `ci` della bacheca).
            if reached {
                hs.scroll_to_item(ci);
            }
            let mut group = FocusGroup::new(ElementId::NamedChild(self.id.clone().into(), format!("col-{}", col.key).into())).vertical();
            let title = col.title.clone();
            let cards: Vec<AnyElement> = group.within(window, cx, |window, cx| {
                let mut v = Vec::with_capacity(shown.len());
                for i in shown {
                    let card = built.build(i);
                    let pos = BoardPos { col: ci, idx: i };
                    let held = drag.as_ref().is_some_and(|d| d.from == pos);
                    let rid = ElementId::NamedChild(self.id.clone().into(), card.key.clone());
                    let focus = control_focus(&rid, window, cx);
                    if focus.is_focused(window) {
                        let now = focus::Held { col: col.key.clone(), idx: i, card: card.key.clone(), focus: focus.clone() };
                        held_card.update(cx, |h, _| *h = Some(now));
                    }
                    drawn.update(cx, |d, _| d.cards.push((i, card.key.clone(), focus)));
                    let label = card.label.clone();
                    let moves = |dir: Dir| {
                        let (f, lens, key, ok) = (self.on_move.clone(), lens.clone(), card.key.clone(), self.accepts.clone());
                        let moved = moved.clone();
                        move |_: &dyn Action, w: &mut Window, cx: &mut App| {
                            let to = key_target(pos, dir, &lens).filter(|t| allowed(ok.as_ref(), &key, pos, t.col));
                            if let (Some(f), Some(to)) = (&f, to) {
                                focus::expect(&moved, key.clone(), pos, to, w, cx);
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
                        .on_action(move |a: &MoveRight, w, cx| right(a, w, cx));
                    let el = draggable(el, state.clone(), CardDrag { board: self.id.clone(), card: card.key.clone(), from: pos, label, size: size(col_w - sp.s2 * 2., card_h) });
                    v.push(div().absolute().left_0().right_0().top(pitch * i as f32).h(card_h).child(el).into_any_element());
                }
                v
            });
            // Linea d'inserimento: fra due carte, nel posto in cui la carta presa andrebbe lasciata.
            let marker = drag.as_ref().zip(target).filter(|(_, t)| t.col == ci && n > 0).map(|(d, t)| {
                let at = if d.from.col == ci && t.idx > d.from.idx { t.idx + 1 } else { t.idx };
                div().absolute().left_0().right_0().top(pitch * at as f32 - sp.s1).h(k.theme.controls.focus_ring_w).rounded_full().bg(p.accent)
            });
            let zone = DropZone { state: state.clone(), board: self.id.clone(), scroll: scroll.clone(), col: ci, n, pitch: pf, on_move: self.on_move.clone(), accepts: self.accepts.clone() };
            let open = drag.as_ref().is_some_and(|d| allowed(self.accepts.as_ref(), &d.card, d.from, ci));
            let scroll_seen = scroll.clone();
            let base = div()
                .id(ElementId::NamedChild(self.id.clone().into(), format!("body-{}", col.key).into()))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .p(sp.s2);
            let body = zone
                .attach(base)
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
                    .child(crate::inspect::scroll_area(body, ("kosmos-board-body", ci), crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Handle(scroll_seen)))
                    .into_any_element(),
            );
        }
        let veil = self.level.color(k.palette(), false);
        let scroll_id = self.id.clone();
        let scroller = div().id(self.id).size_full().flex().gap(sp.s3).overflow_x_scroll().track_scroll(&hs).children(cols).horizontal_scrollbar(&hs);
        let scroller = crate::inspect::scroll_area(scroller, scroll_id, crate::inspect::ScrollAxis::X, crate::inspect::Extent::Handle(hs.clone()));
        // Le colonne oltre il bordo non si vedono: velo verso `desk` (su cui poggiano le colonne) dove c'è altro contenuto, come `ScrollArea` in verticale.
        div().relative().size_full().child(scroller).child(veil_x(hs.clone(), veil, sp.s6, true)).child(veil_x(hs, veil, sp.s6, false))
    }
}

#[path = "board_drag.rs"]
mod drag;
#[path = "board_focus.rs"]
mod focus;

#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
