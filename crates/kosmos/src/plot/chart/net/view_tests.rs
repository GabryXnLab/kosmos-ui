use std::time::Instant;

use super::camera::Camera;
use super::model::{NetEdge, NetEvent, NetNode};
use super::scene::Role;
use super::state::NetState;
use crate::Tone;

/// Grafo di prova: `n` nodi in 3 gruppi, un albero più archi trasversali, quattro stili.
fn graph(n: usize, per_node: usize) -> (Vec<NetNode>, Vec<NetEdge>) {
    let mut s: u64 = 0x2545_f491_4f6c_dd1d;
    let mut rnd = move || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) as usize
    };
    let nodes = (0..n).map(|i| NetNode::new(format!("n{i}"), format!("Nodo {i}")).group((i % 3) as u32).shape((i % 4) as u8).tone(Tone::Accent).size(6. + (i % 4) as f32)).collect();
    let mut edges: Vec<NetEdge> = (1..n).map(|i| NetEdge::new(format!("n{}", rnd() % i), format!("n{i}")).style((i % 4) as u8)).collect();
    while edges.len() < n * per_node {
        edges.push(NetEdge::new(format!("n{}", rnd() % n), format!("n{}", rnd() % n)).style((edges.len() % 4) as u8));
    }
    (nodes, edges)
}

fn settled(n: usize) -> NetState {
    let (nodes, edges) = graph(n, 2);
    let mut st = NetState::new(nodes, &edges);
    st.set_size([1000., 700.]);
    while st.tick() {}
    st.events.clear();
    st.prepare();
    st
}

fn screen_of(st: &NetState, i: usize) -> [f32; 2] {
    st.cam.to_screen(st.size, st.positions()[i])
}

#[test]
fn camera_zoom_keeps_the_point_under_the_cursor_and_fit_contains_everything() {
    let size = [800., 600.];
    let mut c = Camera { zoom: 0.7, pan: [30., -20.] };
    let at = [210., 340.];
    let w = c.to_world(size, at);
    c.zoom_at(size, at, 1.8);
    let back = c.to_screen(size, w);
    assert!((back[0] - at[0]).abs() < 1e-3 && (back[1] - at[1]).abs() < 1e-3);
    let pts = [[-500., -300.], [900., 250.], [10., 10.]];
    let f = Camera::fit(&pts, size, 40.);
    for p in pts {
        let s = f.to_screen(size, p);
        assert!(s[0] >= 40. - 0.01 && s[0] <= 760.01 && s[1] >= 40. - 0.01 && s[1] <= 560.01, "{s:?}");
    }
}

#[test]
fn fit_xy_leaves_more_room_on_the_sides_for_labels() {
    let size = [300., 600.];
    let pts = [[-100., -100.], [100., 100.], [0., 0.]];
    let f = Camera::fit_xy(&pts, size, [84., 48.]);
    for p in pts {
        let s = f.to_screen(size, p);
        assert!(s[0] >= 84. - 0.01 && s[0] <= 216.01 && s[1] >= 48. - 0.01 && s[1] <= 552.01, "{s:?}");
    }
}

#[test]
fn cold_layout_advances_in_frames_and_reports_unsaved_positions_once() {
    let (nodes, edges) = graph(300, 2);
    let mut st = NetState::new(nodes, &edges);
    st.set_size([1000., 700.]);
    let mut frames = 0;
    while st.tick() {
        frames += 1;
        assert!(frames < 10_000);
    }
    let moved: Vec<_> = st.events.iter().filter_map(|e| if let NetEvent::Moved(m) = e { Some(m) } else { None }).collect();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].len(), 300);
    assert!(moved[0].iter().all(|(_, p, pinned)| p[0].is_finite() && !pinned));
    st.events.clear();
    assert!(!st.tick() && st.events.is_empty());
}

#[test]
fn hit_test_finds_the_node_under_the_mouse_and_misses_empty_space() {
    let mut st = settled(200);
    let i = 57;
    let s = screen_of(&st, i);
    st.moved(s, false);
    assert_eq!(st.scene.hovered(), Some(i));
    assert_eq!(st.events.last(), Some(&NetEvent::Hover(Some("n57".into()))));
    st.events.clear();
    st.moved(s, false);
    assert!(st.events.is_empty(), "stesso nodo: nessun evento ripetuto");
    st.moved([-5000., -5000.], false);
    assert_eq!(st.scene.hovered(), None);
    assert_eq!(st.events, vec![NetEvent::Hover(None)]);
}

#[test]
fn hover_lights_the_neighbourhood_and_dims_the_rest() {
    let mut st = settled(200);
    let i = (0..200).max_by_key(|&i| st.scene.topo.neighbors(i).len()).unwrap_or(0);
    let s = screen_of(&st, i);
    st.moved(s, false);
    st.prepare();
    let plan = &st.scene.plan;
    let role = |k: usize| plan.nodes.iter().find(|d| d.i as usize == k).map(|d| d.role);
    assert_eq!(role(i), Some(Role::Hover));
    for &j in st.scene.topo.neighbors(i) {
        if let Some(r) = role(j as usize) {
            assert_eq!(r, Role::Neighbor);
        }
    }
    assert!(plan.nodes.iter().any(|d| d.role == Role::Dim));
    let lit: usize = (0..4).map(|s| plan.segs[s * 2 + 1].len()).sum();
    assert!(lit > 0 && lit <= st.scene.topo.neighbors(i).len());
    assert!(plan.labels.iter().any(|&k| plan.nodes[k as usize].i as usize == i));
}

#[test]
fn clicks_select_and_double_clicks_open_without_moving_the_node() {
    let mut st = settled(120);
    let before = st.positions()[10];
    let s = screen_of(&st, 10);
    st.press(s, 1);
    st.release();
    assert_eq!(st.events, vec![NetEvent::Select(vec!["n10".into()])]);
    st.events.clear();
    st.press(s, 2);
    st.release();
    assert_eq!(st.events, vec![NetEvent::Open("n10".into())]);
    assert_eq!(st.positions()[10], before);
}

#[test]
fn dragging_a_node_pins_it_and_reports_the_new_position() {
    let mut st = settled(150);
    st.events.clear();
    let s = screen_of(&st, 5);
    st.press(s, 1);
    let to = [s[0] + 90., s[1] - 40.];
    st.moved([s[0] + 20., s[1]], true);
    st.moved(to, true);
    st.release();
    let want = st.cam.to_world(st.size, to);
    assert_eq!(st.positions()[5], want);
    let [NetEvent::Moved(m)] = st.events.as_slice() else { panic!("{:?}", st.events) };
    assert_eq!(m.as_slice(), [("n5".into(), want, true)]);
    while st.tick() {}
    assert_eq!(st.positions()[5], want, "il fissato non si muove più");
}

#[test]
fn background_drag_pans_and_wheel_zooms_around_the_cursor() {
    let mut st = settled(100);
    let at = [500., 350.];
    let w = st.cam.to_world(st.size, at);
    st.wheel(at, 3.);
    assert!(st.cam.zoom > 0.);
    let back = st.cam.to_screen(st.size, w);
    assert!((back[0] - at[0]).abs() < 1e-2);
    let before = st.cam.pan;
    st.press([2., 2.], 1);
    st.moved([22., -8.], true);
    st.release();
    assert!(st.events.iter().all(|e| !matches!(e, NetEvent::Select(_))));
    assert!((st.cam.pan[0] - before[0] - 20.).abs() < 1e-3 && (st.cam.pan[1] - before[1] + 10.).abs() < 1e-3);
    st.press([2., 2.], 2);
    assert!(st.cam.zoom > 0.);
}

#[test]
fn new_nodes_keep_the_existing_ones_in_place() {
    let mut st = settled(200);
    let before = st.positions().to_vec();
    let (mut nodes, mut edges) = graph(200, 2);
    nodes.push(NetNode::new("nuovo", "Nuovo").group(1));
    edges.push(NetEdge::new("n3", "nuovo"));
    st.replace(nodes, &edges);
    st.events.clear();
    while st.tick() {}
    let moved: f32 = before.iter().zip(st.positions()).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).sum::<f32>() / 200.;
    assert!(moved < 7., "spostamento medio {moved}");
    let [NetEvent::Moved(m)] = st.events.as_slice() else { panic!("{:?}", st.events) };
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].0, "nuovo");
}

#[test]
fn level_of_detail_labels_few_nodes_when_far_and_more_when_close() {
    let mut st = settled(500);
    let far = st.scene.plan.labels.len();
    assert!(far > 0 && far < 40, "{far}");
    let at = [500., 350.];
    st.wheel(at, 14.);
    st.prepare();
    let near = st.scene.plan.labels.len();
    assert!(near >= far);
    // Più vicino: solo i nodi in vista sono nel piano (ritaglio).
    assert!(st.scene.plan.nodes.len() < 500);
    assert!(st.scene.plan.labels.len() <= 160);
}

#[test]
fn the_plan_reuses_its_buffers_between_frames() {
    let mut st = settled(500);
    st.prepare();
    let caps = (st.scene.plan.nodes.capacity(), st.scene.plan.labels.capacity(), st.scene.plan.segs.iter().map(Vec::capacity).collect::<Vec<_>>());
    for _ in 0..5 {
        st.prepare();
    }
    let now = (st.scene.plan.nodes.capacity(), st.scene.plan.labels.capacity(), st.scene.plan.segs.iter().map(Vec::capacity).collect::<Vec<_>>());
    assert_eq!(caps, now);
}

/// Misura (release): `cargo test -p kosmos --release net_view_timing -- --ignored --nocapture`.
/// Il disegno vero (percorsi e testo nella GPU) non si misura qui: serve una finestra. Si misura tutto ciò che lo
/// precede: piano del fotogramma (ritaglio, livelli di dettaglio, lotti), nodo sotto il mouse, passo di disposizione.
#[test]
#[ignore]
fn net_view_timing() {
    for (n, per) in [(500, 2), (2_000, 3), (10_000, 3)] {
        let (nodes, edges) = graph(n, per);
        let mut st = NetState::new(nodes, &edges);
        st.set_size([1280., 800.]);
        let t = Instant::now();
        while st.tick() {}
        let cold = t.elapsed();
        let min = |mut f: Box<dyn FnMut()>| {
            let mut best = std::time::Duration::MAX;
            for _ in 0..15 {
                let t = Instant::now();
                for _ in 0..20 {
                    f();
                }
                best = best.min(t.elapsed() / 20);
            }
            best.as_secs_f64() * 1e3
        };
        let st = std::cell::RefCell::new(st);
        st.borrow_mut().prepare();
        let fit = min(Box::new(|| st.borrow_mut().prepare()));
        let hover = st.borrow().positions()[n / 2];
        let local = st.borrow().cam.to_screen([1280., 800.], hover);
        st.borrow_mut().moved(local, false);
        let lit = min(Box::new(|| st.borrow_mut().prepare()));
        st.borrow_mut().wheel([640., 400.], 12.);
        let close = min(Box::new(|| st.borrow_mut().prepare()));
        let (vis, segs) = {
            let s = st.borrow();
            (s.scene.plan.nodes.len(), s.scene.plan.segs.iter().map(Vec::len).sum::<usize>())
        };
        let mut k = 0;
        let hit = min(Box::new(|| {
            k = (k + 37) % 1000;
            st.borrow_mut().moved([k as f32 + 100., 300.], false);
        }));
        eprintln!("n={n} archi={}: freddo {:.0} ms; piano a vista intera {fit:.3} ms, col nodo sotto il mouse {lit:.3} ms, ingrandito ({vis} nodi, {segs} archi) {close:.3} ms; nodo sotto il mouse {:.1} µs", edges.len(), cold.as_secs_f64() * 1e3, hit * 1e3);
    }
}

#[gpui_kit::test]
fn mouse_move_over_a_node_in_a_window_lights_it_and_its_neighbours(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::{point, px};
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (nodes, edges) = graph(40, 2);
    let (view, vcx) = cx.add_window_view(|_, _| super::NetGraph::new().graph(nodes, edges));
    for _ in 0..200 {
        vcx.run_until_parked();
        vcx.update(|w, _| w.refresh());
    }
    let (at, origin) = view.read_with(vcx, |g, _| (screen_of(&g.st, 5), g.bounds.origin));
    vcx.simulate_mouse_move(point(origin.x + px(at[0]), origin.y + px(at[1])), None, gpui_kit::Modifiers::default());
    assert_eq!(view.read_with(vcx, |g, _| g.st.scene.hovered()), Some(5));
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |g, _| g.st.scene.plan.nodes.iter().any(|d| d.role == Role::Neighbor)));
}

mod rotella {
    use gpui_kit::prelude::*;
    use gpui_kit::{Context, Entity, IntoElement, Modifiers, Render, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, VisualTestContext, Window, div, point, px, size};

    use super::{graph, NetNode, NetEdge};
    use crate::plot::chart::net::{NetGraph, NetWheel};
    use crate::{ScrollArea, install, presets};

    struct Pagina {
        net: Entity<NetGraph>,
        handle: ScrollHandle,
    }
    impl Render for Pagina {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let area = ScrollArea::new("rotella-area")
                .handle(&self.handle)
                .child(div().h(px(300.)).w_full().flex_none().debug_selector(|| "grafo".into()).child(self.net.clone()))
                .child(div().h(px(1500.)).w_full().flex_none());
            div().w(px(600.)).h(px(400.)).child(area)
        }
    }

    fn apri(cx: &mut TestAppContext, wheel: Option<NetWheel>) -> (Entity<NetGraph>, ScrollHandle, VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(presets::athena(), true, cx);
        });
        let (nodes, edges): (Vec<NetNode>, Vec<NetEdge>) = graph(12, 1);
        let handle = ScrollHandle::new();
        let (net, h) = (cx.new(|_| match wheel {
            Some(w) => NetGraph::new().graph(nodes.clone(), edges.clone()).wheel(w),
            None => NetGraph::new().graph(nodes.clone(), edges.clone()),
        }), handle.clone());
        let n = net.clone();
        let window = cx.add_window(move |_, _| Pagina { net: n, handle: h });
        let vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(700.), px(500.)));
        vcx.run_until_parked();
        (net, handle, vcx)
    }

    fn gira(vcx: &mut VisualTestContext, ctrl: bool) {
        let at = vcx.debug_bounds("grafo").expect("grafo disegnato").center();
        let modifiers = Modifiers { control: ctrl, ..Default::default() };
        vcx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(-100.))), modifiers, ..Default::default() });
        vcx.run_until_parked();
    }

    #[gpui_kit::test]
    fn ctrl_zoom_la_rotella_semplice_scorre_il_genitore_e_con_ctrl_zooma(cx: &mut TestAppContext) {
        let (net, h, mut vcx) = apri(cx, Some(NetWheel::CtrlZoom));
        assert!(vcx.read(|cx| net.read(cx).st.auto_fit));
        gira(&mut vcx, false);
        assert!(vcx.read(|cx| net.read(cx).st.auto_fit), "la rotella semplice non cambia la scala");
        assert!(h.offset().y < px(-10.), "scorre il genitore: {:?}", h.offset());
        let y = h.offset().y;
        gira(&mut vcx, true);
        assert!(!vcx.read(|cx| net.read(cx).st.auto_fit), "con Ctrl zooma");
        assert_eq!(h.offset().y, y, "con Ctrl il genitore non scorre");
    }

    #[gpui_kit::test]
    fn il_default_zooma_senza_modificatori_e_off_non_zooma_mai(cx: &mut TestAppContext) {
        let (net, h, mut vcx) = apri(cx, None);
        gira(&mut vcx, false);
        assert!(!vcx.read(|cx| net.read(cx).st.auto_fit));
        assert_eq!(h.offset().y, px(0.), "con Zoom il genitore non vede la rotella");
        let (net, h, mut vcx) = apri(cx, Some(NetWheel::Off));
        gira(&mut vcx, true);
        assert!(vcx.read(|cx| net.read(cx).st.auto_fit));
        assert!(h.offset().y < px(-10.));
    }
}

#[test]
fn new_data_during_a_pan_does_not_stop_it() {
    let mut st = settled(100);
    let before = st.cam.pan;
    st.press([2., 2.], 1);
    st.moved([12., 2.], true);
    let (nodes, edges) = graph(100, 2);
    st.replace(nodes, &edges);
    st.moved([22., 2.], true);
    assert!((st.cam.pan[0] - before[0] - 20.).abs() < 1e-3, "{:?} {:?}", before, st.cam.pan);
}

#[test]
fn new_data_during_a_node_drag_keeps_the_same_node_in_hand() {
    let mut st = settled(100);
    let s = screen_of(&st, 5);
    st.press(s, 1);
    st.moved([s[0] + 20., s[1]], true);
    // Dati dal vivo: un nodo in più in testa rinumera tutti gli altri.
    let (mut nodes, edges) = graph(100, 2);
    nodes.insert(0, NetNode::new("nuovo", "Nuovo"));
    st.replace(nodes, &edges);
    st.events.clear();
    let to = [s[0] + 90., s[1] - 40.];
    st.moved(to, true);
    let want = st.cam.to_world(st.size, to);
    st.release();
    assert_eq!(st.positions()[6], want);
    assert!(st.events.contains(&NetEvent::Moved(vec![("n5".into(), want, true)])), "{:?}", st.events);
}

#[test]
fn a_dragged_node_removed_by_new_data_ends_the_drag() {
    let mut st = settled(100);
    let s = screen_of(&st, 99);
    st.press(s, 1);
    st.moved([s[0] + 20., s[1]], true);
    let (nodes, edges) = graph(50, 2);
    st.replace(nodes, &edges);
    st.events.clear();
    st.moved([s[0] + 40., s[1]], true);
    st.release();
    assert!(st.events.iter().all(|e| !matches!(e, NetEvent::Moved(_) | NetEvent::Select(_))), "{:?}", st.events);
}
