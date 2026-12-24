//! Cartelle, trascinamento e tastiera di [`MasterDetail`]: cablaggio GPUI sopra la logica pura di `master_detail_tree`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;
use crate::components::interact::{ForcedState, forced};

use super::master_detail::MasterDetail;
use super::master_detail_tree::{DropAt, MasterDetailMove, MasterDetailToggle, NavKey, Shift, closed_target, drop_target, horizontal, key_move, move_for};

/// Carico di un trascinamento: l'elenco di origine (gli altri lo ignorano) e la voce presa.
#[derive(Clone)]
pub(super) struct MdDrag {
    pub view: EntityId,
    /// Per id: le voci possono cambiare durante il trascinamento.
    pub item: SharedString,
}

impl MasterDetail {
    /// Trascinamento e Alt+frecce: emette [`MasterDetailMove`], l'app lo applica con `set_items`.
    pub fn reorder(mut self) -> Self {
        self.reorder = true;
        self
    }

    /// Cartelle chiuse (id); ogni cambio emette [`MasterDetailToggle`].
    pub fn collapsed(mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.collapsed = ids.into_iter().map(Into::into).collect();
        self.rows = super::master_detail_tree::visible_rows(&self.items, &self.collapsed, "");
        self
    }

    /// Sostituisce le cartelle chiuse, senza eventi.
    pub fn set_collapsed(&mut self, ids: impl IntoIterator<Item = impl Into<SharedString>>, cx: &mut Context<Self>) {
        self.collapsed = ids.into_iter().map(Into::into).collect();
        let q = self.query(cx);
        self.refilter(&q);
        cx.notify();
    }

    fn query(&self, cx: &App) -> String {
        self.search.as_ref().map(|s| s.read(cx).value().to_string()).unwrap_or_default()
    }

    /// Apre, chiude (`open = None` inverte) la cartella `item` ed emette [`MasterDetailToggle`].
    pub(super) fn toggle(&mut self, item: usize, open: Option<bool>, cx: &mut Context<Self>) {
        let it = &self.items[item];
        let was_open = !self.collapsed.contains(&it.id);
        let open = open.unwrap_or(!was_open);
        if open == was_open {
            return;
        }
        let id = it.id.clone();
        if open {
            self.collapsed.remove(&id);
        } else {
            self.collapsed.insert(id.clone());
        }
        let q = self.query(cx);
        self.refilter(&q);
        cx.emit(MasterDetailToggle { id, open });
        cx.notify();
    }

    /// Voci portate dal trascinamento di `from`, nell'ordine dell'elenco.
    fn dragged(&self, from: usize) -> Vec<usize> {
        let mut v: Vec<usize> = if self.sel.contains(from) { self.sel.keys().collect() } else { vec![from] };
        v.sort_by_key(|i| self.rows.iter().position(|r| r.item == *i).unwrap_or(usize::MAX));
        v
    }

    /// La voce `id` vista all'indice `hint` nell'ultimo disegno: fra dati nuovi e ridisegno può essersi spostata o non esserci più.
    pub(super) fn item_at(&self, hint: usize, id: &str) -> Option<usize> {
        self.items.get(hint).filter(|it| it.id == id).map(|_| hint).or_else(|| self.items.iter().position(|it| it.id == id))
    }

    /// Titolo e numero delle altre voci per il fantasma del trascinamento di `from`.
    pub(super) fn ghost_data(&self, from: usize) -> (SharedString, usize) {
        (self.items[from].title.clone(), self.dragged(from).len().saturating_sub(1))
    }

    /// Il trascinamento passa sul punto `pos` della riga `item` (`bounds` = la riga): bersaglio dalla frazione verticale.
    pub(super) fn over_row(&mut self, from: &str, item: usize, pos: Point<Pixels>, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if !bounds.contains(&pos) || self.strip.is_some_and(|b| b.contains(&pos)) {
            return;
        }
        let Some(from) = self.items.iter().position(|it| it.id == from) else { return };
        let Some(at) = self.rows.iter().position(|r| r.item == item) else { return };
        let frac = (pos.y - bounds.origin.y) / bounds.size.height;
        let to = drop_target(&self.rows, &self.items, &self.dragged(from), at, frac);
        self.set_drop(to, cx);
    }

    /// Sul punto `pos` della zona sotto l'ultima riga: in coda alla radice.
    pub(super) fn over_root(&mut self, pos: Point<Pixels>, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if bounds.contains(&pos) {
            self.set_drop(Some(DropAt::Root), cx);
        }
    }

    /// Cambia il bersaglio; una cartella chiusa sotto il puntatore si apre dopo `motion.hover_open`.
    pub(super) fn set_drop(&mut self, to: Option<DropAt>, cx: &mut Context<Self>) {
        if to == self.drop {
            return;
        }
        self.drop = to;
        self.hover_open = None;
        if to.is_none() {
            self.strip = None;
        }
        if let Some(DropAt::Into(f)) = to
            && self.rows.iter().any(|r| r.item == f && r.open == Some(false))
        {
            let wait = Kosmos::get(cx).theme.motion.hover_open;
            self.hover_open = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |t, cx| {
                    if t.drop == Some(DropAt::Into(f)) {
                        t.toggle(f, Some(true), cx);
                    }
                });
            }));
        }
        cx.notify();
    }

    /// Rilascio sull'elenco: emette [`MasterDetailMove`] verso l'ultimo bersaglio (nessun evento senza bersaglio).
    pub(super) fn drop_now(&mut self, from: &str, cx: &mut Context<Self>) {
        let Some(to) = self.drop.take() else { return };
        self.hover_open = None;
        self.strip = None;
        cx.notify();
        let Some(from) = self.items.iter().position(|it| it.id == from) else { return };
        // Una cartella chiusa col trascinamento in corso può aver nascosto il bersaglio: non riceve nulla.
        if let DropAt::Before(i) | DropAt::After(i) | DropAt::Into(i) = to
            && !self.rows.iter().any(|r| r.item == i)
        {
            return;
        }
        let ids = self.dragged(from).into_iter().map(|i| self.items[i].id.clone()).collect();
        cx.emit(move_for(&self.items, ids, to));
    }

    /// Bersaglio disegnato: quello del trascinamento, o con `KOSMOS_FORCE_STATE=drop` una cartella evidenziata e una linea.
    pub(super) fn drops(&self) -> Vec<DropAt> {
        if self.drop.is_some() || !self.reorder || forced(&ElementId::Name(self.id.into())) != Some(ForcedState::Drop) {
            return self.drop.into_iter().collect();
        }
        let first = |folder| self.rows.iter().map(|r| r.item).find(|&i| self.items[i].folder == folder && !self.items[i].group);
        first(true).map(DropAt::Into).into_iter().chain(first(false).map(DropAt::After)).collect()
    }

    pub(super) fn key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (key, m) = (ev.keystroke.key.as_str(), ev.keystroke.modifiers);
        if key == "escape" && cx.has_active_drag() {
            cx.stop_active_drag(window);
            self.set_drop(None, cx);
            return;
        }
        let cursor_folder = self.cursor.filter(|&c| self.items[c].folder);
        if m.alt && self.reorder {
            let dir = match key {
                "up" => Shift::Up,
                "down" => Shift::Down,
                "left" => Shift::Out,
                "right" => Shift::In,
                _ => return,
            };
            let moved: Vec<usize> = cursor_folder.map_or_else(|| self.sel.keys().collect(), |c| vec![c]);
            if let Some(mv) = key_move(&self.rows, &self.items, &moved, dir) {
                if let Some(at) = closed_target(&self.rows, &self.items, &mv) {
                    self.toggle(self.rows[at].item, Some(true), cx);
                }
                cx.emit::<MasterDetailMove>(mv);
            }
            return;
        }
        match key {
            "down" => self.step(1, cx),
            "up" => self.step(-1, cx),
            "left" | "right" => {
                let Some(cur) = self.cursor.or(self.sel.primary()) else { return };
                match horizontal(&self.rows, &self.items, cur, key == "right") {
                    Some(NavKey::Toggle(i, open)) => self.toggle(i, Some(open), cx),
                    Some(NavKey::Cursor(i)) if self.items[i].folder => {
                        self.cursor = Some(i);
                        cx.notify();
                    }
                    Some(NavKey::Cursor(i)) => self.pick(i, false, false, cx),
                    None => {}
                }
            }
            // Con una riga a fuoco ci pensa il suo clic da tastiera: qui solo se il fuoco è rimasto sul contenitore.
            "enter" | "space" if self.focus.is_focused(window) => {
                if let Some(c) = cursor_folder {
                    self.toggle(c, None, cx);
                }
            }
            "enter" if !m.modified() => {
                if let Some(ix) = self.sel.primary().filter(|_| cursor_folder.is_none()) {
                    self.activate(ix, cx);
                }
            }
            _ => {}
        }
        if matches!(key, "up" | "down" | "left" | "right") {
            self.focus_row.set(self.cursor.or(self.sel.primary()));
        }
    }
}
