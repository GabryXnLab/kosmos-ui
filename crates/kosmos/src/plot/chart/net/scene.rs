//! Scena di `NetGraph` (pura, senza GPUI): topologia per indici, quadtree sulle posizioni correnti, piano di disegno di un
//! fotogramma (ritaglio sulla vista, livelli di dettaglio, archi in lotti per stile) e nodo sotto il mouse.
//! I buffer del piano si riusano da un fotogramma all'altro: a regime il piano non alloca.

use super::camera::Camera;
use super::label_place::{Placer, Spec};
use super::lod::{LABEL_PX, Lod};
use super::model::STYLES;
use super::quad::QuadTree;

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub style: u8,
    pub directed: bool,
}

/// Dati fissi del grafo (cambiano solo con `set_graph`).
#[derive(Default)]
pub struct Topo {
    pub radius: Vec<f32>,
    pub links: Vec<Link>,
    /// Posto del nodo nell'ordine per peso (0 = il più pesante).
    pub rank: Vec<u32>,
    start: Vec<u32>,
    adj: Vec<u32>,
    max_radius: f32,
}

impl Topo {
    /// `weights[k]` = peso dell'arco `k` (somma sui nodi = peso del nodo).
    pub fn new(radius: Vec<f32>, links: Vec<Link>, weights: &[f32]) -> Self {
        let n = radius.len();
        let mut weight: Vec<f32> = radius.iter().map(|r| r * 0.001).collect();
        let mut start = vec![0u32; n + 1];
        for (l, w) in links.iter().zip(weights) {
            weight[l.from as usize] += w;
            weight[l.to as usize] += w;
            start[l.from as usize + 1] += 1;
            start[l.to as usize + 1] += 1;
        }
        for i in 0..n {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut adj = vec![0u32; start[n] as usize];
        for l in &links {
            adj[fill[l.from as usize] as usize] = l.to;
            fill[l.from as usize] += 1;
            adj[fill[l.to as usize] as usize] = l.from;
            fill[l.to as usize] += 1;
        }
        let mut order: Vec<u32> = (0..n as u32).collect();
        order.sort_by(|&a, &b| weight[b as usize].total_cmp(&weight[a as usize]).then(a.cmp(&b)));
        let mut rank = vec![0u32; n];
        for (r, &i) in order.iter().enumerate() {
            rank[i as usize] = r as u32;
        }
        let max_radius = radius.iter().fold(0., |m: f32, r| m.max(*r));
        Self { radius, links, rank, start, adj, max_radius }
    }

    pub fn neighbors(&self, i: usize) -> &[u32] {
        &self.adj[self.start[i] as usize..self.start[i + 1] as usize]
    }
}

/// Ruolo di un nodo nel fotogramma rispetto al nodo sotto il mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Normal,
    /// Un altro nodo è sotto il mouse e questo non è del suo vicinato.
    Dim,
    Hover,
    Neighbor,
}

#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub i: u32,
    pub at: [f32; 2],
    /// Raggio apparente in px.
    pub r: f32,
    pub role: Role,
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub a: [f32; 2],
    pub b: [f32; 2],
    /// Raggio apparente del nodo di arrivo (la punta si ferma al suo bordo).
    pub rb: f32,
    pub directed: bool,
}

/// Piano di un fotogramma. Lotti degli archi: indice `style * 2 + acceso` (acceso = tocca il nodo sotto il mouse).
#[derive(Default)]
pub struct Plan {
    pub nodes: Vec<Drawn>,
    /// Posti in `nodes` da etichettare.
    pub labels: Vec<u32>,
    pub segs: [Vec<Seg>; STYLES as usize * 2],
    /// Archi fra due passi consecutivi del cammino.
    pub path: Vec<Seg>,
    pub lod: Option<Lod>,
    pub hovering: bool,
    /// Il cammino è isolato: gli altri archi si attenuano come col mouse su un nodo.
    pub isolated: bool,
}

#[derive(Default)]
pub struct Scene {
    pub topo: Topo,
    tree: QuadTree,
    /// Per nodo: 0 niente, 1 sotto il mouse, 2 vicino.
    mark: Vec<u8>,
    hover: Option<u32>,
    stamp: Vec<u32>,
    frame: u32,
    placer: Placer,
    /// Per nodo: attenuato (fuori dal cammino isolato, non trovato dalla ricerca).
    pub faded: Vec<bool>,
    /// Per arco: collega due passi consecutivi del cammino (vuoto senza cammino).
    pub path_link: Vec<bool>,
    pub isolate: bool,
    pub plan: Plan,
}

impl Scene {
    pub fn new(topo: Topo) -> Self {
        let n = topo.radius.len();
        Self { topo, mark: vec![0; n], stamp: vec![0; n], faded: vec![false; n], ..Self::default() }
    }

    /// Da chiamare quando le posizioni cambiano (un passo di disposizione, un trascinamento).
    pub fn sync(&mut self, pos: &[[f32; 2]]) {
        let radius = &self.topo.radius;
        self.tree.build(pos, |i| radius[i]);
    }

    pub fn hovered(&self) -> Option<usize> {
        self.hover.map(|h| h as usize)
    }

    /// Cambia il nodo sotto il mouse; `true` se è cambiato.
    pub fn set_hover(&mut self, h: Option<usize>) -> bool {
        if self.hover == h.map(|h| h as u32) {
            return false;
        }
        if let Some(old) = self.hover {
            self.mark[old as usize] = 0;
            for &j in self.topo.neighbors(old as usize) {
                self.mark[j as usize] = 0;
            }
        }
        self.hover = h.map(|h| h as u32);
        if let Some(h) = h {
            for &j in self.topo.neighbors(h) {
                self.mark[j as usize] = 2;
            }
            self.mark[h] = 1;
        }
        true
    }

    /// Nodo sotto il punto `w` del mondo (`zoom` fissa la tolleranza di 3 px): il più vicino al bordo, a parità l'ultimo.
    pub fn hit(&mut self, pos: &[[f32; 2]], w: [f32; 2], zoom: f32) -> Option<usize> {
        let slack = 3. / zoom;
        let mut best: Option<(f32, usize)> = None;
        let radius = &self.topo.radius;
        self.tree.within(w, self.topo.max_radius + slack, |j| {
            let j = j as usize;
            let d = ((pos[j][0] - w[0]).powi(2) + (pos[j][1] - w[1]).powi(2)).sqrt() - radius[j];
            if d <= slack && best.is_none_or(|(b, k)| d < b || (d == b && j > k)) {
                best = Some((d, j));
            }
        });
        best.map(|(_, j)| j)
    }

    /// Prepara il fotogramma: nodi in vista con raggio apparente e ruolo, etichette, archi a lotti.
    pub(super) fn prepare(&mut self, pos: &[[f32; 2]], cam: &Camera, size: [f32; 2], spec: &Spec) -> &Plan {
        self.frame = self.frame.wrapping_add(1);
        let frame = self.frame;
        let plan = &mut self.plan;
        plan.nodes.clear();
        plan.labels.clear();
        plan.segs.iter_mut().for_each(Vec::clear);
        plan.path.clear();
        plan.hovering = self.hover.is_some();
        plan.isolated = self.isolate;
        let pad = self.topo.max_radius + 2.;
        let (lo, hi) = cam.world_rect(size);
        let (lo, hi) = ([lo[0] - pad, lo[1] - pad], [hi[0] + pad, hi[1] + pad]);
        let (stamp, mark, topo, faded) = (&mut self.stamp, &self.mark, &self.topo, &self.faded);
        let hovering = plan.hovering;
        self.tree.within_rect(lo, hi, |j| {
            let p = pos[j as usize];
            if p[0] < lo[0] || p[0] > hi[0] || p[1] < lo[1] || p[1] > hi[1] {
                return;
            }
            stamp[j as usize] = frame;
            let role = match (mark[j as usize], hovering) {
                (1, _) => Role::Hover,
                (2, _) => Role::Neighbor,
                (_, true) => Role::Dim,
                _ if faded[j as usize] => Role::Dim,
                _ => Role::Normal,
            };
            plan.nodes.push(Drawn { i: j, at: cam.to_screen(size, p), r: topo.radius[j as usize] * cam.zoom, role });
        });
        let lod = Lod::for_view(cam.zoom, plan.nodes.len());
        plan.lod = Some(lod);
        let hub_cut = (topo.rank.len() as f32 * 0.4) as u32;
        let hover = self.hover;
        let rank = &topo.rank;
        self.placer.place(&plan.nodes, rank, spec, |d| d.r >= LABEL_PX || (rank[d.i as usize] as usize) < lod.label_budget, &mut plan.labels);
        let path_link = &self.path_link;
        for (k, l) in topo.links.iter().enumerate() {
            let (a, b) = (l.from as usize, l.to as usize);
            if stamp[a] != frame && stamp[b] != frame {
                continue;
            }
            let lit = hover.is_some_and(|h| h == l.from || h == l.to);
            if lod.hubs_only && !lit && topo.rank[a] > hub_cut && topo.rank[b] > hub_cut {
                continue;
            }
            let seg = Seg { a: cam.to_screen(size, pos[a]), b: cam.to_screen(size, pos[b]), rb: topo.radius[b] * cam.zoom, directed: l.directed };
            if path_link.get(k).copied().unwrap_or(false) {
                plan.path.push(seg);
            } else {
                plan.segs[l.style as usize * 2 + lit as usize].push(seg);
            }
        }
        &self.plan
    }
}
