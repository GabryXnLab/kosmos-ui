//! Gruppi collassabili di `NetGraph` (puro): chiudere un gruppo sostituisce i suoi membri con un super-nodo
//! `group:<n>`; gli archi verso i membri diventano archi del super-nodo, aggregati per coppia, con il conteggio.

use std::collections::{BTreeSet, HashMap, HashSet};

use gpui_kit::SharedString;

use super::layout::GOLDEN_ANGLE;
use super::model::{NetEdge, NetNode};
use super::seed::id_hash;

/// Prefisso dell'id di un super-nodo.
pub const SUPER_PREFIX: &str = "group:";
/// Distanza (px) dal super-nodo a cui nascono i membri quando il gruppo si apre.
const SPAWN: f32 = 24.;

pub fn super_id(group: u32) -> SharedString {
    format!("{SUPER_PREFIX}{group}").into()
}

/// Il grafo da mostrare: nodi e archi con i gruppi chiusi sostituiti.
#[derive(Default)]
pub struct Derived {
    pub nodes: Vec<NetNode>,
    pub edges: Vec<NetEdge>,
    /// Per nodo: è un super-nodo.
    pub sup: Vec<bool>,
    /// Per arco: quanti archi originali rappresenta (1 = nessuna aggregazione).
    pub counts: Vec<u32>,
}

/// Sostituisce i gruppi `collapsed` (con almeno un membro) con i loro super-nodi. `names` dà il nome del gruppo.
pub fn collapse(nodes: &[NetNode], edges: &[NetEdge], collapsed: &BTreeSet<u32>, names: &HashMap<u32, SharedString>) -> Derived {
    let mut members: HashMap<u32, usize> = HashMap::new();
    for n in nodes.iter().filter(|n| collapsed.contains(&n.group)) {
        *members.entry(n.group).or_default() += 1;
    }
    if members.is_empty() {
        return Derived { sup: vec![false; nodes.len()], counts: vec![1; edges.len()], nodes: nodes.to_vec(), edges: edges.to_vec() };
    }
    let mut out = Derived::default();
    let mut mapped: HashMap<SharedString, SharedString> = HashMap::new();
    let mut made = HashSet::new();
    for n in nodes {
        let Some(&count) = members.get(&n.group) else {
            out.nodes.push(n.clone());
            out.sup.push(false);
            continue;
        };
        let id = super_id(n.group);
        mapped.insert(n.id.clone(), id.clone());
        if made.insert(n.group) {
            let label = names.get(&n.group).cloned().unwrap_or_else(|| n.group.to_string().into());
            out.nodes.push(NetNode::new(id, format!("{label} · {count}")).tone(n.tone).size(9. + 2.5 * (count as f32).sqrt()).group(n.group));
            out.sup.push(true);
        }
    }
    let at = |id: &SharedString| mapped.get(id).unwrap_or(id).clone();
    let mut seen: HashMap<(SharedString, SharedString), usize> = HashMap::new();
    for e in edges {
        let (from, to) = (at(&e.from), at(&e.to));
        if from == to {
            continue;
        }
        let touches = mapped.contains_key(&e.from) || mapped.contains_key(&e.to);
        match touches.then(|| seen.get(&(from.clone(), to.clone())).copied()).flatten() {
            Some(k) => {
                out.counts[k] += 1;
                out.edges[k].weight = (out.edges[k].weight + e.weight).min(10.);
                out.edges[k].directed |= e.directed;
            }
            None => {
                if touches {
                    seen.insert((from.clone(), to.clone()), out.edges.len());
                }
                out.edges.push(NetEdge { from, to, ..e.clone() });
                out.counts.push(1);
            }
        }
    }
    out
}

/// Posizione di partenza di un nodo del grafo derivato che non ne ha una salvata: il super-nodo parte dal baricentro
/// dei membri, un membro di un gruppo appena aperto dal super-nodo (più uno scarto dall'hash dell'id).
/// `known` = posizioni attuali per id; `all` = i nodi originali.
pub fn seed_pos(n: &NetNode, is_super: bool, all: &[NetNode], known: &HashMap<SharedString, [f32; 2]>) -> Option<[f32; 2]> {
    if is_super {
        let (mut sum, mut k) = ([0f32; 2], 0u32);
        for m in all.iter().filter(|m| m.group == n.group) {
            if let Some(p) = known.get(&m.id).copied().or(m.pos) {
                sum = [sum[0] + p[0], sum[1] + p[1]];
                k += 1;
            }
        }
        return (k > 0).then(|| [sum[0] / k as f32, sum[1] / k as f32]);
    }
    known.get(&n.id).copied().or_else(|| {
        let c = known.get(&super_id(n.group))?;
        let a = (id_hash(&n.id) % 4096) as f32 * GOLDEN_ANGLE;
        Some([c[0] + SPAWN * a.cos(), c[1] + SPAWN * a.sin()])
    })
}
