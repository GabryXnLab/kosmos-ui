//! Stato e API di `TreeView`: voci, apertura, selezione, filtro, sezioni. Disegno in `render`, tastiera in `keys`,
//! rinomina in `rename`, trascinamento in `dnd`.

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::rename::Rename;
use super::section::{self, Line, TreeSection};
use super::unfold::Unfold;
use super::{Drop, Expansion, Flattener, Modifiers, Row, Selection, TreeEvent, TreeItem, TreeItemGeom, geoms};

pub(super) const ROW_H: f32 = 28.;

/// Albero a righe di altezza fissa, virtualizzato. Si crea con `cx.new(|_| TreeView::new("id").items(..))`, si
/// ascolta con `cx.subscribe` ([`TreeEvent`]) e si aggiorna con `set_items`. Apertura e selezione le tiene lui (per
/// id, sopravvivono a `set_items`) e le notifica; l'etichetta e la posizione delle voci le cambia solo l'app.
pub struct TreeView {
    pub(super) id: SharedString,
    pub(super) items: Vec<TreeItem>,
    pub(super) open: Expansion,
    pub(super) sel: Selection,
    pub(super) filter: Option<SharedString>,
    pub(super) sections: Vec<TreeSection>,
    pub(super) closed_sections: HashSet<SharedString>,
    flat: Flattener,
    mask: Vec<bool>,
    all_rows: Vec<Row>,
    starts: Vec<u32>,
    owner: Vec<u32>,
    closed: Vec<bool>,
    /// Righe visibili (sezioni chiuse escluse) e riga disegnata di ognuna.
    pub(super) rows: Vec<Row>,
    pub(super) lines: Vec<Line>,
    pub(super) line_of_row: Vec<u32>,
    /// Geometria per `drop_target`: le etichette non servono, quindi nessun prestito dalle voci.
    pub(super) drop_geoms: Vec<TreeItemGeom<'static>>,
    /// Voce con il cursore della tastiera.
    pub(super) cursor: Option<u32>,
    pub(super) focus: Option<FocusHandle>,
    pub(super) scroll: UniformListScrollHandle,
    pub(super) bounds: Rc<Cell<Bounds<Pixels>>>,
    pub(super) rename: Option<Rename>,
    pub(super) drop: Option<Drop>,
    pub(super) typed: (String, Option<Instant>),
    /// Espansione o chiusura in corsa (P-12).
    pub(super) unfold: Option<Unfold>,
}

impl EventEmitter<TreeEvent> for TreeView {}

impl TreeView {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            open: Expansion::default(),
            sel: Selection::default(),
            filter: None,
            sections: Vec::new(),
            closed_sections: HashSet::new(),
            flat: Flattener::new(),
            mask: Vec::new(),
            all_rows: Vec::new(),
            starts: Vec::new(),
            owner: Vec::new(),
            closed: Vec::new(),
            rows: Vec::new(),
            lines: Vec::new(),
            line_of_row: Vec::new(),
            drop_geoms: Vec::new(),
            cursor: None,
            focus: None,
            scroll: UniformListScrollHandle::new(),
            bounds: Rc::default(),
            rename: None,
            drop: None,
            typed: (String::new(), None),
            unfold: None,
        }
    }

    pub fn items(mut self, items: Vec<TreeItem>) -> Self {
        self.items = items;
        self.rebuild();
        self
    }

    /// Id delle voci aperte.
    pub fn expanded(mut self, ids: impl IntoIterator<Item = SharedString>) -> Self {
        self.open = Expansion::new(ids);
        self.rebuild();
        self
    }

    pub fn selected(mut self, ids: impl IntoIterator<Item = SharedString>) -> Self {
        self.select_ids(ids);
        self
    }

    pub fn filter(mut self, text: impl Into<SharedString>) -> Self {
        self.filter = Some(text.into()).filter(|t| !t.trim().is_empty());
        self.rebuild();
        self
    }

    pub fn sections(mut self, sections: Vec<TreeSection>) -> Self {
        self.sections = sections;
        self.rebuild();
        self
    }

    /// Nuove voci: apertura e selezione restano per id (le voci sparite escono dalla selezione).
    pub fn set_items(&mut self, items: Vec<TreeItem>, cx: &mut Context<Self>) {
        let (sel, cursor) = (self.selected_ids(), self.cursor.and_then(|c| self.items.get(c as usize)).map(|i| i.id.clone()));
        let renaming = self.rename.as_ref().map(|r| self.items[r.item as usize].id.clone());
        let anchor = self.sel.anchor.and_then(|a| self.items.get(a as usize)).map(|i| i.id.clone());
        // Il bersaglio indica le voci per indice: resta solo se albero e righe sono quelli di prima (dati ricaricati a
        // puntatore fermo), altrimenti lo rimette il prossimo movimento.
        let shape = |t: &TreeItem| (t.id.clone(), t.parent.clone(), t.droppable);
        let held = self.drop.take().filter(|_| self.items.iter().map(shape).eq(items.iter().map(shape))).map(|d| (d, self.rows.clone()));
        self.items = items;
        self.rebuild();
        self.drop = held.filter(|(_, rows)| *rows == self.rows).map(|(d, _)| d);
        self.select_ids(sel);
        // L'àncora di Maiusc resta la voce di prima: ricaricare i dati non sposta l'intervallo.
        self.sel.anchor = anchor.and_then(|id| self.index_of(&id)).or(self.sel.anchor);
        self.cursor = cursor.and_then(|id| self.index_of(&id));
        let at = renaming.and_then(|id| self.index_of(&id));
        match (self.rename.as_mut(), at) {
            (Some(r), Some(at)) => r.item = at,
            _ => self.rename = None,
        }
        cx.notify();
    }

    pub fn set_filter(&mut self, text: &str, cx: &mut Context<Self>) {
        self.filter = Some(SharedString::from(text.to_owned())).filter(|t| !t.trim().is_empty());
        self.rebuild();
        self.sel.retain_visible(&self.rows);
        cx.notify();
    }

    pub fn set_sections(&mut self, sections: Vec<TreeSection>, cx: &mut Context<Self>) {
        self.sections = sections;
        self.rebuild();
        cx.notify();
    }

    /// Id delle voci selezionate, in ordine di selezione.
    pub fn selected_ids(&self) -> Vec<SharedString> {
        self.sel.items.iter().filter_map(|&i| self.items.get(i as usize)).map(|i| i.id.clone()).collect()
    }

    /// Apre gli antenati di `id`, lo seleziona e lo porta in vista. Notifica `Toggle` per ogni antenato aperto e
    /// `Select`. Non fa nulla se la voce non esiste.
    pub fn reveal(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(at) = self.items.iter().position(|i| i.id == id) else { return };
        let (mut p, mut root) = (self.items[at].parent.clone(), at);
        let mut guard = self.items.len();
        let mut opened = Vec::new();
        while let Some(pid) = p.take().filter(|_| guard > 0) {
            guard -= 1;
            if self.open.set(pid.clone(), true) {
                opened.push(pid.clone());
            }
            p = self.items.iter().position(|i| i.id == pid).and_then(|i| {
                root = i;
                self.items[i].parent.clone()
            });
        }
        if self.filter.is_some() {
            self.filter = None;
        }
        if let Some(s) = self.starts.iter().rposition(|&s| s as usize <= root).map(|k| &self.sections[self.owner[k] as usize])
            && self.closed_sections.remove(&s.id)
        {
            opened.push(s.id.clone());
        }
        self.rebuild();
        for id in opened {
            cx.emit(TreeEvent::Toggle { id, open: true });
        }
        if let Some(r) = self.rows.iter().position(|r| r.item == at as u32) {
            self.select_row(r, Modifiers::default(), cx);
        }
        cx.notify();
    }

    pub(super) fn index_of(&self, id: &str) -> Option<u32> {
        self.items.iter().position(|i| i.id == id).map(|i| i as u32)
    }

    /// La voce `id` vista all'indice `hint` nell'ultimo disegno: fra dati nuovi e ridisegno può essersi spostata o non esserci più.
    pub(super) fn item_at(&self, hint: u32, id: &str) -> Option<u32> {
        self.items.get(hint as usize).filter(|i| i.id == id).map(|_| hint).or_else(|| self.index_of(id))
    }

    pub(super) fn select_ids(&mut self, ids: impl IntoIterator<Item = SharedString>) {
        let ids: HashSet<SharedString> = ids.into_iter().collect();
        self.sel.items = (0..self.items.len() as u32).filter(|&i| ids.contains(&self.items[i as usize].id)).collect();
        self.sel.anchor = self.sel.items.first().copied();
    }

    pub(super) fn focus_handle(&mut self, cx: &mut Context<Self>) -> FocusHandle {
        self.focus.get_or_insert_with(|| cx.focus_handle()).clone()
    }

    /// Riappiattisce dopo un cambio di voci, apertura, filtro o sezioni.
    pub(super) fn rebuild(&mut self) {
        self.unfold = None;
        let mut g = Vec::new();
        geoms(&self.items, &mut g);
        self.open.mask(&self.items, &mut self.mask);
        self.flat.flatten(&g, &self.mask, self.filter.as_deref(), &mut self.all_rows);
        self.drop_geoms.clear();
        self.drop_geoms.extend(g.iter().map(|t| TreeItemGeom { parent: t.parent, label: "", expandable: t.expandable, droppable: t.droppable }));
        section::starts(&self.items, &self.sections, &mut self.starts, &mut self.owner);
        self.closed.clear();
        self.closed.extend(self.owner.iter().map(|&k| self.closed_sections.contains(&self.sections[k as usize].id)));
        section::layout(&self.all_rows, &self.starts, &self.owner, &self.closed, &mut self.rows, &mut self.lines);
        self.line_of_row.clear();
        self.line_of_row.resize(self.rows.len(), 0);
        for (l, line) in self.lines.iter().enumerate() {
            if let Line::Row(r) = line {
                self.line_of_row[*r as usize] = l as u32;
            }
        }
    }

    fn item_line(&self, item: u32) -> Option<usize> {
        let r = self.rows.iter().position(|r| r.item == item)?;
        self.line_of_row.get(r).map(|&l| l as usize)
    }

    /// Corsa dopo l'apertura o la chiusura di `item`, dallo stato prima del cambio (linee, linea della voce, righe).
    fn unfold_from(&self, open: bool, (len, at, rows, lines): (usize, Option<usize>, Vec<Row>, Vec<Line>)) -> Option<Unfold> {
        let line = at? + 1;
        let n = len.abs_diff(self.lines.len());
        if n == 0 || open != (self.lines.len() > len) {
            return None;
        }
        let ghosts = if open {
            Vec::new()
        } else {
            // Le righe che escono, dallo stato di prima; una sezione in mezzo (non succede fra padre e figli) annulla la corsa.
            lines.get(line..line + n)?.iter().map(|l| match l {
                Line::Row(r) => rows.get(*r as usize).copied(),
                Line::Section(_) => None,
            }).collect::<Option<Vec<_>>>()?
        };
        Some(Unfold { line: line as u32, n: n as u32, open, ghosts, since: Instant::now() })
    }

    pub(super) fn cursor_row(&self) -> Option<usize> {
        let c = self.cursor?;
        self.rows.iter().position(|r| r.item == c)
    }

    /// Clic o passo di tastiera sulla riga `row`: aggiorna selezione e cursore e notifica se è cambiata.
    pub(super) fn select_row(&mut self, row: usize, m: Modifiers, cx: &mut Context<Self>) {
        let Some(r) = self.rows.get(row) else { return };
        self.cursor = Some(r.item);
        if self.sel.click(&self.rows, row, m) {
            let ids = self.selected_ids();
            cx.emit(TreeEvent::Select(ids));
        }
        cx.notify();
    }

    /// Come [`Self::select_row`] per la voce `item`; nulla se la sua riga non è visibile.
    pub(super) fn select_item(&mut self, item: u32, m: Modifiers, cx: &mut Context<Self>) {
        if let Some(row) = self.rows.iter().position(|r| r.item == item) {
            self.select_row(row, m, cx);
        }
    }

    pub(super) fn set_open(&mut self, item: u32, open: bool, cx: &mut Context<Self>) {
        let id = self.items[item as usize].id.clone();
        if self.open.set(id.clone(), open) {
            let before = (self.lines.len(), self.item_line(item), self.rows.clone(), self.lines.clone());
            self.rebuild();
            if !cx.reduce_motion() {
                self.unfold = self.unfold_from(open, before);
            }
            self.sel.retain_visible(&self.rows);
            cx.emit(TreeEvent::Toggle { id, open });
            cx.notify();
        }
    }

    pub(super) fn toggle_section(&mut self, k: u32, cx: &mut Context<Self>) {
        let Some(id) = self.sections.get(k as usize).map(|s| s.id.clone()) else { return };
        let open = self.closed_sections.remove(&id);
        if !open {
            self.closed_sections.insert(id.clone());
        }
        self.rebuild();
        self.sel.retain_visible(&self.rows);
        cx.emit(TreeEvent::Toggle { id, open });
        cx.notify();
    }

    /// Voci mosse prendendo `item`: la selezione se ne fa parte, altrimenti solo lui (solo le trascinabili).
    pub(super) fn drag_items(&self, item: u32) -> Vec<u32> {
        let from = if self.sel.contains(item) { self.sel.items.clone() } else { vec![item] };
        from.into_iter().filter(|&i| self.items[i as usize].draggable).collect()
    }

    pub(super) fn scroll_to_row(&self, row: usize) {
        if let Some(&l) = self.line_of_row.get(row) {
            self.scroll.scroll_to_item(l as usize, ScrollStrategy::Nearest);
        }
    }
}
