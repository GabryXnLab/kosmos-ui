//! Geometrie dei modi di `NetGraph` (pure e deterministiche, nessun numero casuale): `radial` (anelli per distanza dal
//! fuoco), `layered` (livelli di `graph_geom::layout`) e `timeline` (x = data, y a corsie). Ognuna dà le posizioni
//! d'arrivo; il passaggio da un modo all'altro lo anima `state.rs`.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::f32::consts::TAU;

use super::layout::GOLDEN_ANGLE;
use crate::plot::chart::graph_geom;

/// Distanza minima fra due anelli del modo radiale (px del mondo).
pub const RING_GAP: f32 = 120.;
/// Distanza fra i livelli e fra i posti di un livello (modo a livelli).
const COL_GAP: f32 = 170.;
const ROW_GAP: f32 = 46.;
/// Larghezza dell'asse del tempo e margine fra due nodi della stessa corsia.
const TIME_WIDTH: f32 = 1600.;
const LANE_PAD: f32 = 3.;

/// Ciò che le geometrie sanno del grafo: un indice per nodo.
pub struct Geo<'a> {
    /// Hash stabile dell'id (`seed::id_hash`): l'ordine dei fratelli e l'angolo di base vengono da qui.
    pub keys: &'a [u64],
    pub radius: &'a [f32],
    pub dates: &'a [Option<f32>],
    pub links: &'a [(u32, u32)],
    /// Livello e gruppo di ogni nodo (modo `Tiers`).
    pub levels: &'a [Option<u32>],
    pub groups: &'a [u32],
}

/// Esito del modo radiale: posizioni, raggi degli anelli (l'anello `k` è a distanza `k + 1`) e centro.
pub struct Radial {
    pub pos: Vec<[f32; 2]>,
    pub rings: Vec<f32>,
}

fn adjacency(n: usize, links: &[(u32, u32)]) -> (Vec<u32>, Vec<u32>) {
    let mut start = vec![0u32; n + 1];
    for &(a, b) in links {
        start[a as usize + 1] += 1;
        start[b as usize + 1] += 1;
    }
    for i in 0..n {
        start[i + 1] += start[i];
    }
    let mut fill = start.clone();
    let mut adj = vec![0u32; start[n] as usize];
    for &(a, b) in links {
        adj[fill[a as usize] as usize] = b;
        fill[a as usize] += 1;
        adj[fill[b as usize] as usize] = a;
        fill[b as usize] += 1;
    }
    (start, adj)
}

fn base_angle(key: u64) -> f32 {
    ((key % 4096) as f32 * GOLDEN_ANGLE).rem_euclid(TAU)
}

/// Anelli per distanza dal fuoco. Ogni nodo ha un settore d'angolo: quello del fuoco è l'intero cerchio, a partire da un
/// angolo di base dall'hash del suo id; i figli (nell'ordine dell'hash) si dividono in parti uguali il settore del
/// genitore e stanno al centro del proprio. Un settore non dipende dai livelli più profondi: aggiungere un anello non
/// ruota quelli che ci sono, e su un albero nessun arco ne incrocia un altro. I nodi non raggiungibili vanno su un anello
/// in più, a passo uguale.
pub fn radial(g: &Geo, focus: usize) -> Radial {
    let n = g.keys.len();
    let mut out = Radial { pos: vec![[0.; 2]; n], rings: Vec::new() };
    if n == 0 {
        return out;
    }
    let (start, adj) = adjacency(n, g.links);
    let mut depth = vec![u32::MAX; n];
    let mut kids: Vec<Vec<u32>> = vec![Vec::new(); n];
    let mut queue = vec![focus as u32];
    depth[focus] = 0;
    let mut head = 0;
    while head < queue.len() {
        let v = queue[head] as usize;
        head += 1;
        for &w in &adj[start[v] as usize..start[v + 1] as usize] {
            if depth[w as usize] == u32::MAX {
                depth[w as usize] = depth[v] + 1;
                kids[v].push(w);
                queue.push(w);
            }
        }
    }
    let max_depth = depth.iter().filter(|d| **d != u32::MAX).max().copied().unwrap_or(0);
    let lost: Vec<u32> = {
        let mut l: Vec<u32> = (0..n as u32).filter(|&i| depth[i as usize] == u32::MAX).collect();
        l.sort_by_key(|&i| (g.keys[i as usize], i));
        l
    };
    let rings_n = max_depth as usize + usize::from(!lost.is_empty());
    let mut per_ring = vec![0usize; rings_n + 1];
    for &d in depth.iter().filter(|d| **d != u32::MAX) {
        per_ring[d as usize] += 1;
    }
    if !lost.is_empty() {
        per_ring[rings_n] = lost.len();
    }
    let arc = 2. * g.radius.iter().fold(0f32, |m, r| m.max(*r)) + 8.;
    let mut r = vec![0f32; rings_n + 1];
    for d in 1..=rings_n {
        r[d] = (r[d - 1] + RING_GAP).max(per_ring[d] as f32 * arc / TAU);
    }
    let polar = |d: usize, a: f32| [r[d] * a.cos(), r[d] * a.sin()];
    let base = base_angle(g.keys[focus]);
    let mut stack = vec![(focus as u32, base, base + TAU)];
    while let Some((v, a0, a1)) = stack.pop() {
        let v = v as usize;
        out.pos[v] = if v == focus { [0., 0.] } else { polar(depth[v] as usize, (a0 + a1) / 2.) };
        kids[v].sort_by_key(|&w| (g.keys[w as usize], w));
        let m = kids[v].len() as f32;
        for (k, &w) in kids[v].iter().enumerate() {
            let (s0, s1) = (a0 + (a1 - a0) * k as f32 / m, a0 + (a1 - a0) * (k as f32 + 1.) / m);
            stack.push((w, s0, s1));
        }
    }
    for (k, &i) in lost.iter().enumerate() {
        out.pos[i as usize] = polar(rings_n, base + TAU * (k as f32 + 0.5) / lost.len() as f32);
    }
    out.rings = r[1..].to_vec();
    out
}

/// Livelli: x = livello di `graph_geom::layout` (gli archi vanno da sinistra a destra), y = posto nel livello, centrato.
pub fn layered(g: &Geo) -> Vec<[f32; 2]> {
    let n = g.keys.len();
    let edges: Vec<(usize, usize)> = g.links.iter().map(|&(a, b)| (a as usize, b as usize)).collect();
    let l = graph_geom::layout(n, &edges);
    (0..n).map(|i| [l.rank[i] as f32 * COL_GAP, (l.slot[i] as f32 - (l.per_rank[l.rank[i]] as f32 - 1.) / 2.) * ROW_GAP]).collect()
}

/// Tempo: x proporzionale alla data (chi non ne ha prende la media dei vicini datati, altrimenti la più antica), y a
/// corsie: ogni nodo va nella prima corsia libera (0, +1, −1, +2, …) in cui il nodo precedente è già finito.
pub fn timeline(g: &Geo) -> Vec<[f32; 2]> {
    let n = g.keys.len();
    let dated = || g.dates.iter().flatten().copied();
    let lo = dated().fold(f32::INFINITY, f32::min);
    let hi = dated().fold(f32::NEG_INFINITY, f32::max);
    let (lo, span) = if lo.is_finite() { (lo, (hi - lo).max(f32::EPSILON)) } else { (0., 1.) };
    let (start, adj) = adjacency(n, g.links);
    let x: Vec<f32> = (0..n)
        .map(|i| {
            let d = g.dates[i].or_else(|| {
                let (sum, k) = adj[start[i] as usize..start[i + 1] as usize].iter().filter_map(|&w| g.dates[w as usize]).fold((0., 0u32), |(s, k), d| (s + d, k + 1));
                (k > 0).then(|| sum / k as f32)
            });
            (d.unwrap_or(lo) - lo) / span * TIME_WIDTH
        })
        .collect();
    let mut order: Vec<u32> = (0..n as u32).collect();
    order.sort_by_key(|&i| (x[i as usize].to_bits(), g.keys[i as usize], i));
    let lane_gap = 2. * g.radius.iter().fold(0f32, |m, r| m.max(*r)) + 2. * LANE_PAD;
    let (mut busy, mut free, mut next) = (BinaryHeap::new(), BinaryHeap::new(), 0u32);
    let mut pos = vec![[0.; 2]; n];
    for &i in &order {
        let i = i as usize;
        let left = x[i] - g.radius[i] - LANE_PAD;
        while let Some(&Reverse((end, k))) = busy.peek() {
            if f32::from_bits(end) > left {
                break;
            }
            busy.pop();
            free.push(Reverse(k));
        }
        let k = free.pop().map_or_else(
            || {
                next += 1;
                next - 1
            },
            |Reverse(k)| k,
        );
        busy.push(Reverse(((x[i] + g.radius[i] + LANE_PAD).to_bits(), k)));
        let side = if k % 2 == 1 { 1. } else { -1. };
        pos[i] = [x[i], side * k.div_ceil(2) as f32 * lane_gap];
    }
    pos
}
