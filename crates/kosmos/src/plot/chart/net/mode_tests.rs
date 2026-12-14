//! Test dei modi (`modes.rs`), dei gruppi (`group.rs`) e del loro uso in `NetState`.

use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

use super::group::{collapse, super_id};
use super::model::{NetEdge, NetEvent, NetMode, NetNode};
use super::modes::{Geo, layered, radial, timeline};
use super::seed::id_hash;
use super::state::{ANIM_FRAMES, NetState};

fn lcg(seed: u64) -> impl FnMut() -> usize {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) as usize
    }
}

/// Albero casuale di `n` nodi (il padre di `i` è un indice minore) con `ids` e gli archi come indici.
fn tree(n: usize) -> (Vec<u64>, Vec<(u32, u32)>) {
    let mut r = lcg(11);
    let keys = (0..n).map(|i| id_hash(&format!("n{i}"))).collect();
    let links = (1..n).map(|i| ((r() % i) as u32, i as u32)).collect();
    (keys, links)
}

fn geo<'a>(keys: &'a [u64], radius: &'a [f32], dates: &'a [Option<f32>], links: &'a [(u32, u32)]) -> Geo<'a> {
    Geo { keys, radius, dates, links, levels: &[], groups: &[] }
}

fn cross(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let o = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    o(a, b, c) * o(a, b, d) < -1e-3 && o(c, d, a) * o(c, d, b) < -1e-3
}

#[test]
fn radial_puts_nodes_on_rings_by_distance_is_deterministic_and_has_no_crossings_on_a_tree() {
    let (keys, links) = tree(200);
    let (radius, dates) = (vec![7.; 200], vec![None; 200]);
    let g = geo(&keys, &radius, &dates, &links);
    let a = radial(&g, 0);
    assert_eq!(a.pos, radial(&g, 0).pos, "stesso ingresso, stessa uscita");
    assert_eq!(a.pos[0], [0., 0.]);
    // distanza dal fuoco = profondità nell'albero: il raggio è quello dell'anello
    let mut depth = vec![0usize; 200];
    for &(p, c) in &links {
        depth[c as usize] = depth[p as usize] + 1;
    }
    #[allow(clippy::needless_range_loop)]
    for i in 1..200 {
        let r = a.pos[i][0].hypot(a.pos[i][1]);
        assert!((r - a.rings[depth[i] - 1]).abs() < 0.01, "nodo {i}: {r} vs anello {}", a.rings[depth[i] - 1]);
    }
    for (i, &(p, c)) in links.iter().enumerate() {
        for &(q, d) in &links[i + 1..] {
            if p != q && p != d && c != q && c != d {
                assert!(!cross(a.pos[p as usize], a.pos[c as usize], a.pos[q as usize], a.pos[d as usize]), "archi {p}-{c} e {q}-{d} si incrociano");
            }
        }
    }
}

#[test]
fn radial_adding_a_ring_does_not_rotate_the_existing_nodes() {
    let (keys, links) = tree(120);
    let (radius, dates) = (vec![7.; 120], vec![None; 120]);
    let mut depth = vec![0usize; 120];
    for &(p, c) in &links {
        depth[c as usize] = depth[p as usize] + 1;
    }
    // il grafo a profondità 2 (i nodi sono in ordine di padre: gli indici restano)
    let keep: Vec<usize> = (0..120).filter(|&i| depth[i] <= 2).collect();
    let remap: HashMap<u32, u32> = keep.iter().enumerate().map(|(k, &i)| (i as u32, k as u32)).collect();
    let small_links: Vec<(u32, u32)> = links.iter().filter(|(p, c)| remap.contains_key(p) && remap.contains_key(c)).map(|(p, c)| (remap[p], remap[c])).collect();
    let small_keys: Vec<u64> = keep.iter().map(|&i| keys[i]).collect();
    let (sr, sd) = (vec![7.; keep.len()], vec![None; keep.len()]);
    let full = radial(&geo(&keys, &radius, &dates, &links), 0);
    let small = radial(&geo(&small_keys, &sr, &sd, &small_links), 0);
    let ang = |p: [f32; 2]| p[1].atan2(p[0]);
    for (k, &i) in keep.iter().enumerate().skip(1) {
        assert!((ang(full.pos[i]) - ang(small.pos[k])).abs() < 1e-3, "il nodo {i} è ruotato");
    }
}

#[test]
fn radial_puts_unreachable_nodes_on_an_outer_ring() {
    let (keys, radius, dates) = (vec![1, 2, 3, 4], vec![7.; 4], vec![None; 4]);
    let links = [(0, 1), (2, 3)];
    let r = radial(&geo(&keys, &radius, &dates, &links), 0);
    assert_eq!(r.rings.len(), 2);
    for i in [2, 3] {
        assert!((r.pos[i][0].hypot(r.pos[i][1]) - r.rings[1]).abs() < 0.01);
    }
}

#[test]
fn layered_goes_left_to_right_along_the_edges() {
    let (keys, links) = tree(150);
    let (radius, dates) = (vec![7.; 150], vec![None; 150]);
    let g = geo(&keys, &radius, &dates, &links);
    let p = layered(&g);
    assert_eq!(p, layered(&g));
    for &(a, b) in &links {
        assert!(p[a as usize][0] < p[b as usize][0]);
    }
}

#[test]
fn timeline_orders_by_date_and_never_overlaps() {
    let mut r = lcg(5);
    let n = 400;
    let keys: Vec<u64> = (0..n).map(|i| id_hash(&format!("t{i}"))).collect();
    let dates: Vec<Option<f32>> = (0..n).map(|i| (i % 7 != 3).then(|| (r() % 60) as f32)).collect();
    let radius: Vec<f32> = (0..n).map(|i| 5. + (i % 4) as f32).collect();
    let links: Vec<(u32, u32)> = (1..n).map(|i| ((r() % i) as u32, i as u32)).collect();
    let g = geo(&keys, &radius, &dates, &links);
    let p = timeline(&g);
    assert_eq!(p, timeline(&g));
    for i in 0..n {
        for j in i + 1..n {
            if let (Some(a), Some(b)) = (dates[i], dates[j])
                && a < b
            {
                assert!(p[i][0] < p[j][0]);
            }
            let d = (p[i][0] - p[j][0]).hypot(p[i][1] - p[j][1]);
            assert!(d >= radius[i] + radius[j], "{i} e {j} si sovrappongono ({d})");
        }
    }
    let min = dates.iter().flatten().fold(f32::MAX, |m, d| m.min(*d));
    let first = (0..n).find(|&i| dates[i] == Some(min)).unwrap();
    assert_eq!(p[first][0], 0.);
}

fn grouped() -> (Vec<NetNode>, Vec<NetEdge>) {
    let nodes = (0..9).map(|i| NetNode::new(format!("n{i}"), format!("N{i}")).group((i / 3) as u32)).collect();
    let e = |a: usize, b: usize| NetEdge::new(format!("n{a}"), format!("n{b}"));
    // dentro il gruppo 0: 0-1, 1-2; dal gruppo 0 al 1: 0-3, 1-3, 2-4 (3 archi verso 2 membri... 2 coppie di super-nodi);
    // dal 1 al 2: 4-7
    (nodes, vec![e(0, 1), e(1, 2), e(0, 3), e(1, 3), e(2, 4), e(4, 7), e(7, 8)])
}

#[test]
fn collapsing_a_group_makes_a_super_node_and_aggregates_edges_with_a_count() {
    let (nodes, edges) = grouped();
    let none = collapse(&nodes, &edges, &BTreeSet::new(), &HashMap::new());
    assert_eq!((none.nodes.len(), none.edges.len()), (9, 7));
    let names = HashMap::from([(0, "Fisica".into())]);
    let d = collapse(&nodes, &edges, &BTreeSet::from([0]), &names);
    assert_eq!(d.nodes.len(), 7, "tre membri sostituiti da uno");
    assert_eq!(d.nodes[0].id, super_id(0));
    assert_eq!(d.nodes[0].label, "Fisica · 3");
    assert_eq!(d.sup.iter().filter(|s| **s).count(), 1);
    // 0-1 e 1-2 spariscono; 0-3, 1-3 → group:0→n3 (conteggio 2); 2-4 → group:0→n4 (1); poi 4-7 e 7-8
    assert_eq!(d.edges.len(), 4);
    let k = d.edges.iter().position(|e| e.to == "n3").unwrap();
    assert_eq!((d.edges[k].from.as_ref(), d.counts[k]), ("group:0", 2));
    assert!(d.edges[k].weight > 1.);
    assert!(d.edges.iter().all(|e| e.from != e.to));
    let both = collapse(&nodes, &edges, &BTreeSet::from([0, 1]), &HashMap::new());
    assert_eq!(both.nodes.len(), 5);
    let k = both.edges.iter().position(|e| e.from == "group:0" && e.to == "group:1").unwrap();
    assert_eq!(both.counts[k], 3, "0-3, 1-3 e 2-4 diventano un solo arco fra super-nodi");
}

fn settle(st: &mut NetState) {
    st.set_size([1000., 700.]);
    while st.tick() {}
    st.events.clear();
}

fn sample() -> NetState {
    let (nodes, edges) = grouped();
    let nodes = nodes.into_iter().enumerate().map(|(i, n)| n.date(i as f32 * 10.)).collect();
    let mut st = NetState::new(nodes, &edges);
    settle(&mut st);
    st
}

#[test]
fn a_mode_change_animates_to_the_geometry_and_back_to_the_stable_layout() {
    let mut st = sample();
    let stable = st.positions().to_vec();
    st.set_mode(NetMode::Timeline);
    assert!(st.tick(), "l'animazione non è finita al primo fotogramma");
    let mid = st.positions().to_vec();
    assert!(mid != stable);
    for _ in 0..ANIM_FRAMES {
        st.tick();
    }
    assert!(!st.tick());
    let xs: Vec<f32> = st.positions().iter().map(|p| p[0]).collect();
    assert!(xs.windows(2).all(|w| w[0] < w[1]), "la data cresce con l'indice: {xs:?}");
    assert_ne!(st.positions(), mid.as_slice());
    st.set_mode(NetMode::Stable);
    for _ in 0..=ANIM_FRAMES {
        st.tick();
    }
    for (a, b) in st.positions().iter().zip(&stable) {
        assert!((a[0] - b[0]).abs() < 1.5 && (a[1] - b[1]).abs() < 1.5, "{a:?} {b:?}");
    }
}

#[test]
fn radial_mode_centers_the_focus_and_shows_the_rings() {
    let mut st = sample();
    st.set_mode(NetMode::Radial { focus: "n4".into() });
    for _ in 0..=ANIM_FRAMES {
        st.tick();
    }
    let i = st.nodes.iter().position(|n| n.id == "n4").unwrap();
    assert_eq!(st.positions()[i], [0., 0.]);
    assert!(!st.rings.is_empty());
    st.set_mode(NetMode::Layered);
    assert!(st.rings.is_empty());
}

#[test]
fn nodes_do_not_drag_outside_the_stable_mode() {
    let mut st = sample();
    st.set_mode(NetMode::Layered);
    for _ in 0..=ANIM_FRAMES {
        st.tick();
    }
    st.prepare();
    let at = st.cam.to_screen(st.size, st.positions()[2]);
    st.press(at, 1);
    st.moved([at[0] + 40., at[1] + 30.], true);
    st.release();
    assert!(st.events.iter().all(|e| !matches!(e, NetEvent::Moved(_))));
    assert!(matches!(st.events.last(), Some(NetEvent::Select(_))));
}

#[test]
fn shift_click_closes_a_group_and_double_click_on_the_super_node_opens_it() {
    let mut st = sample();
    let before: HashMap<_, _> = st.nodes.iter().zip(st.positions()).map(|(n, p)| (n.id.clone(), *p)).collect();
    let at = st.cam.to_screen(st.size, st.positions()[1]);
    st.press_with(at, 1, true);
    assert_eq!(st.events, vec![NetEvent::ToggleGroup("0".into())]);
    assert!(st.is_collapsed(0));
    assert_eq!(st.nodes.len(), 7);
    while st.tick() {}
    assert!(st.events.iter().all(|e| match e {
        NetEvent::Moved(m) => m.iter().all(|(id, _, _)| !id.starts_with("group:")),
        _ => true,
    }));
    // il super-nodo nasce fra i membri, gli altri nodi non si sono spostati più di una frazione del grafo
    let sup = st.positions()[0];
    let members: Vec<[f32; 2]> = (0..3).map(|i| before[format!("n{i}").as_str()]).collect();
    let (lo, hi) = (members.iter().fold(f32::MAX, |m, p| m.min(p[0])), members.iter().fold(f32::MIN, |m, p| m.max(p[0])));
    assert!(sup[0] > lo - 200. && sup[0] < hi + 200.);
    st.events.clear();
    st.prepare();
    let at = st.cam.to_screen(st.size, st.positions()[0]);
    st.press(at, 2);
    assert_eq!(st.events, vec![NetEvent::ToggleGroup("0".into())]);
    assert!(!st.is_collapsed(0));
    assert_eq!(st.nodes.len(), 9);
}

#[test]
fn closed_groups_keep_the_selection_by_id() {
    let mut st = sample();
    st.set_selected(&["n5".into()]);
    st.set_collapsed(0, true);
    let i = st.nodes.iter().position(|n| n.id == "n5").unwrap();
    assert!(st.selected[i]);
}

/// Misura (release): `cargo test -p kosmos --release mode_timing -- --ignored --nocapture`.
#[test]
#[ignore]
fn mode_timing() {
    for n in [2_000usize, 10_000] {
        let (keys, links) = tree(n);
        let links: Vec<(u32, u32)> = links.into_iter().chain((0..n as u32 * 2).map(|k| (k % n as u32, (k * 7 + 13) % n as u32))).filter(|(a, b)| a != b).collect();
        let (radius, dates): (Vec<f32>, Vec<Option<f32>>) = ((0..n).map(|i| 5. + (i % 4) as f32).collect(), (0..n).map(|i| Some(((i * 37) % 3650) as f32)).collect());
        let g = geo(&keys, &radius, &dates, &links);
        let best = |f: &dyn Fn()| {
            (0..9).map(|_| {
                let t = Instant::now();
                f();
                t.elapsed().as_secs_f64() * 1e3
            }).fold(f64::MAX, f64::min)
        };
        // I livelli di un grafo casuale denso hanno migliaia di nodi virtuali (un per livello saltato da ogni arco): si
        // misurano sul solo albero (profondità ~25) e, a 2 000 nodi, anche sul caso denso.
        let tree_links: Vec<(u32, u32)> = links.iter().copied().take(n - 1).collect();
        let tg = geo(&keys, &radius, &dates, &tree_links);
        let lay_dense = if n <= 2_000 { best(&|| drop(layered(&g))) } else { f64::NAN };
        let (rad, lay, tim) = (best(&|| drop(radial(&g, 0))), best(&|| drop(layered(&tg))), best(&|| drop(timeline(&g))));
        let nodes: Vec<NetNode> = (0..n).map(|i| NetNode::new(format!("n{i}"), "x").group((i % 5) as u32)).collect();
        let edges: Vec<NetEdge> = links.iter().map(|&(a, b)| NetEdge::new(format!("n{a}"), format!("n{b}"))).collect();
        let col = best(&|| drop(collapse(&nodes, &edges, &BTreeSet::from([0, 1, 2]), &HashMap::new())));
        let mut st = NetState::new(nodes, &edges);
        st.set_size([1280., 800.]);
        let t = Instant::now();
        st.set_collapsed(0, true);
        let rebuild = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        st.set_mode(NetMode::Timeline);
        let setm = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        for _ in 0..ANIM_FRAMES {
            st.tick();
        }
        let anim = t.elapsed().as_secs_f64() * 1e3 / f64::from(ANIM_FRAMES);
        eprintln!("n={n} archi={}: radiale {rad:.2} ms, livelli (albero) {lay:.2} ms, livelli (denso) {lay_dense:.0} ms, tempo {tim:.2} ms; chiudere 3 gruppi su 5 {col:.2} ms; set_collapsed (ricostruzione) {rebuild:.0} ms; set_mode Timeline {setm:.1} ms; fotogramma d'animazione {anim:.3} ms", links.len());
    }
}
