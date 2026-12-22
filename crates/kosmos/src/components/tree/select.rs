//! Selezione a intervalli con Maiusc e a salti con Ctrl, sulle righe visibili.

use std::collections::HashSet;

use super::Row;

/// Voci fra due righe visibili, estremi inclusi, in ordine di riga (`from` e `to` in qualunque ordine,
/// fuori intervallo = ritagliati).
pub fn range(rows: &[Row], from: usize, to: usize) -> Vec<u32> {
    let mut out = Vec::new();
    range_into(rows, from, to, &mut out);
    out
}

pub fn range_into(rows: &[Row], from: usize, to: usize, out: &mut Vec<u32>) {
    out.clear();
    if rows.is_empty() {
        return;
    }
    let last = rows.len() - 1;
    let (a, b) = (from.min(to).min(last), from.max(to).min(last));
    out.extend(rows[a..=b].iter().map(|r| r.item));
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    /// Ctrl (o Cmd).
    pub ctrl: bool,
}

/// Selezione per indice di voce, con l'àncora dell'intervallo (per voce, non per riga: regge un filtro che cambia).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub items: Vec<u32>,
    pub anchor: Option<u32>,
}

impl Selection {
    pub fn contains(&self, item: u32) -> bool {
        self.items.contains(&item)
    }

    /// Clic sulla riga `row`. Maiusc: intervallo dall'àncora (se l'àncora non è visibile, solo la riga); l'àncora resta.
    /// Ctrl: aggiunge o toglie la voce e la fa àncora. Nessuno: solo quella voce, che diventa àncora.
    /// Maiusc+Ctrl: aggiunge l'intervallo alla selezione. `true` se la selezione è cambiata.
    pub fn click(&mut self, rows: &[Row], row: usize, m: Modifiers) -> bool {
        let Some(r) = rows.get(row) else { return false };
        let before = self.items.clone();
        if m.shift {
            let a = self.anchor.and_then(|a| rows.iter().position(|x| x.item == a)).unwrap_or(row);
            let mut span = range(rows, a, row);
            if m.ctrl {
                let has: HashSet<u32> = self.items.iter().copied().collect();
                span.retain(|i| !has.contains(i));
                self.items.extend(span);
            } else {
                self.items = span;
            }
            if self.anchor.is_none() {
                self.anchor = Some(r.item);
            }
        } else if m.ctrl {
            match self.items.iter().position(|&i| i == r.item) {
                Some(p) => {
                    self.items.remove(p);
                }
                None => self.items.push(r.item),
            }
            self.anchor = Some(r.item);
        } else {
            self.items.clear();
            self.items.push(r.item);
            self.anchor = Some(r.item);
        }
        self.items != before
    }

    /// Toglie le voci non più visibili (dopo un filtro o un collasso).
    pub fn retain_visible(&mut self, rows: &[Row]) {
        if self.items.len() < 2 {
            return self.items.retain(|i| rows.iter().any(|r| r.item == *i));
        }
        let seen: HashSet<u32> = rows.iter().map(|r| r.item).collect();
        self.items.retain(|i| seen.contains(i));
    }
}
