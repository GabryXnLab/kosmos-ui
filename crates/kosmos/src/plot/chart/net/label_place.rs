//! Scelta delle etichette di un fotogramma (pura): ordine di priorità, ingombro stimato e rifiuto di quelle che ne
//! coprirebbero un'altra. I buffer si riusano da un fotogramma all'altro.

use gpui_kit::Hsla;

use super::lod::MAX_LABELS;
use super::obstacles::Discs;
use super::scene::{Drawn, Role};
use crate::Palette;

/// Distanza (px) fra il bordo del nodo e l'etichetta.
pub const GAP: f32 = 4.;
/// Margine (px) da lasciare libero fra due etichette.
const MARGIN: f32 = 3.;
/// Caratteri massimi di un'etichetta a riposo; sotto il mouse o selezionata il testo è pieno.
pub const SHORT_CHARS: usize = 26;

/// Ingombro del testo: larghezza media di un carattere e altezza della riga, in px.
#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub em: f32,
    pub line: f32,
}

impl Default for Metrics {
    fn default() -> Self {
        Self { em: 7., line: 17. }
    }
}

impl Metrics {
    /// Dal corpo del testo in px.
    pub fn for_size(size: f32) -> Self {
        Self { em: size * 0.56, line: size * 1.3 }
    }
}

/// Dati per nodo che servono alla scelta (lunghezze in caratteri e selezione).
pub struct Spec<'a> {
    pub short: &'a [u16],
    pub full: &'a [u16],
    pub selected: &'a [bool],
    /// Nodi che hanno sempre l'etichetta (risultati di ricerca, nodi del cammino), con il testo corto.
    pub keep: &'a [bool],
    pub metrics: Metrics,
}

impl Spec<'_> {
    /// Il testo pieno spetta al nodo sotto il mouse e a quelli selezionati.
    pub fn is_full(&self, i: u32, role: Role) -> bool {
        role == Role::Hover || self.selected.get(i as usize).copied().unwrap_or(false)
    }
}

#[derive(Default)]
pub struct Placer {
    cand: Vec<(u64, u32)>,
    boxes: Vec<[f32; 4]>,
    discs: Discs,
}

impl Placer {
    /// Riempie `out` con i posti di `nodes` da etichettare. Priorità: nodo sotto il mouse, selezionati, vicinato, poi
    /// per peso (`rank`). Sotto il mouse, selezionati e `keep` restano sempre; gli altri solo se non coprono una già
    /// scelta né il disco di un altro nodo in vista, di qualunque peso (la piastra di fondo è quasi opaca): l'etichetta
    /// che non trova posto si omette.
    /// `wanted(k, d)` dice se il nodo ha diritto all'etichetta per zoom e peso.
    pub fn place(&mut self, nodes: &[Drawn], rank: &[u32], spec: &Spec, wanted: impl Fn(&Drawn) -> bool, out: &mut Vec<u32>) {
        self.cand.clear();
        self.boxes.clear();
        out.clear();
        self.discs.build(nodes);
        let selected = |d: &Drawn| spec.selected.get(d.i as usize).copied().unwrap_or(false) || spec.keep.get(d.i as usize).copied().unwrap_or(false);
        for (k, d) in nodes.iter().enumerate() {
            let class: u64 = match d.role {
                Role::Hover => 0,
                _ if selected(d) => 1,
                Role::Neighbor => 2,
                _ if wanted(d) => 3,
                _ => continue,
            };
            self.cand.push((class << 32 | rank[d.i as usize] as u64, k as u32));
        }
        self.cand.sort_unstable();
        for &(key, k) in &self.cand {
            let forced = key >> 32 <= 1;
            if !forced && out.len() >= MAX_LABELS {
                break;
            }
            let d = &nodes[k as usize];
            let chars = if spec.is_full(d.i, d.role) { spec.full } else { spec.short };
            let b = bounds(d, chars[d.i as usize], &spec.metrics);
            if forced || (!self.boxes.iter().any(|o| overlap(&b, o)) && !self.discs.hits(nodes, k, &b)) {
                self.boxes.push(b);
                out.push(k);
            }
        }
    }
}

/// Rettangolo `[x0, y0, x1, y1]` dell'etichetta sotto il nodo, con il margine incluso.
pub fn bounds(d: &Drawn, chars: u16, m: &Metrics) -> [f32; 4] {
    let half = chars as f32 * m.em * 0.5 + MARGIN;
    let y = d.at[1] + d.r.max(1.) + GAP;
    [d.at[0] - half, y - MARGIN * 0.5, d.at[0] + half, y + m.line + MARGIN * 0.5]
}

fn overlap(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Accorcia a `max` caratteri con «…», tagliando a un confine di parola se cade negli ultimi 8 caratteri.
pub fn ellipsize(s: &str, max: usize) -> Option<String> {
    let (cut, _) = s.char_indices().nth(max)?;
    let head = &s[..cut];
    let word = head.rfind([' ', '-', '_', '/', ':']).filter(|&i| head[i..].chars().count() <= 8 && i > 0);
    let head = word.map_or(head, |i| &head[..i]);
    Some(format!("{}…", head.trim_end()))
}

/// Opacità della piastra di fondo dell'etichetta: il testo sta sempre su `bg`, mai direttamente su un nodo o un arco.
pub const PLATE_ALPHA: f32 = 0.86;

/// Colore del testo: pieno per nodo sotto il mouse, vicinato e testo intero; secondario a riposo; terziario se attenuato.
pub fn ink(p: &Palette, role: Role, full: bool) -> Hsla {
    match role {
        Role::Hover | Role::Neighbor => p.fg,
        Role::Dim => p.fg3,
        Role::Normal if full => p.fg,
        Role::Normal => p.fg2,
    }
}

/// Piastra dietro il testo.
pub fn plate(p: &Palette) -> Hsla {
    p.bg.opacity(PLATE_ALPHA)
}

#[cfg(test)]
#[path = "label_tests.rs"]
mod tests;
