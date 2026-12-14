//! Disposizione a forze stabile di `NetGraph` (geometria pura, nessun GPUI, nessun numero casuale).
//!
//! Forze: repulsione di Barnes-Hut (`quad.rs`), molle sugli archi, gravità verso il centro del gruppo, collisione sul
//! raggio e molla d'ancora verso la posizione salvata dei nodi già esistenti (conserva la mappa mentale). Ordine
//! d'iterazione fisso e `f32`: stesso ingresso, stesse posizioni bit per bit. Dopo la prima chiamata un passo non
//! alloca (buffer e arena del quadtree riusati).

use super::quad::{Probe, QuadTree};
use super::seed::{group_center, seed};

/// Angolo aureo (rad): direzioni ben distribuite senza numeri casuali.
pub const GOLDEN_ANGLE: f32 = 2.399_963_2;

/// Un nodo per la geometria. `key` = `id_hash(id)`; `pos` = posizione salvata (diventa l'ancora del nodo); `pinned` =
/// fermo (trascinato o fissato dall'utente: non si muove mai).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeSpec {
    pub key: u64,
    pub radius: f32,
    pub group: u32,
    pub pos: Option<[f32; 2]>,
    pub pinned: bool,
}

/// Un arco per la geometria: indici dei nodi, lunghezza a riposo (per stile e peso, la sceglie la vista) e rigidità.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeSpec {
    pub from: u32,
    pub to: u32,
    pub rest: f32,
    pub strength: f32,
}

/// Costanti delle forze e del raffreddamento; i default sono quelli misurati in `docs/MISURE.md` §NetGraph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    /// Soglia di Barnes-Hut (lato della cella / distanza).
    pub theta: f32,
    /// Repulsione: `repulsion / d` fra due nodi.
    pub repulsion: f32,
    /// Gravità verso il centro del gruppo, per px di distanza.
    pub gravity: f32,
    /// Molla d'ancora verso la posizione salvata, per px.
    pub anchor: f32,
    /// Spinta di collisione per px di sovrapposizione; `gap` = respiro minimo fra due bordi.
    pub collide: f32,
    pub gap: f32,
    /// Smorzamento della velocità a ogni passo.
    pub damping: f32,
    /// Passi e spostamento massimo per passo: a freddo (lineare da `cold_temp` a `min_temp`) e incrementale.
    pub cold_steps: u32,
    pub cold_temp: f32,
    pub incremental_steps: u32,
    pub incremental_temp: f32,
    pub min_temp: f32,
    /// Arresto quando lo spostamento quadratico medio di un passo scende sotto questa soglia (px²).
    pub rest_energy: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            theta: 0.9,
            repulsion: 150.,
            gravity: 0.04,
            anchor: 0.3,
            collide: 0.5,
            gap: 2.,
            damping: 0.6,
            cold_steps: 300,
            cold_temp: 40.,
            incremental_steps: 30,
            incremental_temp: 4.,
            min_temp: 0.3,
            rest_energy: 1e-3,
        }
    }
}

/// Stato della disposizione: si crea una volta per insieme di nodi e archi, poi `settle` (o `step` per fotogrammi
/// intermedi fuori dal thread dell'interfaccia).
pub struct ForceLayout {
    nodes: Vec<NodeSpec>,
    edges: Vec<EdgeSpec>,
    params: Params,
    pos: Vec<[f32; 2]>,
    vel: Vec<[f32; 2]>,
    force: Vec<[f32; 2]>,
    centers: Vec<[f32; 2]>,
    tree: QuadTree,
    near: Vec<u32>,
    max_radius: f32,
    incremental: bool,
    steps_done: u32,
    rested: bool,
}

impl ForceLayout {
    /// Partenza deterministica (`seed.rs`). Se almeno un nodo ha `pos` la disposizione è incrementale.
    pub fn new(nodes: &[NodeSpec], edges: &[EdgeSpec]) -> Self {
        Self::with_params(nodes, edges, Params::default())
    }

    pub fn with_params(nodes: &[NodeSpec], edges: &[EdgeSpec], params: Params) -> Self {
        let n = nodes.len();
        let edges: Vec<EdgeSpec> = edges
            .iter()
            .copied()
            .filter(|e| e.from != e.to && (e.from as usize) < n && (e.to as usize) < n)
            .collect();
        // Adiacenza compatta (CSR), solo per la partenza.
        let mut start = vec![0u32; n + 1];
        for e in &edges {
            start[e.from as usize + 1] += 1;
            start[e.to as usize + 1] += 1;
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut adj = vec![0u32; start[n] as usize];
        for e in &edges {
            adj[fill[e.from as usize] as usize] = e.to;
            fill[e.from as usize] += 1;
            adj[fill[e.to as usize] as usize] = e.from;
            fill[e.to as usize] += 1;
        }
        let pos = seed(nodes, &start, &adj);
        Self {
            centers: nodes.iter().map(|n| group_center(n.group)).collect(),
            max_radius: nodes.iter().fold(0., |m, n| m.max(n.radius)),
            incremental: nodes.iter().any(|n| n.pos.is_some()),
            nodes: nodes.to_vec(),
            edges,
            params,
            vel: vec![[0.; 2]; n],
            force: vec![[0.; 2]; n],
            pos,
            tree: QuadTree::default(),
            near: Vec::new(),
            steps_done: 0,
            rested: false,
        }
    }

    pub fn positions(&self) -> &[[f32; 2]] {
        &self.pos
    }

    pub fn is_incremental(&self) -> bool {
        self.incremental
    }

    /// Passi massimi del modo corrente (a freddo o incrementale).
    pub fn max_steps(&self) -> u32 {
        if self.incremental { self.params.incremental_steps } else { self.params.cold_steps }
    }

    /// Fissa il nodo `i` in `p` (trascinamento): tutti gli altri prendono come ancora la posizione attuale e la
    /// disposizione diventa incrementale, così i vicini si assestano in pochi passi senza rimescolare la mappa.
    pub fn pin(&mut self, i: usize, p: [f32; 2]) {
        for (n, q) in self.nodes.iter_mut().zip(&self.pos) {
            n.pos = Some(*q);
        }
        self.nodes[i].pos = Some(p);
        self.nodes[i].pinned = true;
        self.pos[i] = p;
        self.vel.iter_mut().for_each(|v| *v = [0.; 2]);
        self.incremental = true;
        self.steps_done = 0;
        self.rested = false;
    }

    /// Un passo; restituisce lo spostamento quadratico medio (energia), 0 se non c'è nulla da muovere.
    pub fn step(&mut self) -> f32 {
        let n = self.pos.len();
        if n == 0 {
            return 0.;
        }
        let p = self.params;
        let nodes = &self.nodes;
        self.tree.build(&self.pos, |i| nodes[i].radius);
        let probe = Probe { theta: p.theta, repulsion: p.repulsion, collide: p.collide, gap: p.gap, max_radius: self.max_radius };
        for k in 0..n {
            let i = self.tree.order(k);
            let node = self.nodes[i];
            if node.pinned {
                self.force[i] = [0.; 2];
                continue;
            }
            let pi = self.pos[i];
            let mut f = self.tree.forces(i as u32, pi, node.radius, &probe);
            let c = self.centers[i];
            f[0] += (c[0] - pi[0]) * p.gravity;
            f[1] += (c[1] - pi[1]) * p.gravity;
            if let Some(a) = node.pos {
                f[0] += (a[0] - pi[0]) * p.anchor;
                f[1] += (a[1] - pi[1]) * p.anchor;
            }
            self.force[i] = f;
        }
        for e in &self.edges {
            let (a, b) = (e.from as usize, e.to as usize);
            let (dx, dy) = (self.pos[b][0] - self.pos[a][0], self.pos[b][1] - self.pos[a][1]);
            let d = (dx * dx + dy * dy).sqrt().max(1e-3);
            let k = e.strength * (d - e.rest) / d;
            self.force[a][0] += dx * k;
            self.force[a][1] += dy * k;
            self.force[b][0] -= dx * k;
            self.force[b][1] -= dy * k;
        }
        let temp = self.temperature();
        let mut energy = 0f32;
        for i in 0..n {
            if self.nodes[i].pinned {
                continue;
            }
            let f = self.force[i];
            let v = &mut self.vel[i];
            v[0] = (v[0] + f[0]) * p.damping;
            v[1] = (v[1] + f[1]) * p.damping;
            let len = (v[0] * v[0] + v[1] * v[1]).sqrt();
            if len > temp {
                v[0] *= temp / len;
                v[1] *= temp / len;
            }
            self.pos[i][0] += v[0];
            self.pos[i][1] += v[1];
            energy += v[0] * v[0] + v[1] * v[1];
        }
        self.steps_done += 1;
        energy / n as f32
    }

    fn temperature(&self) -> f32 {
        let p = &self.params;
        if self.incremental {
            return p.incremental_temp;
        }
        let t = (self.steps_done as f32 / p.cold_steps.max(1) as f32).min(1.);
        p.cold_temp + (p.min_temp - p.cold_temp) * t
    }

    /// Al più `budget` passi (la vista li spende fotogramma per fotogramma, senza bloccare l'interfaccia): alla soglia
    /// d'energia o al massimo del modo chiude con `resolve_overlaps`. `true` quando la disposizione è a riposo.
    pub fn advance(&mut self, budget: u32) -> bool {
        if self.rested {
            return true;
        }
        let max = self.max_steps();
        for _ in 0..budget {
            if self.steps_done >= max {
                break;
            }
            if self.step() < self.params.rest_energy {
                self.steps_done = max;
            }
        }
        if self.pos.is_empty() || self.steps_done >= max {
            self.resolve_overlaps();
            self.rested = true;
        }
        self.rested
    }

    /// Passi fino alla soglia d'energia o al massimo del modo, poi `resolve_overlaps`. Restituisce i passi fatti.
    pub fn settle(&mut self) -> u32 {
        let max = self.max_steps();
        let mut done = 0;
        while done < max {
            done += 1;
            if self.step() < self.params.rest_energy {
                break;
            }
        }
        self.resolve_overlaps();
        done
    }

    /// Separa le coppie sovrapposte (bordi più vicini di `gap`) spostandole lungo la congiungente; un fissato non si
    /// muove e lo spostamento va tutto all'altro. Restituisce `true` se a fine giri non resta alcuna sovrapposizione.
    pub fn resolve_overlaps(&mut self) -> bool {
        const SWEEPS: u32 = 64;
        let n = self.pos.len();
        let gap = self.params.gap;
        for _ in 0..SWEEPS {
            let nodes = &self.nodes;
            self.tree.build(&self.pos, |i| nodes[i].radius);
            let mut clean = true;
            for i in 0..n {
                let r = self.nodes[i].radius + self.max_radius + gap;
                let near = &mut self.near;
                near.clear();
                self.tree.within(self.pos[i], r, |j| near.push(j));
                for k in 0..self.near.len() {
                    let j = self.near[k] as usize;
                    if j <= i {
                        continue;
                    }
                    let (a, b) = (self.nodes[i], self.nodes[j]);
                    if a.pinned && b.pinned {
                        continue;
                    }
                    let (pi, pj) = (self.pos[i], self.pos[j]);
                    let (mut dx, mut dy) = (pj[0] - pi[0], pj[1] - pi[1]);
                    let mut d = (dx * dx + dy * dy).sqrt();
                    let want = a.radius + b.radius + gap;
                    // Tolleranza di un quarto del respiro: senza, l'arrotondamento lascerebbe «sovrapposte» le coppie
                    // appena separate e i giri non finirebbero mai.
                    if d >= want - gap * 0.25 {
                        continue;
                    }
                    clean = false;
                    if d < 1e-6 {
                        let t = (i + j) as f32 * GOLDEN_ANGLE;
                        (dx, dy, d) = (t.cos(), t.sin(), 1.);
                    }
                    let o = (want - d) / d;
                    let (si, sj) = match (a.pinned, b.pinned) {
                        (true, _) => (0., 1.),
                        (_, true) => (1., 0.),
                        _ => (0.5, 0.5),
                    };
                    self.pos[i][0] -= dx * o * si;
                    self.pos[i][1] -= dy * o * si;
                    self.pos[j][0] += dx * o * sj;
                    self.pos[j][1] += dy * o * sj;
                }
            }
            if clean {
                return true;
            }
        }
        false
    }
}
