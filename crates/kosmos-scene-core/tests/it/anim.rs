use std::sync::Arc;

use kosmos_scene_core::{
    Aabb, Clip, Interpolation, Mesh, MeshId, Mixer, Model, Node, NodeId, Playback, Pose, PoseFrame, Scene, SceneError,
    SkinWeights, Track, TrackValues, UpAxis,
    glam::{DMat4, DVec3, Mat4},
    load_glb,
};
use serde_json::Value;

use crate::assert_near;

const MODEL: &[u8] = include_bytes!("../fixtures/modello.glb");
/// Written by `fixtures/three-anim.mjs`.
const THREE: &str = include_str!("../fixtures/modello.anim.json");

fn model() -> Model {
    load_glb(MODEL).expect("the fixture loads")
}

fn cases() -> Vec<Value> {
    let three: Value = serde_json::from_str(THREE).expect("valid JSON");
    three["cases"].as_array().expect("cases").clone()
}

fn text(value: &Value) -> &str {
    value.as_str().expect("a text")
}

fn number(value: &Value) -> f32 {
    value.as_f64().expect("a number") as f32
}

fn playback(fade_s: f32, looped: bool) -> Playback {
    Playback { fade_s, looped, ..Playback::default() }
}

fn named(scene: &Scene, name: &str) -> NodeId {
    scene.nodes().find(|(_, n)| &*n.name == name).expect("a node with this name").0
}

/// The scene posed as the operations of one case say.
fn play_case(model: &Model, case: &Value) -> Scene {
    let mut scene = model.scene.clone();
    let mut mixer = Mixer::new(&scene, model.clips.clone());
    let mut frame = PoseFrame::default();
    for op in case["ops"].as_array().expect("operations") {
        match text(&op[0]) {
            "play" => mixer.play(text(&op[1]), playback(number(&op[2]), op[3] == true)).expect("known clip"),
            "overlay" => {
                let takes: Vec<NodeId> = op[3].as_array().expect("takes").iter().map(|n| named(&scene, text(n))).collect();
                let (weight, fade) = (number(&op[4]), number(&op[5]));
                mixer.overlay(text(&op[1]), op[2].as_str(), &takes, weight, playback(fade, true)).expect("known clip");
            }
            _ => {
                mixer.advance(number(&op[1]), &mut frame);
            }
        }
    }
    scene.apply(&frame).expect("a good frame");
    scene
}

fn world(scene: &Scene) -> Vec<Option<DMat4>> {
    let mut world = Vec::new();
    scene.world_matrices(&mut world);
    world
}

fn skinned_nodes(scene: &Scene) -> Vec<(NodeId, &Node)> {
    scene.nodes().filter(|(_, n)| n.mesh.is_some() && n.skin.is_some()).collect()
}

#[test]
fn matches_three_in_every_case() {
    let model = model();
    let mut worst = 0.0_f64;
    for case in cases() {
        let name = text(&case["name"]);
        let scene = play_case(&model, &case);
        let skin = skinned_nodes(&scene)[0].1.skin.expect("a skin");
        let mut joints = Vec::new();
        scene.joint_matrices(skin, &world(&scene), &mut joints).expect("known skin");
        let expected = case["joints"].as_array().expect("joints");
        assert_eq!(joints.len(), expected.len(), "{name}");
        for (joint, (found, expected)) in joints.iter().zip(expected).enumerate() {
            for (i, value) in found.to_cols_array().iter().enumerate() {
                let off = (f64::from(*value) - expected[i].as_f64().expect("a number")).abs();
                worst = worst.max(off);
                assert!(off <= 1e-4, "{name}: joint {joint}, element {i} off by {off}");
            }
        }
        let morphs: Vec<&Node> = scene
            .nodes()
            .map(|(_, n)| n)
            .filter(|n| n.mesh.and_then(|m| scene.mesh(m)).is_some_and(|m| !m.morphs.is_empty()))
            .collect();
        let expected = case["morphs"].as_array().expect("morphs");
        assert_eq!(morphs.len(), expected.len(), "{name}");
        for (node, expected) in morphs.iter().zip(expected) {
            for (i, weight) in node.morph_weights.iter().enumerate() {
                let off = (f64::from(*weight) - expected[i].as_f64().expect("a number")).abs();
                assert!(off <= 1e-4, "{name}: weight {i} of {} off by {off}", node.name);
            }
        }
    }
    println!("largest difference from three: {worst:e}");
}

/// Every vertex, morphed and skinned, in the space of the scene.
fn deformed(scene: &Scene, node: &Node, world: &[Option<DMat4>]) -> Vec<[f64; 3]> {
    let mesh = scene.mesh(node.mesh.expect("a mesh")).expect("known mesh");
    let mut joints = Vec::new();
    scene.joint_matrices(node.skin.expect("a skin"), world, &mut joints).expect("known skin");
    let weights = mesh.skin.as_ref().expect("skin weights");
    let mut positions: Vec<DVec3> = mesh.positions.iter().map(|p| DVec3::from_array(p.map(f64::from))).collect();
    for (morph, weight) in mesh.morphs.iter().zip(&node.morph_weights) {
        for (&vertex, delta) in morph.vertices.iter().zip(&morph.positions) {
            positions[vertex as usize] += DVec3::from_array(delta.map(f64::from)) * f64::from(*weight);
        }
    }
    positions
        .iter()
        .enumerate()
        .map(|(vertex, p)| {
            let influences = weights.joints[vertex].into_iter().zip(weights.weights[vertex]);
            influences
                .map(|(j, w)| joints[usize::from(j)].as_dmat4().transform_point3(*p) * f64::from(w))
                .sum::<DVec3>()
                .to_array()
        })
        .collect()
}

#[test]
fn posed_bounds_hold_every_deformed_vertex_and_stay_near_their_measured_width() {
    let model = model();
    let mut widest = 0.0_f64;
    for case in cases() {
        let scene = play_case(&model, &case);
        let world = world(&scene);
        for (id, node) in skinned_nodes(&scene) {
            let found = scene.posed_bounds(id, &world).expect("a visible mesh");
            let vertices = deformed(&scene, node, &world);
            for v in &vertices {
                let inside = (0..3).all(|a| v[a] >= found.min[a] - 1e-5 && v[a] <= found.max[a] + 1e-5);
                assert!(inside, "{}: {v:?} out of {found:?}", case["name"]);
            }
            let truth = Aabb::from_points(vertices).expect("vertices");
            widest = widest.max(found.diagonal() / truth.diagonal());
        }
    }
    println!("widest box over the true one: {widest}");
    // Measured 2.74: in this model each vertex follows four of the five joints, so every joint box is nearly the whole
    // mesh, and the arm swings it far; with local weights the box is tighter.
    assert!(widest <= 2.8, "{widest}");
}

#[test]
fn posed_bounds_of_a_mesh_without_a_skin_follow_the_node_and_the_morphs() {
    let mut scene = Scene::new(UpAxis::Y);
    let mut mesh = Mesh::cuboid([0.0; 3], [2.0; 3]);
    mesh.morphs.push(kosmos_scene_core::MorphTarget {
        name: "up".into(),
        vertices: vec![0],
        positions: vec![[0.0, 4.0, 0.0]],
        normals: None,
    });
    let mesh = scene.add_mesh(mesh).expect("a good mesh");
    let node = Node { mesh: Some(mesh), pose: Pose::at([10.0, 0.0, 0.0]), morph_weights: vec![0.5], ..Node::default() };
    let id = scene.add_node(node).expect("a good node");
    let found = scene.posed_bounds(id, &world(&scene)).expect("a box");
    assert_near(found.min, [9.0, -1.0, -1.0], 1e-9);
    assert_near(found.max, [11.0, 3.0, 1.0], 1e-9);
    scene.set_visible(id, false).expect("known node");
    assert_eq!(scene.posed_bounds(id, &world(&scene)), None);
}

#[test]
fn a_removed_joint_leaves_its_vertices_in_the_bind_pose() {
    let mut scene = Scene::new(UpAxis::Y);
    let joint = scene.add_node(Node { pose: Pose::at([5.0, 0.0, 0.0]), ..Node::default() }).expect("a node");
    let identity = Mat4::IDENTITY.to_cols_array_2d();
    let skin = scene
        .add_skin(kosmos_scene_core::Skin { joints: vec![joint], inverse_bind: vec![identity] })
        .expect("a good skin");
    let mut mesh = Mesh::cuboid([0.0; 3], [2.0; 3]);
    let count = mesh.positions.len();
    // Influences on the only joint and on one the skin does not have.
    mesh.skin = Some(SkinWeights { joints: vec![[0, 7, 0, 0]; count], weights: vec![[0.5, 0.5, 0.0, 0.0]; count] });
    let mesh: MeshId = scene.add_mesh(mesh).expect("a good mesh");
    let body = scene.add_node(Node { mesh: Some(mesh), skin: Some(skin), ..Node::default() }).expect("a node");
    let found = scene.posed_bounds(body, &world(&scene)).expect("a box");
    assert!(found.min[0] <= 1.5 && found.max[0] >= 3.5, "{found:?}");
    scene.remove_node(joint).expect("known node");
    let found = scene.posed_bounds(body, &world(&scene)).expect("a box");
    assert_near(found.min, [-1.0; 3], 1e-9);
    assert_near(found.max, [1.0; 3], 1e-9);
    let mut joints = Vec::new();
    scene.joint_matrices(skin, &world(&scene), &mut joints).expect("known skin");
    assert_eq!(joints, [Mat4::IDENTITY]);
}

#[test]
fn apply_is_all_or_nothing_and_counts_only_changes() {
    let mut scene = Scene::new(UpAxis::Y);
    let a = scene.add_node(Node::default()).expect("a node");
    let gone = scene.add_node(Node::default()).expect("a node");
    scene.remove_node(gone).expect("known node");
    let revision = scene.revision();
    let mut frame = PoseFrame { poses: vec![(a, Pose::at([1.0, 0.0, 0.0]))], morphs: vec![(a, vec![0.5])], ..PoseFrame::default() };
    frame.morphs.push((gone, vec![0.0]));
    assert_eq!(scene.apply(&frame), Err(SceneError::UnknownNode(gone)));
    frame.morphs.pop();
    frame.morphs.push((a, vec![f32::NAN]));
    assert_eq!(scene.apply(&frame), Err(SceneError::NotFinite("morph weights")));
    assert_eq!((scene.revision(), scene.node(a).expect("there").pose), (revision, Pose::IDENTITY));
    frame.morphs.pop();
    scene.apply(&frame).expect("good");
    scene.apply(&frame).expect("good");
    assert_eq!(scene.revision(), revision + 1);
}

fn clip(name: &str, node: NodeId, times: &[f32], xs: &[f32]) -> Clip {
    let values = TrackValues::Position(xs.iter().map(|&x| [x, 0.0, 0.0]).collect());
    let track = Track { node, times: times.to_vec(), interpolation: Interpolation::Linear, values };
    Clip { name: name.into(), duration_s: times.last().copied().unwrap_or(0.0), tracks: vec![track] }
}

fn one_node() -> (Scene, NodeId) {
    let mut scene = Scene::new(UpAxis::Y);
    let node = scene.add_node(Node::default()).expect("a node");
    (scene, node)
}

fn x(frame: &PoseFrame) -> f64 {
    frame.poses[0].1.position[0]
}

#[test]
fn a_clip_that_does_not_loop_stays_on_its_last_key_and_then_nothing_moves() {
    let (scene, node) = one_node();
    let mut mixer = Mixer::new(&scene, vec![clip("go", node, &[0.0, 1.0], &[0.0, 2.0])]);
    let mut frame = PoseFrame::default();
    assert!(!mixer.advance(0.1, &mut frame), "nothing played yet");
    mixer.play("go", playback(0.0, false)).expect("known clip");
    assert!(mixer.advance(0.5, &mut frame));
    assert_near([x(&frame)], [1.0], 1e-9);
    assert!(!mixer.advance(2.0, &mut frame));
    assert_near([x(&frame)], [2.0], 1e-9);
    assert!(!mixer.advance(2.0, &mut frame));
    assert_near([x(&frame), frame.time_s], [2.0, 4.6], 1e-6);
}

#[test]
fn fades_and_overlays_end_and_weights_can_change() {
    let (scene, node) = one_node();
    let clips = vec![
        clip("hold", node, &[0.0], &[1.0]),
        clip("push", node, &[0.0, 1.0], &[0.0, 10.0]),
    ];
    let mut mixer = Mixer::new(&scene, clips);
    let mut frame = PoseFrame::default();
    mixer.play("hold", playback(0.2, true)).expect("known clip");
    assert!(mixer.advance(0.1, &mut frame), "fading in");
    assert_near([x(&frame)], [0.5], 1e-6);
    assert!(!mixer.advance(0.2, &mut frame), "a clip of one key, faded in");
    mixer.overlay("push", None, &[], 1.0, playback(0.0, false)).expect("known clip");
    assert!(mixer.advance(0.5, &mut frame));
    assert_near([x(&frame)], [6.0], 1e-6);
    mixer.set_overlay_weight("push", 0.5);
    mixer.set_overlay_weight("push", f32::NAN);
    mixer.set_overlay_weight("nobody", 1.0);
    assert!(mixer.advance(0.0, &mut frame));
    assert_near([x(&frame)], [3.5], 1e-6);
    mixer.stop_overlay("push", 1.0);
    assert!(mixer.advance(0.25, &mut frame), "fading out");
    assert_near([x(&frame)], [1.0 + 7.5 * 0.5 * 0.75], 1e-6);
    assert!(!mixer.advance(0.8, &mut frame));
    assert_near([x(&frame)], [1.0], 1e-9);
    for takes in [&[][..], &[node]] {
        mixer.overlay("push", None, takes, 1.0, playback(0.0, false)).expect("known clip");
        assert!(mixer.advance(0.5, &mut frame));
        assert_near([x(&frame)], [if takes.is_empty() { 6.0 } else { 5.0 }], 1e-6);
        assert!(!mixer.advance(5.0, &mut frame), "a gesture ends by itself");
        assert_near([x(&frame)], [1.0], 1e-9);
    }
    mixer.stop_overlay("nobody", 0.0);
}

#[test]
fn what_no_playing_clip_drives_goes_back_to_rest() {
    let (mut scene, a) = one_node();
    let b = scene.add_node(Node { pose: Pose::at([7.0, 0.0, 0.0]), ..Node::default() }).expect("a node");
    let mut mixer = Mixer::new(&scene, vec![clip("a", a, &[0.0], &[1.0]), clip("b", b, &[0.0], &[2.0])]);
    let mut frame = PoseFrame::default();
    mixer.play("b", playback(0.0, true)).expect("known clip");
    mixer.advance(0.1, &mut frame);
    mixer.play("a", playback(0.0, true)).expect("known clip");
    mixer.advance(0.1, &mut frame);
    let found: Vec<(NodeId, f64)> = frame.poses.iter().map(|(n, p)| (*n, p.position[0])).collect();
    assert_eq!(found, [(a, 1.0), (b, 7.0)]);
}

#[test]
fn odd_input_never_panics() {
    let (scene, node) = one_node();
    let mut broken = clip("broken", node, &[0.0, 1.0], &[0.0]);
    broken.duration_s = f32::NAN;
    let empty = clip("empty", node, &[], &[]);
    let still = clip("still", node, &[0.0], &[3.0]);
    let clips: Arc<[Clip]> = Arc::from(vec![broken, empty, still]);
    let mut mixer = Mixer::new(&scene, clips.clone());
    let mut frame = PoseFrame::default();
    let unknown = Err(SceneError::UnknownClip("no".into()));
    assert_eq!(mixer.play("no", Playback::default()), unknown);
    assert_eq!(mixer.overlay("still", Some("no"), &[], 1.0, Playback::default()), unknown);
    let bad = Playback { speed: f32::INFINITY, ..Playback::default() };
    assert_eq!(mixer.play("still", bad), Err(SceneError::NotFinite("playback")));
    let weight = mixer.overlay("still", None, &[], f32::NAN, Playback::default());
    assert_eq!(weight, Err(SceneError::NotFinite("overlay weight")));
    for name in ["broken", "empty", "still"] {
        mixer.play(name, playback(0.0, true)).expect("known clip");
        for dt in [f32::NAN, -1.0, f32::INFINITY, 0.0, 1e30] {
            mixer.advance(dt, &mut frame);
        }
    }
    assert_near([x(&frame)], [3.0], 1e-9);
    let mut buffer = Vec::new();
    let mut seen = 0;
    for clip in clips.iter() {
        clip.sample(f32::NAN, &mut buffer, |_, _| seen += 1);
    }
    assert_eq!(seen, 1, "only the track whose lengths agree");
}
