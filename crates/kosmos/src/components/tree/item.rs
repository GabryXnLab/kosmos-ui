use std::collections::HashSet;

use gpui_kit::*;

use super::TreeItemGeom;
use crate::components::{IconSource, Tone};

/// Voce dell'albero. `parent: None` = radice; l'ordine del vettore è l'ordine dei fratelli.
/// Un genitore che non esiste nel vettore rende la voce una radice.
#[derive(Clone)]
pub struct TreeItem {
    pub id: SharedString,
    pub parent: Option<SharedString>,
    pub label: SharedString,
    pub icon: Option<IconSource>,
    pub tone: Option<Tone>,
    /// Segno a destra (conteggio o stato).
    pub badge: Option<SharedString>,
    /// Tooltip dell'etichetta troncata.
    pub hint: Option<SharedString>,
    /// Mostra la freccia anche senza figli (contenuto da caricare).
    pub expandable: bool,
    pub draggable: bool,
    /// Accetta rilasci «dentro».
    pub droppable: bool,
}

impl TreeItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            parent: None,
            label: label.into(),
            icon: None,
            tone: None,
            badge: None,
            hint: None,
            expandable: false,
            draggable: true,
            droppable: false,
        }
    }
    pub fn parent(mut self, p: impl Into<SharedString>) -> Self {
        self.parent = Some(p.into());
        self
    }
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }
    pub fn badge(mut self, b: impl Into<SharedString>) -> Self {
        self.badge = Some(b.into());
        self
    }
    pub fn hint(mut self, h: impl Into<SharedString>) -> Self {
        self.hint = Some(h.into());
        self
    }
    pub fn expandable(mut self, e: bool) -> Self {
        self.expandable = e;
        self
    }
    pub fn draggable(mut self, d: bool) -> Self {
        self.draggable = d;
        self
    }
    pub fn droppable(mut self, d: bool) -> Self {
        self.droppable = d;
        self
    }
}

/// Eventi emessi dall'albero: lo stato lo cambia l'app, mai il componente (la rinomina non cambia
/// l'etichetta finché l'app non conferma).
#[derive(Clone, Debug)]
pub enum TreeEvent {
    Open(SharedString),
    Select(Vec<SharedString>),
    Toggle { id: SharedString, open: bool },
    Rename { id: SharedString, name: SharedString },
    /// `into` e `before` esclusivi: `into` = in coda ai figli, `before` = prima di quella voce;
    /// entrambi `None` = in coda alle radici.
    Move { ids: Vec<SharedString>, into: Option<SharedString>, before: Option<SharedString> },
    Context { id: SharedString, at: Point<Pixels> },
    CreateIn { parent: Option<SharedString> },
}

/// Insieme degli id aperti (stato dell'app, per id: sopravvive a `set_items`).
#[derive(Clone, Debug, Default)]
pub struct Expansion(HashSet<SharedString>);

impl Expansion {
    pub fn new(open: impl IntoIterator<Item = SharedString>) -> Self {
        Self(open.into_iter().collect())
    }
    pub fn is_open(&self, id: &str) -> bool {
        self.0.contains(id)
    }
    /// Imposta; `true` se è cambiato.
    pub fn set(&mut self, id: SharedString, open: bool) -> bool {
        if open { self.0.insert(id) } else { self.0.remove(&id) }
    }
    /// Maschera per indice di voce, nel buffer riusato, come la vuole `Flattener`.
    pub fn mask(&self, items: &[TreeItem], out: &mut Vec<bool>) {
        out.clear();
        out.extend(items.iter().map(|i| self.0.contains(&i.id)));
    }
}

/// Vista geometrica delle voci per `flatten`: prende in prestito le etichette, nessuna copia.
/// Il genitore diventa indice (una sola passata con mappa id → indice).
pub fn geoms<'a>(items: &'a [TreeItem], out: &mut Vec<TreeItemGeom<'a>>) {
    use std::collections::HashMap;
    let index: HashMap<&str, u32> = items.iter().enumerate().map(|(i, t)| (t.id.as_ref(), i as u32)).collect();
    out.clear();
    out.extend(items.iter().map(|t| TreeItemGeom {
        parent: t.parent.as_deref().and_then(|p| index.get(p).copied()),
        label: &t.label,
        expandable: t.expandable,
        droppable: t.droppable,
    }));
}
