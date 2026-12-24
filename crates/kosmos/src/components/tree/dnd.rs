//! Trascinamento: carico del drag, fantasma e traduzione del rilascio in `TreeEvent::Move` (puro).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Drop, TreeEvent, TreeItem};
use crate::{Kosmos, TypeStyled};

/// Carico di un trascinamento: l'albero di origine e la voce presa; le voci mosse (la selezione se la voce ne fa
/// parte) si leggono dall'albero al rilascio.
#[derive(Clone)]
pub(super) struct TreeDrag {
    pub view: EntityId,
    /// Per id: le voci possono cambiare durante il trascinamento.
    pub item: SharedString,
}

/// Fantasma sotto il puntatore: etichetta e quante altre voci porta.
pub(crate) struct DragGhost {
    pub label: SharedString,
    pub more: usize,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        div()
            .px(sp.s2)
            .h(s.control_h_sm)
            .flex()
            .items_center()
            .gap(sp.s2)
            .rounded(s.r_xs)
            .bg(p.float)
            .border_1()
            .border_color(p.line_strong)
            .type_style(k.theme.type_scale.small, None)
            .text_color(p.fg)
            .child(self.label.clone())
            .when(self.more > 0, |d| d.child(div().text_color(p.fg3).child(format!("+{}", self.more))))
    }
}

/// Evento di spostamento per un rilascio. «Dopo» una voce = prima del fratello successivo (stesso genitore, ordine
/// del vettore), o in coda ai figli del genitore (alle radici senza genitore) se non ce n'è.
pub(super) fn move_event(items: &[TreeItem], ids: Vec<SharedString>, to: Drop) -> TreeEvent {
    let (into, before) = match to {
        Drop::Into(i) => (Some(items[i as usize].id.clone()), None),
        Drop::Before(i) => (None, Some(items[i as usize].id.clone())),
        Drop::After(i) => {
            let it = &items[i as usize];
            match items[i as usize + 1..].iter().find(|n| n.parent == it.parent && !ids.contains(&n.id)) {
                Some(n) => (None, Some(n.id.clone())),
                None => (it.parent.clone().filter(|p| items.iter().any(|t| &t.id == p)), None),
            }
        }
    };
    TreeEvent::Move { ids, into, before }
}

impl super::TreeView {
    /// Il trascinamento passa sul punto `pos` (finestra) di un elenco con `bounds`: aggiorna il bersaglio.
    pub(super) fn drag_over(&mut self, from: &str, pos: Point<Pixels>, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        let from = self.index_of(from).filter(|_| bounds.contains(&pos));
        let to = from.and_then(|from| self.drop_at(from, f32::from(pos.y - bounds.origin.y - self.scroll.0.borrow().base_handle.offset().y)));
        if to != self.drop {
            self.drop = to;
            cx.notify();
        }
    }

    /// Bersaglio per l'ordinata `y` nel contenuto scorrevole: le intestazioni di sezione non accettano rilasci.
    fn drop_at(&self, from: u32, y: f32) -> Option<Drop> {
        use super::view::ROW_H;
        if y < 0. {
            return None;
        }
        let line = (y / ROW_H) as usize;
        let super::Line::Row(r) = *self.lines.get(line)? else { return None };
        let dragged = self.drag_items(from);
        super::drop_target(&self.rows, &self.drop_geoms, &dragged, r as f32 * ROW_H + (y - line as f32 * ROW_H), ROW_H)
    }

    /// Rilascio: emette `Move` con le voci prese per `from` verso il bersaglio dell'ultimo passaggio.
    pub(super) fn drop_now(&mut self, from: &str, cx: &mut Context<Self>) {
        let Some(to) = self.drop.take() else { return };
        cx.notify();
        let ids = self.index_of(from).map(|i| self.drag_items(i)).unwrap_or_default();
        // Un filtro messo col trascinamento in corso può aver nascosto il bersaglio: non riceve nulla.
        let (Drop::Before(target) | Drop::Into(target) | Drop::After(target)) = to;
        if !ids.is_empty() && self.rows.iter().any(|r| r.item == target) {
            let ids = ids.into_iter().map(|i| self.items[i as usize].id.clone()).collect();
            cx.emit(move_event(&self.items, ids, to));
        }
    }
}
