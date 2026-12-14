use std::time::Instant;

use super::{EdgeSpec, ForceLayout, NodeSpec, id_hash};

/// Grafo di prova deterministico: `n` nodi in `groups` gruppi, un albero più archi trasversali (`per_node` archi a
/// nodo in tutto), raggi 6-14 px. Il generatore congruenziale serve solo a variare la forma del test.
fn graph(n: usize, per_node: usize, groups: u32) -> (Vec<NodeSpec>, Vec<EdgeSpec>) {
    let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut rnd = move || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) as usize
    };
    let nodes: Vec<NodeSpec> = (0..n)
        .map(|i| NodeSpec {
            key: id_hash(&format!("nodo-{i}")),
            radius: 6. + (i % 5) as f32 * 2.,
            group: (i as u32) % groups.max(1),
            pos: None,
            pinned: false,
        })
        .collect();
    let mut edges = Vec::new();
    for i in 1..n {
        edges.push(EdgeSpec { from: (rnd() % i) as u32, to: i as u32, rest: 60., strength: 0.06 });
    }
    while edges.len() < n * per_node {
        let (a, b) = (rnd() % n, rnd() % n);
        edges.push(EdgeSpec { from: a as u32, to: b as u32, rest: 90., strength: 0.03 });
    }
    (nodes, edges)
}

fn settled(n: usize) -> (Vec<NodeSpec>, Vec<EdgeSpec>, Vec<[f32; 2]>) {
    let (nodes, edges) = graph(n, 2, 3);
    let mut l = ForceLayout::new(&nodes, &edges);
    l.settle();
    let pos = l.positions().to_vec();
    (nodes, edges, pos)
}

fn overlaps(nodes: &[NodeSpec], pos: &[[f32; 2]]) -> usize {
    let mut bad = 0;
    for i in 0..pos.len() {
        for j in i + 1..pos.len() {
            let d = ((pos[i][0] - pos[j][0]).powi(2) + (pos[i][1] - pos[j][1]).powi(2)).sqrt();
            if d < nodes[i].radius + nodes[j].radius {
                bad += 1;
            }
        }
    }
    bad
}

#[test]
fn net_layout_is_bit_identical_across_runs() {
    let run = || {
        let (nodes, edges) = graph(300, 3, 4);
        let mut l = ForceLayout::new(&nodes, &edges);
        l.settle();
        l.positions().iter().flat_map(|p| [p[0].to_bits(), p[1].to_bits()]).collect::<Vec<_>>()
    };
    let a = run();
    assert_eq!(a, run());
    assert!(a.iter().all(|b| f32::from_bits(*b).is_finite()));
}

#[test]
fn net_cold_layout_has_no_overlaps() {
    let (nodes, _, pos) = settled(400);
    assert_eq!(overlaps(&nodes, &pos), 0);
}

#[test]
fn net_adding_a_node_barely_moves_the_others() {
    let (mut nodes, mut edges, before) = settled(500);
    for (n, p) in nodes.iter_mut().zip(&before) {
        n.pos = Some(*p);
    }
    let new = nodes.len() as u32;
    nodes.push(NodeSpec { key: id_hash("nuovo"), radius: 10., group: 1, pos: None, pinned: false });
    edges.push(EdgeSpec { from: 7, to: new, rest: 60., strength: 0.06 });
    edges.push(EdgeSpec { from: 42, to: new, rest: 60., strength: 0.06 });
    let mut l = ForceLayout::new(&nodes, &edges);
    assert!(l.is_incremental());
    assert!(l.settle() <= 30);
    let after = l.positions();
    let moved: f32 = before
        .iter()
        .zip(after)
        .map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt())
        .sum::<f32>()
        / before.len() as f32;
    let mean_radius = nodes.iter().map(|n| n.radius).sum::<f32>() / nodes.len() as f32;
    // Soglia del contratto (FASE-3 §2): spostamento medio degli altri sotto un raggio medio di nodo.
    assert!(moved < mean_radius, "spostamento medio {moved} ≥ raggio medio {mean_radius}");
    assert_eq!(overlaps(&nodes, after), 0);
    // Il nuovo nasce e resta vicino al baricentro dei suoi due vicini.
    let p = after[new as usize];
    let mid = [(after[7][0] + after[42][0]) * 0.5, (after[7][1] + after[42][1]) * 0.5];
    let off = ((mid[0] - p[0]).powi(2) + (mid[1] - p[1]).powi(2)).sqrt();
    assert!(off < 120., "{off}");
}

#[test]
fn net_pinned_nodes_never_move() {
    let (mut nodes, edges) = graph(200, 2, 2);
    let fixed = [(0usize, [500f32, -300f32]), (17, [-420., 260.]), (99, [0., 0.])];
    for (i, p) in fixed {
        nodes[i].pos = Some(p);
        nodes[i].pinned = true;
    }
    let mut l = ForceLayout::new(&nodes, &edges);
    l.settle();
    for (i, p) in fixed {
        assert_eq!(l.positions()[i], p);
    }
    assert_eq!(overlaps(&nodes, l.positions()), 0);
}

#[test]
fn net_drag_pins_the_node_and_settles_neighbours_locally() {
    let (nodes, edges, before) = settled(300);
    let mut l = ForceLayout::new(&nodes, &edges);
    l.settle();
    let target = [before[5][0] + 80., before[5][1] - 40.];
    l.pin(5, target);
    assert!(l.settle() <= 30);
    assert_eq!(l.positions()[5], target);
    let far: Vec<f32> = before
        .iter()
        .zip(l.positions())
        .filter(|(a, _)| ((a[0] - target[0]).powi(2) + (a[1] - target[1]).powi(2)).sqrt() > 400.)
        .map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt())
        .collect();
    let mean = far.iter().sum::<f32>() / far.len() as f32;
    let mean_radius = nodes.iter().map(|n| n.radius).sum::<f32>() / nodes.len() as f32;
    // Stessa soglia della stabilità all'aggiunta: i nodi lontani dal trascinato si spostano in media meno di un raggio.
    assert!(!far.is_empty() && mean < mean_radius, "spostamento medio dei lontani {mean}");
}

#[test]
fn net_degenerate_inputs_do_not_panic() {
    let mut empty = ForceLayout::new(&[], &[]);
    assert_eq!(empty.step(), 0.);
    empty.settle();
    let same = NodeSpec { key: 1, radius: 8., group: 0, pos: Some([3., 3.]), pinned: false };
    let nodes = [same, same, same];
    let edges = [EdgeSpec { from: 0, to: 0, rest: 60., strength: 0.1 }, EdgeSpec { from: 0, to: 9, rest: 60., strength: 0.1 }];
    let mut l = ForceLayout::new(&nodes, &edges);
    l.settle();
    assert!(l.positions().iter().all(|p| p[0].is_finite() && p[1].is_finite()));
    assert_eq!(overlaps(&nodes, l.positions()), 0);
}

/// Misura (release): `cargo test -p kosmos --release net_timing -- --ignored --nocapture`.
#[test]
#[ignore]
fn net_timing() {
    for (n, per) in [(1_000, 3), (2_000, 3), (10_000, 3)] {
        let (nodes, edges) = graph(n, per, 8);
        let t = Instant::now();
        let mut l = ForceLayout::new(&nodes, &edges);
        let steps = l.settle();
        let cold = t.elapsed();
        let mut l2 = ForceLayout::new(&nodes, &edges);
        l2.step();
        // Minimo di 15 lotti da 20 passi: con altre build in corso sulla macchina la media oscilla del 30 %.
        let mut step = std::time::Duration::MAX;
        for _ in 0..15 {
            let t = Instant::now();
            for _ in 0..20 {
                l2.step();
            }
            step = step.min(t.elapsed() / 20);
        }
        let mut inc_nodes = nodes.clone();
        for (k, p) in inc_nodes.iter_mut().zip(l.positions()) {
            k.pos = Some(*p);
        }
        let new = inc_nodes.len() as u32;
        inc_nodes.push(NodeSpec { key: id_hash("nuovo"), radius: 10., group: 0, pos: None, pinned: false });
        let mut inc_edges = edges.clone();
        inc_edges.push(EdgeSpec { from: 3, to: new, rest: 60., strength: 0.06 });
        let t = Instant::now();
        let mut l3 = ForceLayout::new(&inc_nodes, &inc_edges);
        let inc_steps = l3.settle();
        let inc = t.elapsed();
        eprintln!(
            "n={n} archi={}: passo {:.3} ms, a freddo {} passi {:.1} ms, incrementale {} passi {:.1} ms",
            edges.len(),
            step.as_secs_f64() * 1e3,
            steps,
            cold.as_secs_f64() * 1e3,
            inc_steps,
            inc.as_secs_f64() * 1e3
        );
    }
}

