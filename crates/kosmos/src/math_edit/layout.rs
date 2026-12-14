//! Layout puro: rettangolo di ogni riga, casella e posizione del cursore. La misura del testo è dietro [`Measure`].

use std::collections::HashMap;

use super::cursor::Cursor;
use super::measure::{Ctx, measure_row};
use super::model::Row;
use super::place::place;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }
    /// Bordi compresi, con una tolleranza per gli arrotondamenti delle somme in virgola mobile.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        const EPS: f32 = 1e-3;
        x >= self.x - EPS && x <= self.right() + EPS && y >= self.y - EPS && y <= self.bottom() + EPS
    }
}

/// Ruolo tipografico di un carattere: lo assegna il layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphStyle {
    /// Lettera isolata: corsivo.
    Variable,
    Digit,
    BinaryOp,
    Relation,
    /// Nome di funzione noto (`sin`, `lim`…): tondo.
    Function,
    /// Punteggiatura, parentesi, simboli e glifi grandi.
    Symbol,
}

pub trait Measure {
    fn advance(&self, c: char, style: GlyphStyle, size: f32) -> f32;
    /// (ascesa, discesa) di una riga a quella dimensione.
    fn line(&self, size: f32) -> (f32, f32);
}

/// Un nodo di una riga: il suo rettangolo e, se è un carattere, ciò che va disegnato.
#[derive(Clone, Debug)]
pub struct ItemBox {
    pub rect: Rect,
    pub glyph: Option<(char, GlyphStyle)>,
}

/// Una riga (radice o casella): rettangolo, linea di base, dimensione del testo, x di ogni posizione del cursore
/// (una in più dei nodi) e rettangolo di ogni nodo.
#[derive(Clone, Debug)]
pub struct RowBox {
    pub path: Vec<(usize, usize)>,
    pub rect: Rect,
    pub baseline: f32,
    pub size: f32,
    pub carets: Vec<f32>,
    pub items: Vec<ItemBox>,
}

pub struct Layout {
    pub(super) rows: Vec<RowBox>,
    pub(super) by_path: HashMap<Vec<(usize, usize)>, usize>,
}

pub fn layout(row: &Row, base_size: f32, m: &dyn Measure) -> Layout {
    let ctx = Ctx { m, base: base_size };
    let measured = measure_row(&ctx, row, base_size);
    let mut rows = Vec::new();
    place(&measured, 0., measured.asc, &mut Vec::new(), &mut rows);
    let by_path = rows.iter().enumerate().map(|(i, r)| (r.path.clone(), i)).collect();
    Layout { rows, by_path }
}

impl Layout {
    fn row_at(&self, path: &[(usize, usize)]) -> Option<&RowBox> {
        self.by_path.get(path).map(|&i| &self.rows[i])
    }

    pub fn rows(&self) -> &[RowBox] {
        &self.rows
    }

    pub fn size(&self) -> (f32, f32) {
        self.rows.first().map_or((0., 0.), |r| (r.rect.w, r.rect.h))
    }

    pub fn baseline(&self) -> f32 {
        self.rows.first().map_or(0., |r| r.baseline)
    }

    /// Filetto del cursore: largo zero, alto quanto la riga che lo contiene.
    pub fn caret(&self, c: &Cursor) -> Rect {
        let Some(r) = self.row_at(&c.path) else { return Rect::default() };
        let x = r.carets.get(c.index).or(r.carets.last()).copied().unwrap_or(r.rect.x);
        Rect { x, y: r.rect.y, w: 0., h: r.rect.h }
    }

    /// Rettangolo di una casella (il percorso vuoto è la riga radice).
    pub fn slot_rect(&self, path: &[(usize, usize)]) -> Rect {
        self.row_at(path).map_or(Rect::default(), |r| r.rect)
    }

    /// Rettangolo del nodo `index` della riga `row_path`: per una sagoma, l'intero ingombro.
    pub fn item_rect(&self, row_path: &[(usize, usize)], index: usize) -> Option<Rect> {
        self.row_at(row_path)?.items.get(index).map(|i| i.rect)
    }

    /// Posizione più vicina: la riga più profonda che contiene il punto (o la radice), poi il cursore più vicino in x.
    pub fn hit(&self, x: f32, y: f32) -> Cursor {
        let Some(root) = self.rows.first() else { return Cursor::default() };
        let row = self
            .rows
            .iter()
            .filter(|r| r.rect.contains(x, y))
            .max_by_key(|r| r.path.len())
            .unwrap_or(root);
        let index = row
            .carets
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
            .map_or(0, |(i, _)| i);
        Cursor { path: row.path.clone(), index }
    }
}
