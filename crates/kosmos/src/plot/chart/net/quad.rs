//! Quadtree di Barnes-Hut in un'arena: i corpi si ordinano per codice di Morton, ogni cella è un intervallo
//! contiguo dell'ordine e le foglie tengono fino a `LEAF` corpi. Tutti i `Vec` si riusano fra i passi: dopo il primo
//! passo nessuna allocazione. Le celle hanno il riquadro stretto dei loro corpi (criterio di apertura e ricerca dei
//! vicini esatti, senza margini di arrotondamento).

/// Corpi al più in una foglia (oltre si divide, salvo all'ultimo livello del codice di Morton).
const LEAF: u32 = 8;
const LEVELS: u32 = 16;

#[derive(Clone, Copy)]
struct Cell {
    lo: [f32; 2],
    hi: [f32; 2],
    com: [f32; 2],
    mass: f32,
    /// Primo dei quattro figli contigui; 0 = foglia (la radice non è mai figlia).
    child: u32,
    start: u32,
    end: u32,
    level: u32,
}

#[derive(Default)]
pub(crate) struct QuadTree {
    cells: Vec<Cell>,
    /// `(codice di Morton, indice del corpo)`, ordinati: l'ordine è totale, quindi deterministico.
    keys: Vec<(u32, u32)>,
    /// Posizione e raggio dei corpi nell'ordine di `keys`, contigui per foglia.
    bpos: Vec<[f32; 2]>,
    brad: Vec<f32>,
    stack: Vec<u32>,
}

/// Costanti di una discesa: repulsione di Barnes-Hut e collisione.
pub(crate) struct Probe {
    pub(crate) theta: f32,
    pub(crate) repulsion: f32,
    pub(crate) collide: f32,
    pub(crate) gap: f32,
    /// Raggio massimo dei corpi: oltre `r_i + max_radius + gap` una cella non può toccare il corpo.
    pub(crate) max_radius: f32,
}

fn spread(v: u32) -> u32 {
    let mut x = v & 0xffff;
    x = (x | (x << 8)) & 0x00ff_00ff;
    x = (x | (x << 4)) & 0x0f0f_0f0f;
    x = (x | (x << 2)) & 0x3333_3333;
    (x | (x << 1)) & 0x5555_5555
}

impl QuadTree {
    /// Ricostruisce l'albero sulle posizioni date; `radius(i)` = raggio del corpo `i` (per la collisione).
    pub(crate) fn build(&mut self, pos: &[[f32; 2]], radius: impl Fn(usize) -> f32) {
        self.cells.clear();
        self.keys.clear();
        self.bpos.clear();
        self.brad.clear();
        let n = pos.len();
        if n == 0 {
            return;
        }
        let (mut lo, mut hi) = (pos[0], pos[0]);
        for p in pos {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
        let scale = 65_535. / (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-3);
        for (i, p) in pos.iter().enumerate() {
            let qx = ((p[0] - lo[0]) * scale) as u32;
            let qy = ((p[1] - lo[1]) * scale) as u32;
            self.keys.push((spread(qx) | (spread(qy) << 1), i as u32));
        }
        self.keys.sort_unstable();
        for &(_, i) in &self.keys {
            self.bpos.push(pos[i as usize]);
            self.brad.push(radius(i as usize));
        }
        let empty = Cell { lo: [0.; 2], hi: [0.; 2], com: [0.; 2], mass: 0., child: 0, start: 0, end: n as u32, level: 0 };
        self.cells.push(empty);
        let mut c = 0;
        while c < self.cells.len() {
            let cell = self.cells[c];
            if cell.end - cell.start > LEAF && cell.level < LEVELS {
                // Dentro la cella i bit più alti coincidono: l'ordine dei codici è l'ordine dei quadranti a questo livello.
                let shift = 2 * (LEVELS - 1 - cell.level);
                let range = &self.keys[cell.start as usize..cell.end as usize];
                let first = self.cells.len() as u32;
                self.cells[c].child = first;
                let mut s = cell.start;
                for q in 0..4u32 {
                    let e = if q == 3 { cell.end } else { cell.start + range.partition_point(|k| (k.0 >> shift) & 3 <= q) as u32 };
                    self.cells.push(Cell { start: s, end: e, level: cell.level + 1, ..empty });
                    s = e;
                }
            }
            c += 1;
        }
        // Dal fondo: le foglie dai loro corpi, le celle interne dai figli (che hanno indici maggiori).
        for c in (0..self.cells.len()).rev() {
            let cell = self.cells[c];
            let (mut lo, mut hi, mut s, mut m) = ([f32::MAX; 2], [f32::MIN; 2], [0f32; 2], 0f32);
            if cell.child == 0 {
                for p in &self.bpos[cell.start as usize..cell.end as usize] {
                    lo = [lo[0].min(p[0]), lo[1].min(p[1])];
                    hi = [hi[0].max(p[0]), hi[1].max(p[1])];
                    s = [s[0] + p[0], s[1] + p[1]];
                    m += 1.;
                }
            } else {
                for k in cell.child..cell.child + 4 {
                    let ch = self.cells[k as usize];
                    if ch.mass > 0. {
                        lo = [lo[0].min(ch.lo[0]), lo[1].min(ch.lo[1])];
                        hi = [hi[0].max(ch.hi[0]), hi[1].max(ch.hi[1])];
                        s = [s[0] + ch.com[0] * ch.mass, s[1] + ch.com[1] * ch.mass];
                        m += ch.mass;
                    }
                }
            }
            let out = &mut self.cells[c];
            (out.lo, out.hi, out.mass) = (lo, hi, m);
            if m > 0. {
                out.com = [s[0] / m, s[1] / m];
            }
        }
    }

    /// Corpi nell'ordine di Morton: iterare in quest'ordine tiene in cache le celle visitate da corpi vicini.
    pub(crate) fn order(&self, k: usize) -> usize {
        self.keys[k].1 as usize
    }

    /// Repulsione (`repulsion / d`, Fruchterman-Reingold; una cella lontana conta come un corpo nel baricentro se
    /// lato / distanza < `theta`) più collisione sul raggio, in una sola discesa: una cella che può toccare il corpo si
    /// apre sempre, così la collisione resta esatta.
    pub(crate) fn forces(&mut self, i: u32, p: [f32; 2], r: f32, pr: &Probe) -> [f32; 2] {
        let mut f = [0f32; 2];
        if self.cells.is_empty() {
            return f;
        }
        let t2 = pr.theta * pr.theta;
        let reach = r + pr.max_radius + pr.gap;
        self.stack.clear();
        self.stack.push(0);
        while let Some(c) = self.stack.pop() {
            let cell = self.cells[c as usize];
            if cell.mass == 0. {
                continue;
            }
            if cell.child == 0 {
                for k in cell.start as usize..cell.end as usize {
                    if self.keys[k].1 == i {
                        continue;
                    }
                    let q = self.bpos[k];
                    let (dx, dy) = (p[0] - q[0], p[1] - q[1]);
                    let d2 = dx * dx + dy * dy;
                    if d2 < 1e-4 {
                        push_apart(&mut f, p, q, 1., pr.repulsion, i);
                        continue;
                    }
                    let mut s = pr.repulsion / d2;
                    let touch = r + self.brad[k] + pr.gap;
                    if d2 < touch * touch {
                        let d = d2.sqrt();
                        s += (touch - d) / d * pr.collide;
                    }
                    f[0] += dx * s;
                    f[1] += dy * s;
                }
                continue;
            }
            let (dx, dy) = (p[0] - cell.com[0], p[1] - cell.com[1]);
            let side = (cell.hi[0] - cell.lo[0]).max(cell.hi[1] - cell.lo[1]);
            if side * side < t2 * (dx * dx + dy * dy) && box_dist2(&cell, p) > reach * reach {
                push_apart(&mut f, p, cell.com, cell.mass, pr.repulsion, i);
            } else {
                self.stack.extend(cell.child..cell.child + 4);
            }
        }
        f
    }

    /// Chiama `visit(j)` per ogni corpo nel quadrato di semilato `r` attorno a `p` (sovrapposizioni; in V-33 ritaglio e
    /// nodo sotto il mouse).
    pub(crate) fn within(&mut self, p: [f32; 2], r: f32, visit: impl FnMut(u32)) {
        self.within_rect([p[0] - r, p[1] - r], [p[0] + r, p[1] + r], visit);
    }

    /// Come `within` su un rettangolo `[lo, hi]` (ritaglio sulla vista).
    pub(crate) fn within_rect(&mut self, lo: [f32; 2], hi: [f32; 2], mut visit: impl FnMut(u32)) {
        if self.cells.is_empty() {
            return;
        }
        self.stack.clear();
        self.stack.push(0);
        while let Some(c) = self.stack.pop() {
            let cell = self.cells[c as usize];
            if cell.mass == 0. || hi[0] < cell.lo[0] || lo[0] > cell.hi[0] || hi[1] < cell.lo[1] || lo[1] > cell.hi[1] {
                continue;
            }
            if cell.child == 0 {
                for k in cell.start..cell.end {
                    visit(self.keys[k as usize].1);
                }
            } else {
                self.stack.extend(cell.child..cell.child + 4);
            }
        }
    }
}

fn box_dist2(c: &Cell, p: [f32; 2]) -> f32 {
    let dx = (c.lo[0] - p[0]).max(p[0] - c.hi[0]).max(0.);
    let dy = (c.lo[1] - p[1]).max(p[1] - c.hi[1]).max(0.);
    dx * dx + dy * dy
}

/// Aggiunge a `f` la spinta di una massa `m` in `q` su `p`. Corpi coincidenti: direzione dal `salt` (l'indice del corpo
/// spinto, così due coincidenti vanno in direzioni diverse; mai NaN).
fn push_apart(f: &mut [f32; 2], p: [f32; 2], q: [f32; 2], m: f32, strength: f32, salt: u32) {
    let (mut dx, mut dy) = (p[0] - q[0], p[1] - q[1]);
    let mut d2 = dx * dx + dy * dy;
    if d2 < 1e-4 {
        let a = salt as f32 * super::layout::GOLDEN_ANGLE;
        (dx, dy) = (a.cos() * 0.01, a.sin() * 0.01);
        d2 = 1e-4;
    }
    // strength / d lungo il versore = strength * (dx, dy) / d².
    let k = strength * m / d2;
    f[0] += dx * k;
    f[1] += dy * k;
}
