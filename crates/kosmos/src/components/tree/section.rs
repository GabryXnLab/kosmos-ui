//! Sezioni: intestazioni che raggruppano le radici, collassabili. Puro: decide quali righe si vedono e dove vanno
//! le intestazioni.

use gpui_kit::SharedString;

use super::{Row, TreeItem};
use crate::components::Tone;

/// Intestazione di un gruppo di radici. La sezione comincia alla radice `first` e dura fino alla `first` della
/// successiva (ordine del vettore delle voci): con un filtro l'intestazione sta sulla prima radice ancora visibile
/// del gruppo, e senza radici visibili sparisce. Le sezioni si danno nell'ordine delle voci.
#[derive(Clone)]
pub struct TreeSection {
    pub id: SharedString,
    pub label: SharedString,
    pub first: SharedString,
    pub tone: Option<Tone>,
    /// Segno a destra (conteggio).
    pub count: Option<SharedString>,
}

impl TreeSection {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, first: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), first: first.into(), tone: None, count: None }
    }
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }
    pub fn count(mut self, c: impl Into<SharedString>) -> Self {
        self.count = Some(c.into());
        self
    }
}

/// Una riga dell'elenco disegnato: intestazione di sezione (indice nel vettore delle sezioni) o riga d'albero
/// (indice nelle righe visibili).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Section(u32),
    Row(u32),
}

/// Indice di voce da cui parte ogni sezione, nell'ordine delle sezioni; quelle con `first` sconosciuto restano fuori
/// (`starts[k]` è la sezione `owner[k]`).
pub fn starts(items: &[TreeItem], sections: &[TreeSection], starts: &mut Vec<u32>, owner: &mut Vec<u32>) {
    starts.clear();
    owner.clear();
    for (k, s) in sections.iter().enumerate() {
        if let Some(i) = items.iter().position(|t| t.id == s.first) {
            starts.push(i as u32);
            owner.push(k as u32);
        }
    }
}

/// Dalle righe appiattite alle righe visibili (`rows`, senza quelle di sezioni chiuse) e all'elenco da disegnare
/// (`lines`). `starts` è crescente; `closed[k]` = sezione `owner[k]` chiusa.
pub fn layout(all: &[Row], starts: &[u32], owner: &[u32], closed: &[bool], rows: &mut Vec<Row>, lines: &mut Vec<Line>) {
    rows.clear();
    lines.clear();
    let mut cur: Option<usize> = None;
    let mut hidden = false;
    for r in all {
        if r.depth == 0 && !starts.is_empty() {
            let s = starts.partition_point(|&s| s <= r.item).checked_sub(1);
            if s != cur {
                cur = s;
                hidden = false;
                if let Some(s) = s {
                    lines.push(Line::Section(owner[s]));
                    hidden = closed[s];
                }
            }
        }
        if !hidden {
            lines.push(Line::Row(rows.len() as u32));
            rows.push(*r);
        }
    }
}
