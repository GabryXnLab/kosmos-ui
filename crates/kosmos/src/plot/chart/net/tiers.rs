//! Modo `Tiers` di `NetGraph` (geometria pura): livelli dall'alto verso il basso (y = livello del nodo) e una corsia
//! verticale per gruppo, affiancate da sinistra a destra. Dentro una corsia i nodi di un livello si dispongono in riga,
//! ordinati come i posti di `graph_geom::layout` (pochi incroci) e centrati.

use super::modes::Geo;
use crate::plot::chart::graph_geom;

/// Distanza fra due livelli, fra due nodi della stessa riga e fra due corsie (px del mondo).
pub const TIER_GAP: f32 = 120.;
const SLOT_GAP: f32 = 124.;
const LANE_GAP: f32 = 72.;

pub struct Tiers {
    pub pos: Vec<[f32; 2]>,
    /// `(livello, y)` di ogni livello presente, dall'alto.
    pub bands: Vec<(u32, f32)>,
}

pub fn tiers(g: &Geo) -> Tiers {
    let n = g.keys.len();
    let edges: Vec<(usize, usize)> = g.links.iter().map(|&(a, b)| (a as usize, b as usize)).collect();
    let l = graph_geom::layout(n, &edges);
    let level: Vec<u32> = (0..n).map(|i| g.levels[i].unwrap_or(l.rank[i] as u32)).collect();
    let mut lanes: Vec<u32> = g.groups.to_vec();
    lanes.sort_unstable();
    lanes.dedup();
    let lane = |i: usize| lanes.binary_search(&g.groups[i]).unwrap_or(0);
    let mut order: Vec<u32> = (0..n as u32).collect();
    order.sort_by_key(|&i| (level[i as usize], lane(i as usize), l.slot[i as usize], g.keys[i as usize], i));
    let same = |a: u32, b: u32| level[a as usize] == level[b as usize] && lane(a as usize) == lane(b as usize);
    let mut width = vec![1usize; lanes.len()];
    let mut s = 0;
    while s < n {
        let e = (s..n).find(|&k| !same(order[s], order[k])).unwrap_or(n);
        let k = lane(order[s] as usize);
        width[k] = width[k].max(e - s);
        s = e;
    }
    let mut center = Vec::with_capacity(lanes.len());
    let mut x = 0.;
    for &w in &width {
        center.push(x + w as f32 * SLOT_GAP * 0.5);
        x += w as f32 * SLOT_GAP + LANE_GAP;
    }
    let half = (x - LANE_GAP).max(0.) * 0.5;
    let mut pos = vec![[0.; 2]; n];
    let mut bands: Vec<(u32, f32)> = Vec::new();
    let mut s = 0;
    while s < n {
        let e = (s..n).find(|&k| !same(order[s], order[k])).unwrap_or(n);
        let lv = level[order[s] as usize];
        let y = lv as f32 * TIER_GAP;
        if bands.last().is_none_or(|b| b.0 != lv) {
            bands.push((lv, y));
        }
        let c = center[lane(order[s] as usize)] - half;
        let m = (e - s) as f32;
        for (j, &i) in order[s..e].iter().enumerate() {
            pos[i as usize] = [c + (j as f32 - (m - 1.) * 0.5) * SLOT_GAP, y];
        }
        s = e;
    }
    let mid = bands.first().zip(bands.last()).map_or(0., |(a, b)| (a.1 + b.1) * 0.5);
    pos.iter_mut().for_each(|p| p[1] -= mid);
    bands.iter_mut().for_each(|b| b.1 -= mid);
    Tiers { pos, bands }
}
