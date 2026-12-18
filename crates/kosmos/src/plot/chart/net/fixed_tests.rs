//! Test del modo `Fixed` (coordinate dell'app), dei flussi sugli archi e dei distintivi di `NetGraph`.

use super::model::{NetBadge, NetEdge, NetMode, NetNode};
use super::paint_flow::{pulse_at, pulses};
use super::state::NetState;
use crate::Tone;

fn fixed(nodes: Vec<NetNode>, edges: &[NetEdge]) -> NetState {
    let mut st = NetState::new(nodes, edges);
    st.set_size([800., 600.]);
    st.set_mode(NetMode::Fixed);
    while st.tick() {}
    st
}

fn at(st: &NetState, id: &str) -> [f32; 2] {
    let i = st.nodes.iter().position(|n| n.id.as_ref() == id).expect("nodo");
    st.positions()[i]
}

#[test]
fn fixed_mode_puts_every_node_at_the_given_coordinates() {
    let nodes = vec![NetNode::new("a", "A").pos([0., 0.]), NetNode::new("b", "B").pos([300., 40.]), NetNode::new("c", "C").pos([-120., 500.])];
    let st = fixed(nodes, &[NetEdge::new("a", "b"), NetEdge::new("b", "c")]);
    assert_eq!(at(&st, "a"), [0., 0.]);
    assert_eq!(at(&st, "b"), [300., 40.]);
    assert_eq!(at(&st, "c"), [-120., 500.]);
}

#[test]
fn fixed_mode_adds_a_node_without_moving_the_others() {
    let base = || vec![NetNode::new("a", "A").pos([0., 0.]), NetNode::new("b", "B").pos([200., 0.])];
    let mut st = fixed(base(), &[NetEdge::new("a", "b")]);
    let mut more = base();
    more.push(NetNode::new("c", "C").pos([100., 150.]));
    more.push(NetNode::new("d", "D"));
    st.replace(more, &[NetEdge::new("a", "b"), NetEdge::new("b", "c"), NetEdge::new("c", "d")]);
    while st.tick() {}
    assert_eq!(at(&st, "a"), [0., 0.]);
    assert_eq!(at(&st, "b"), [200., 0.]);
    assert_eq!(at(&st, "c"), [100., 150.]);
    let d = at(&st, "d");
    assert!(d[0].is_finite() && d[1].is_finite(), "il nodo senza coordinate ha comunque un posto");
    let before = at(&st, "d");
    st.replace(st.nodes.clone(), &[NetEdge::new("a", "b")]);
    while st.tick() {}
    assert_eq!(at(&st, "d"), before, "un nodo senza coordinate non salta a un nuovo set_graph");
}

#[test]
fn fixed_mode_does_not_drag_nodes() {
    let mut st = fixed(vec![NetNode::new("a", "A").pos([0., 0.]), NetNode::new("b", "B").pos([200., 0.])], &[]);
    let s = st.cam.to_screen(st.size, [0., 0.]);
    st.press(s, 1);
    st.moved([s[0] + 80., s[1] + 80.], true);
    st.release();
    assert_eq!(at(&st, "a"), [0., 0.]);
}

#[test]
fn flows_follow_the_edges_that_ask_for_them_even_across_a_rebuild() {
    let nodes = vec![NetNode::new("a", "A").pos([0., 0.]), NetNode::new("b", "B").pos([200., 0.]), NetNode::new("c", "C").pos([0., 200.])];
    let edges = [NetEdge::new("a", "b").flow(1.), NetEdge::new("a", "c"), NetEdge::new("b", "c").flow(0.)];
    let st = fixed(nodes, &edges);
    assert_eq!(st.flows.len(), 2);
    let links = &st.scene.topo.links;
    let ends: Vec<(u32, u32)> = st.flows.iter().map(|f| (links[f.link as usize].from, links[f.link as usize].to)).collect();
    assert_eq!(ends, vec![(0, 1), (1, 2)]);
    assert_eq!(st.flows[0].pulses, 3);
    assert_eq!(NetEdge::new("a", "b").flow(f32::NAN).flow, None);
    assert_eq!(NetEdge::new("a", "b").flow(4.).flow, Some(1.));
}

#[test]
fn pulses_are_one_to_three_and_evenly_spaced_moving_forward() {
    assert_eq!((pulses(0.), pulses(0.5), pulses(1.)), (1, 2, 3));
    let n = pulses(1.);
    let mut xs: Vec<f32> = (0..n).map(|j| pulse_at(0.1, j, n)).collect();
    xs.sort_by(f32::total_cmp);
    assert!((xs[1] - xs[0] - 1. / 3.).abs() < 1e-5 && (xs[2] - xs[1] - 1. / 3.).abs() < 1e-5);
    assert!(pulse_at(0.2, 0, 1) > pulse_at(0.1, 0, 1), "l'impulso avanza verso `to`");
    assert!((0. ..1.).contains(&pulse_at(7.9, 0, 1)));
}

#[test]
fn badges_ride_along_with_the_node_data() {
    let st = fixed(vec![NetNode::new("a", "A").pos([0., 0.]).badge(NetBadge::new("12").tone(Tone::Warn)), NetNode::new("b", "B").badge(NetBadge::dot(Tone::Ok))], &[]);
    assert_eq!(st.nodes[0].badge, Some(NetBadge { text: "12".into(), tone: Tone::Warn }));
    assert!(st.nodes[1].badge.as_ref().is_some_and(|b| b.text.is_empty() && b.tone == Tone::Ok));
}

#[test]
fn badge_text_meets_aa_on_float_in_every_theme() {
    use super::paint_flow::badge_ink;
    use crate::{presets, tokens::contrast};
    let tones = [Tone::Neutral, Tone::Accent, Tone::Highlight, Tone::Ok, Tone::Warn, Tone::Err, Tone::Info, Tone::Unknown];
    for t in [presets::athena(), presets::riftgate_mono()] {
        for p in [t.dark, t.light] {
            for tone in tones {
                let r = contrast(badge_ink(&p, tone), p.float);
                assert!(r >= 4.5, "{} {tone:?}: {r:.2}", t.name);
            }
        }
    }
}
