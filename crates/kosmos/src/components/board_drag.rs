//! Trascinamento di una carta di [`Board`](super::Board): la carta presa e il posto d'arrivo seguono i dati di adesso,
//! il fantasma segue il puntatore, la colonna riceve il drop. Si appoggia ai calcoli del riordino di P-12 (`drop_slot`).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::super::reorder::drop_slot;
use super::{Accepts, BoardColumn, BoardMove, BoardPos, OnMove, allowed};
use crate::{Elevation, Kosmos, Shape, Text};

/// Carta presa: da dove, dove aveva il punto di presa (px dal bordo alto della carta).
#[derive(Clone)]
pub(super) struct Drag {
    pub(super) card: SharedString,
    pub(super) from: BoardPos,
    grab: f32,
}

#[derive(Default)]
pub(super) struct State {
    drag: Option<Drag>,
    target: Option<BoardPos>,
}

/// Valore trascinato: la bacheca d'origine (le altre lo ignorano), la carta e il suo posto.
pub(super) struct CardDrag {
    pub(super) board: ElementId,
    pub(super) card: SharedString,
    pub(super) from: BoardPos,
    pub(super) label: SharedString,
    pub(super) size: Size<Pixels>,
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

/// Indice d'arrivo di una carta con il bordo superiore a `top` (carte con passo `pitch`) in una colonna di `n` carte;
/// `same`: è la colonna d'origine (la carta presa non conta, quindi non c'è il posto in fondo).
pub(super) fn target_slot(top: f32, pitch: f32, n: usize, same: bool) -> usize {
    drop_slot(top, pitch, if same { n } else { n + 1 })
}

/// Il posto d'arrivo `to` riportato nelle colonne di adesso (lunghe `lens`), con gli stessi limiti di [`target_slot`].
pub(super) fn target_now(from: BoardPos, to: BoardPos, lens: &[usize]) -> Option<BoardPos> {
    let n = *lens.get(to.col)?;
    Some(BoardPos { idx: to.idx.min(n.saturating_sub(usize::from(from.col == to.col))), ..to })
}

/// La carta presa, il posto d'arrivo e le lunghezze delle colonne in questo fotogramma.
pub(super) struct Held {
    pub drag: Option<Drag>,
    pub target: Option<BoardPos>,
    pub lens: Vec<usize>,
}

/// Riporta il trascinamento sulle carte di adesso; va chiamata prima di costruirle.
pub(super) fn follow(state: &Entity<State>, columns: &mut [BoardColumn], accepts: Option<&Accepts>, cx: &mut App) -> Held {
    // Rilasciato fuori da ogni colonna: GPUI ha chiuso il trascinamento senza `on_drop`.
    if state.read(cx).drag.is_some() && !cx.has_active_drag() {
        state.update(cx, |st, _| *st = State::default());
    }
    // Il posto della carta presa segue le carte di adesso (si ricerca solo se non è più lì); se non c'è più il
    // trascinamento finisce senza eventi.
    if let Some(d) = state.read(cx).drag.clone() {
        let mut is_at = |p: BoardPos| columns.get_mut(p.col).is_some_and(|c| p.idx < c.len && c.cards.is_at(p.idx, &d.card));
        if !is_at(d.from) {
            let lens: Vec<usize> = columns.iter().map(|c| c.len).collect();
            let mut all = lens.iter().enumerate().flat_map(|(col, &n)| (0..n).map(move |idx| BoardPos { col, idx }));
            let found = all.find(|&p| columns[p.col].cards.is_at(p.idx, &d.card));
            state.update(cx, |st, _| {
                st.drag = found.map(|from| Drag { from, ..d });
                st.target = st.target.filter(|_| found.is_some());
            });
        }
    }
    let lens: Vec<usize> = columns.iter().map(|c| c.len).collect();
    let (drag, held_to) = {
        let st = state.read(cx);
        (st.drag.clone(), st.target)
    };
    // Anche il posto d'arrivo segue le colonne di adesso: a puntatore fermo nessun movimento lo ricalcola.
    let target = drag.as_ref().zip(held_to).and_then(|(d, t)| target_now(d.from, t, &lens).filter(|t| allowed(accepts, &d.card, d.from, t.col)));
    if target != held_to {
        state.update(cx, |st, _| st.target = target);
    }
    Held { drag, target, lens }
}

/// La carta `el` si può prendere e trascinare.
pub(super) fn draggable<E: StatefulInteractiveElement>(el: E, state: Entity<State>, value: CardDrag) -> E {
    el.on_drag(value, move |d, grab, _, cx| {
        let (card, from, grab) = (d.card.clone(), d.from, f32::from(grab.y));
        state.update(cx, |st, _| {
            st.drag = Some(Drag { card, from, grab });
            st.target = None;
        });
        let (label, size) = (d.label.clone(), d.size);
        cx.new(|_| Ghost { label, size })
    })
}

/// Il corpo della colonna `col` (`n` carte di passo `pitch`) come destinazione del drop.
pub(super) struct DropZone {
    pub state: Entity<State>,
    pub board: ElementId,
    pub scroll: ScrollHandle,
    pub col: usize,
    pub n: usize,
    pub pitch: f32,
    pub on_move: Option<OnMove>,
    pub accepts: Option<Accepts>,
}

impl DropZone {
    pub(super) fn attach<E: InteractiveElement>(self, el: E) -> E {
        let Self { state, board, scroll, col: ci, n, pitch: pf, on_move, accepts: ok_move } = self;
        let (st_move, st_drop, sc_move) = (state.clone(), state, scroll);
        let (board_move, board_drop) = (board.clone(), board);
        el.on_drag_move(move |e: &DragMoveEvent<CardDrag>, w: &mut Window, cx: &mut App| {
            if e.drag(cx).board != board_move {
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
            if d.board != board_drop {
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
    }
}
