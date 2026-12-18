//! Un grafo a riposo non chiede fotogrammi (simulazione ferma = 0 frame), i nodi fissi non si muovono e un arco
//! «giù» o senza misura non muove nulla. La vista richiede un fotogramma solo se `tick()` è vero o `flows` non è vuoto.

use super::model::{NetEdge, NetMode, NetNode};
use super::rate::LinkRate;
use super::state::NetState;

fn nodes() -> Vec<NetNode> {
    (0..8).map(|i| NetNode::new(format!("n{i}"), format!("N{i}")).group((i % 2) as u32)).collect()
}

fn ring(extra: impl Fn(NetEdge) -> NetEdge) -> Vec<NetEdge> {
    (0..8).map(|i| extra(NetEdge::new(format!("n{i}"), format!("n{}", (i + 1) % 8)))).collect()
}

fn settle(mut st: NetState) -> NetState {
    st.set_size([800., 600.]);
    let mut n = 0;
    while st.tick() {
        n += 1;
        assert!(n < 10_000, "la simulazione non si ferma");
    }
    st
}

#[test]
fn a_settled_graph_asks_for_no_more_frames() {
    let mut st = settle(NetState::new(nodes(), &ring(|e| e)));
    assert!(st.flows.is_empty());
    for _ in 0..30 {
        assert!(!st.tick(), "fermo = nessun fotogramma richiesto");
    }
}

#[test]
fn unmeasured_and_down_edges_keep_the_graph_at_rest() {
    let edges: Vec<NetEdge> = ring(|e| e.rate(None)).into_iter().enumerate().map(|(i, e)| e.down(i % 2 == 0)).collect();
    let mut st = settle(NetState::new(nodes(), &edges));
    assert!(st.flows.is_empty());
    assert!(!st.tick());
    // l'arco giù è disegnato tratteggiato (stile 1)
    assert!(st.scene.topo.links.iter().step_by(2).all(|l| l.style == 1));
}

#[test]
fn measured_edges_flow_and_stop_when_the_rate_goes_away() {
    let mut st = settle(NetState::new(nodes(), &ring(|e| e.rate(LinkRate::new(1e6, 0.)))));
    assert_eq!(st.flows.len(), 8);
    assert!(st.flows.iter().all(|f| f.speed.is_some()));
    st.replace(nodes(), &ring(|e| e.rate(None)));
    assert!(st.flows.is_empty());
}

#[test]
fn pinned_nodes_stay_and_free_nodes_settle_without_the_pin() {
    let mut ns = nodes();
    ns[0] = ns[0].clone().pos([10., 20.]).pinned(true);
    let st = settle(NetState::new(ns, &ring(|e| e)));
    assert_eq!(st.positions()[0], [10., 20.]);
    assert!(st.positions()[1..].iter().all(|p| p[0].is_finite() && p[1].is_finite()));
    let mut fixed = NetState::new(nodes(), &ring(|e| e));
    fixed.set_mode(NetMode::Fixed);
    let mut fixed = settle(fixed);
    assert!(!fixed.tick());
}
