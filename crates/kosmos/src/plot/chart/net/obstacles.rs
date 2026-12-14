//! Dischi dei nodi di un fotogramma in una griglia di celle (pura, buffer riusati): serve a chiedere «quest'etichetta
//! copre il disco di qualche nodo?» guardando le sole celle toccate, non tutti i nodi in vista. Un nodo disegnato come
//! puntino (`DOT_PX`) non è un ostacolo.

use super::lod::DOT_PX;
use super::scene::Drawn;

/// Lato minimo di una cella (px) e massimo di celle per asse.
const CELL: f32 = 64.;
const MAX_SIDE: f32 = 64.;

#[derive(Default)]
pub struct Discs {
    lo: [f32; 2],
    cell: f32,
    cols: usize,
    rows: usize,
    start: Vec<u32>,
    cursor: Vec<u32>,
    items: Vec<u32>,
}

impl Discs {
    fn range(&self, lo: f32, hi: f32, o: f32, n: usize) -> (usize, usize) {
        let c = |v: f32| (((v - o) / self.cell).floor().max(0.) as usize).min(n - 1);
        (c(lo), c(hi))
    }

    pub fn build(&mut self, nodes: &[Drawn]) {
        self.cols = 0;
        self.rows = 0;
        if !nodes.iter().any(|d| d.r >= DOT_PX) {
            return;
        }
        let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        for d in nodes.iter().filter(|d| d.r >= DOT_PX) {
            for a in 0..2 {
                lo[a] = lo[a].min(d.at[a] - d.r);
                hi[a] = hi[a].max(d.at[a] + d.r);
            }
        }
        self.lo = lo;
        self.cell = CELL.max((hi[0] - lo[0]) / MAX_SIDE).max((hi[1] - lo[1]) / MAX_SIDE);
        self.cols = ((hi[0] - lo[0]) / self.cell) as usize + 1;
        self.rows = ((hi[1] - lo[1]) / self.cell) as usize + 1;
        self.start.clear();
        self.start.resize(self.cols * self.rows + 1, 0);
        for d in nodes.iter().filter(|d| d.r >= DOT_PX) {
            let ((c0, c1), (r0, r1)) = (self.range(d.at[0] - d.r, d.at[0] + d.r, lo[0], self.cols), self.range(d.at[1] - d.r, d.at[1] + d.r, lo[1], self.rows));
            for r in r0..=r1 {
                for c in c0..=c1 {
                    self.start[r * self.cols + c + 1] += 1;
                }
            }
        }
        for k in 0..self.cols * self.rows {
            self.start[k + 1] += self.start[k];
        }
        self.cursor.clear();
        self.cursor.extend_from_slice(&self.start);
        self.items.clear();
        self.items.resize(self.start[self.cols * self.rows] as usize, 0);
        for (k, d) in nodes.iter().enumerate().filter(|(_, d)| d.r >= DOT_PX) {
            let ((c0, c1), (r0, r1)) = (self.range(d.at[0] - d.r, d.at[0] + d.r, lo[0], self.cols), self.range(d.at[1] - d.r, d.at[1] + d.r, lo[1], self.rows));
            for r in r0..=r1 {
                for c in c0..=c1 {
                    let slot = &mut self.cursor[r * self.cols + c];
                    self.items[*slot as usize] = k as u32;
                    *slot += 1;
                }
            }
        }
    }

    /// Il rettangolo `[x0, y0, x1, y1]` copre il disco di un nodo diverso da `skip` (posto in `nodes`)?
    pub fn hits(&self, nodes: &[Drawn], skip: u32, b: &[f32; 4]) -> bool {
        if self.cols == 0 || b[2] < self.lo[0] || b[3] < self.lo[1] {
            return false;
        }
        let ((c0, c1), (r0, r1)) = (self.range(b[0], b[2], self.lo[0], self.cols), self.range(b[1], b[3], self.lo[1], self.rows));
        for r in r0..=r1 {
            for c in c0..=c1 {
                let k = r * self.cols + c;
                let items = &self.items[self.start[k] as usize..self.start[k + 1] as usize];
                if items.iter().any(|&j| j != skip && disc_hits(&nodes[j as usize], b)) {
                    return true;
                }
            }
        }
        false
    }
}

pub(super) fn disc_hits(d: &Drawn, b: &[f32; 4]) -> bool {
    let (dx, dy) = (d.at[0] - d.at[0].clamp(b[0], b[2]), d.at[1] - d.at[1].clamp(b[1], b[3]));
    dx * dx + dy * dy < d.r * d.r
}
