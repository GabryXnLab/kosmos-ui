//! Partenza deterministica della disposizione: nessun numero casuale, solo l'hash dell'id e l'indice nel gruppo.

use std::collections::BTreeMap;

use super::layout::{GOLDEN_ANGLE, NodeSpec};

/// Distanza fra i centri di due gruppi consecutivi sulla spirale dei gruppi (px).
const GROUP_SPREAD: f32 = 420.;
/// Passo della spirale di fillotassi dei nodi isolati (px per √indice).
const SPIRAL_STEP: f32 = 34.;

/// Hash FNV-1a a 64 bit dell'id: stabile fra esecuzioni e piattaforme (non usa il `Hasher` della libreria standard,
/// che non garantisce stabilità).
pub fn id_hash(id: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in id.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Centro del gruppo `g` su una spirale aurea attorno all'origine (il gruppo 0 al centro).
pub fn group_center(g: u32) -> [f32; 2] {
    if g == 0 {
        return [0., 0.];
    }
    let a = g as f32 * GOLDEN_ANGLE;
    let r = GROUP_SPREAD * (g as f32).sqrt();
    [r * a.cos(), r * a.sin()]
}

/// Angolo dall'hash: un multiplo dell'angolo aureo, così id diversi cadono lontani fra loro.
fn hash_angle(key: u64) -> f32 {
    (key % 4096) as f32 * GOLDEN_ANGLE
}

/// Posizioni iniziali: chi ha `pos` la tiene; un nodo nuovo con vicini posati nasce al loro baricentro più uno scarto
/// in direzione dall'hash; un isolato va sulla spirale del suo gruppo all'indice che ha fra i nodi del gruppo.
pub(crate) fn seed(nodes: &[NodeSpec], adj_start: &[u32], adj: &[u32]) -> Vec<[f32; 2]> {
    let mut rank: BTreeMap<u32, u32> = BTreeMap::new();
    nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let k = rank.entry(n.group).or_insert(0);
            let idx = *k;
            *k += 1;
            if let Some(p) = n.pos {
                return p;
            }
            let (mut sx, mut sy, mut sr, mut m) = (0f32, 0f32, 0f32, 0f32);
            for &j in &adj[adj_start[i] as usize..adj_start[i + 1] as usize] {
                if let Some(q) = nodes[j as usize].pos {
                    sx += q[0];
                    sy += q[1];
                    sr += nodes[j as usize].radius;
                    m += 1.;
                }
            }
            let a = hash_angle(n.key);
            if m > 0. {
                let d = 2. * (n.radius + sr / m);
                [sx / m + d * a.cos(), sy / m + d * a.sin()]
            } else {
                let c = group_center(n.group);
                let r = SPIRAL_STEP * (idx as f32 + 0.5).sqrt();
                let t = idx as f32 * GOLDEN_ANGLE;
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            }
        })
        .collect()
}
