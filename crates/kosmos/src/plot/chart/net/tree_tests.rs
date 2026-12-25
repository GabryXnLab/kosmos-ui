//! Test di ciò che l'albero delle conoscenze chiede al grafo: livelli e corsie (`Tiers`), cammino, ricerca, minimappa,
//! etichette che non coprono nessun disco.

use super::label_place;
use super::minimap;
use super::model::{NetEdge, NetEvent, NetMode, NetNode};
use super::state::NetState;
use crate::Tone;

/// Sei concetti su tre livelli e due corsie (gruppi 0 e 1): a→b→c in corsia 0, d→e in corsia 1, f senza livello esplicito.
fn tree() -> (Vec<NetNode>, Vec<NetEdge>) {
    let n = |id: &str, level: u32, group: u32| NetNode::new(id, format!("Concetto {id}")).level(level).group(group).size(10.);
    let nodes = vec![n("a", 0, 0), n("b", 1, 0), n("c", 2, 0), n("d", 0, 1), n("e", 1, 1), NetNode::new("f", "Concetto f").group(1).size(10.)];
    let edges = vec![NetEdge::new("a", "b").directed(true), NetEdge::new("b", "c").directed(true), NetEdge::new("d", "e").directed(true), NetEdge::new("e", "f").directed(true), NetEdge::new("a", "e").directed(true)];
    (nodes, edges)
}

fn settled(mode: NetMode) -> NetState {
    let (nodes, edges) = tree();
    let mut st = NetState::new(nodes, &edges);
    st.set_size([1000., 700.]);
    st.set_mode(mode);
    while st.tick() {}
    st.prepare();
    st
}

fn at(st: &NetState, id: &str) -> [f32; 2] {
    let i = st.nodes.iter().position(|n| &*n.id == id).unwrap();
    st.positions()[i]
}

#[test]
fn tiers_put_levels_top_to_bottom_and_groups_in_separate_lanes() {
    let st = settled(NetMode::Tiers);
    assert!(at(&st, "a")[1] < at(&st, "b")[1] && at(&st, "b")[1] < at(&st, "c")[1], "il livello cresce verso il basso");
    assert_eq!(at(&st, "a")[1], at(&st, "d")[1], "stesso livello, stessa riga");
    assert_eq!(at(&st, "b")[1], at(&st, "e")[1]);
    assert!(at(&st, "a")[0] < at(&st, "d")[0] && at(&st, "c")[0] < at(&st, "e")[0], "la corsia 0 sta a sinistra della 1");
    assert_eq!(at(&st, "f")[1], at(&st, "e")[1] + (at(&st, "e")[1] - at(&st, "d")[1]), "senza livello esplicito vale il rango degli archi (d→e→f)");
    assert_eq!(st.tiers.iter().map(|t| t.0).collect::<Vec<_>>(), vec![0, 1, 2], "una fascia per livello presente");
    let again = settled(NetMode::Tiers);
    assert_eq!(st.positions(), again.positions(), "deterministico");
}

#[test]
fn path_numbers_the_steps_lights_only_consecutive_links_and_isolation_fades_the_rest() {
    let mut st = settled(NetMode::Tiers);
    let ids = |v: &[&str]| v.iter().map(|s| s.to_string().into()).collect::<Vec<gpui_kit::SharedString>>();
    st.set_path(&ids(&["a", "b", "c", "zz"]), false);
    st.prepare();
    let step = |st: &NetState, id: &str| st.step[st.nodes.iter().position(|n| &*n.id == id).unwrap()];
    assert_eq!((step(&st, "a"), step(&st, "b"), step(&st, "c"), step(&st, "d")), (1, 2, 3, 0));
    assert_eq!(st.scene.plan.path.len(), 2, "a→b e b→c, non a→e");
    assert!(st.scene.plan.nodes.iter().all(|d| d.role == super::scene::Role::Normal), "senza isolamento nulla si attenua");
    st.set_path(&ids(&["a", "b", "c"]), true);
    st.prepare();
    assert!(st.scene.plan.isolated);
    let faded = st.scene.plan.nodes.iter().filter(|d| d.role == super::scene::Role::Dim).count();
    assert_eq!(faded, 3, "d, e, f fuori dal cammino");
    st.set_path(&[], true);
    st.prepare();
    assert!(st.scene.plan.path.is_empty() && !st.scene.plan.isolated);
}

#[test]
fn query_finds_labels_ignoring_case_fades_the_others_and_keeps_the_labels_of_the_hits() {
    let mut st = settled(NetMode::Tiers);
    assert_eq!(st.set_query("  CONCETTO d "), 1);
    assert_eq!(st.matches().iter().map(|s| s.to_string()).collect::<Vec<_>>(), vec!["d"]);
    st.prepare();
    let plan = &st.scene.plan;
    assert_eq!(plan.nodes.iter().filter(|d| d.role == super::scene::Role::Dim).count(), 5);
    assert!(plan.labels.iter().any(|&k| &*st.nodes[plan.nodes[k as usize].i as usize].id == "d"), "il risultato ha l'etichetta anche a zoom lontano");
    assert_eq!(st.set_query(""), 0);
    st.prepare();
    assert!(st.scene.plan.nodes.iter().all(|d| d.role == super::scene::Role::Normal));
}

#[test]
fn focus_node_centres_the_view_on_the_node() {
    let mut st = settled(NetMode::Tiers);
    assert!(st.focus_node(&"e".into()));
    let s = st.cam.to_screen(st.size, at(&st, "e"));
    assert!((s[0] - 500.).abs() < 0.01 && (s[1] - 350.).abs() < 0.01);
    assert!(!st.focus_node(&"nope".into()));
}

#[test]
fn minimap_maps_back_and_forth_and_a_press_inside_it_recentres_the_view() {
    let r = minimap::rect([1000., 700.]);
    let pos = [[-300., -100.], [500., 400.], [0., 0.]];
    let m = minimap::Map::new(&pos, &r).unwrap();
    for p in pos {
        let back = m.to_world(m.to_map(p));
        assert!((back[0] - p[0]).abs() < 1e-3 && (back[1] - p[1]).abs() < 1e-3);
        assert!(minimap::contains(&r, m.to_map(p)));
    }
    assert_eq!(minimap::stride(100), 1);
    assert!(minimap::stride(10_000) * minimap::MAX_DOTS >= 10_000);
    let mut st = settled(NetMode::Tiers);
    st.minimap = true;
    let target = at(&st, "c");
    let map = minimap::Map::new(st.positions(), &minimap::rect(st.size)).unwrap();
    st.press_with(map.to_map(target), 1, false);
    st.release();
    let s = st.cam.to_screen(st.size, target);
    assert!((s[0] - 500.).abs() < 0.01 && (s[1] - 350.).abs() < 0.01, "la vista si centra sul punto cliccato");
    assert!(st.events.is_empty(), "il clic sulla minimappa non è un clic su un nodo");
}

#[test]
fn hovered_id_names_the_node_under_the_mouse_for_the_context_menu() {
    let mut st = settled(NetMode::Tiers);
    assert_eq!(st.hovered_id(), None);
    let s = st.cam.to_screen(st.size, at(&st, "b"));
    st.moved(s, false);
    assert_eq!(st.hovered_id().as_deref(), Some("b"));
}

#[test]
fn a_label_never_covers_the_disc_of_any_other_visible_node() {
    // griglia fitta di nodi di peso diverso: ogni etichetta scelta (non forzata) sta fuori da tutti i dischi
    let nodes: Vec<NetNode> = (0..120).map(|i| NetNode::new(format!("n{i}"), format!("Nodo numero {i}")).size(3. + (i % 7) as f32 * 2.).tone(Tone::Accent).pos([(i % 12) as f32 * 40., (i / 12) as f32 * 40.]).pinned(true)).collect();
    let edges: Vec<NetEdge> = (1..120).map(|i| NetEdge::new(format!("n{}", i / 2), format!("n{i}"))).collect();
    let mut st = NetState::new(nodes, &edges);
    st.set_size([900., 700.]);
    st.wheel([450., 350.], 4.);
    st.label_metrics = label_place::Metrics::default();
    st.prepare();
    let plan = &st.scene.plan;
    assert!(!plan.labels.is_empty());
    for &k in &plan.labels {
        let d = &plan.nodes[k as usize];
        let b = label_place::bounds(d, st.short_len(d.i), &st.label_metrics);
        for (j, o) in plan.nodes.iter().enumerate() {
            if j as u32 == k {
                continue;
            }
            let (dx, dy) = (o.at[0] - o.at[0].clamp(b[0], b[2]), o.at[1] - o.at[1].clamp(b[1], b[3]));
            assert!(dx * dx + dy * dy >= o.r * o.r, "l'etichetta di {} copre il disco di {}", st.nodes[d.i as usize].id, st.nodes[o.i as usize].id);
        }
    }
}

#[test]
fn new_data_says_the_mouse_left_the_hovered_node() {
    let mut st = settled(NetMode::Tiers);
    let s = st.cam.to_screen(st.size, at(&st, "b"));
    st.moved(s, false);
    st.events.clear();
    let (nodes, edges) = tree();
    st.replace(nodes, &edges);
    assert_eq!(st.hovered_id(), None);
    assert_eq!(st.events, vec![NetEvent::Hover(None)]);
    st.events.clear();
    let (nodes, edges) = tree();
    st.replace(nodes, &edges);
    assert!(st.events.is_empty(), "senza nodo sotto il mouse non c'è nulla da dire");
}

#[gpui_kit::test]
fn an_emptied_graph_still_tells_the_app_the_mouse_left(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::{point, px};
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (nodes, edges) = tree();
    let (view, vcx) = cx.add_window_view(|_, _| super::NetGraph::new().graph(nodes, edges));
    for _ in 0..200 {
        vcx.run_until_parked();
        vcx.update(|w, _| w.refresh());
    }
    let p = view.read_with(vcx, |g, _| {
        let s = g.st.cam.to_screen(g.st.size, at(&g.st, "b"));
        point(g.bounds.origin.x + px(s[0]), g.bounds.origin.y + px(s[1]))
    });
    vcx.simulate_mouse_move(p, None, gpui_kit::Modifiers::default());
    assert_eq!(view.read_with(vcx, |g, _| g.st.hovered_id()).as_deref(), Some("b"));
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let l = log.clone();
    vcx.update(|_, cx| cx.subscribe(&view, move |_, ev: &NetEvent, _| l.borrow_mut().push(ev.clone())).detach());
    view.update(vcx, |g, cx| g.set_graph(Vec::new(), Vec::new(), cx));
    vcx.run_until_parked();
    assert_eq!(*log.borrow(), [NetEvent::Hover(None)]);
}
