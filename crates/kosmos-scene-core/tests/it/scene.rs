use std::f64::consts::FRAC_1_SQRT_2;

use kosmos_scene_core::{
    Anchor, Arrow, Image, ImageId, Layer, Material, Mesh, MeshId, Node, NodeId, Pose, Scene, SceneError, SceneToken, Tint,
    UpAxis,
};

use crate::assert_near;

/// A quarter turn around z.
const QUARTER: [f64; 4] = [0.0, 0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2];

/// A root turned by 90° at (10, 0, 0) and a child box one unit along the root's x.
fn arm() -> (Scene, MeshId, NodeId, NodeId) {
    let mut scene = Scene::new(UpAxis::Z);
    let mesh = scene.add_mesh(Mesh::cuboid([0.0; 3], [2.0, 1.0, 1.0])).expect("valid mesh");
    let root = scene
        .add_node(Node { pose: Pose { rotation: QUARTER, ..Pose::at([10.0, 0.0, 0.0]) }, ..Node::default() })
        .expect("valid node");
    let child = scene
        .add_node(Node { parent: Some(root), pose: Pose::at([1.0, 0.0, 0.0]), mesh: Some(mesh), ..Node::default() })
        .expect("valid node");
    (scene, mesh, root, child)
}

#[test]
fn a_child_moves_with_its_parent() {
    let (mut scene, _, root, child) = arm();
    let mut matrices = Vec::new();
    scene.world_matrices(&mut matrices);
    let at = |scene: &Scene, m: &[_]| scene.anchor_position(Anchor::Node(child, [0.0; 3]), m).expect("visible");
    assert_near(at(&scene, &matrices), [10.0, 1.0, 0.0], 1e-12);
    let bounds = scene.bounds().expect("one box");
    assert_near(bounds.min, [9.5, 0.0, -0.5], 1e-12);
    assert_near(bounds.max, [10.5, 2.0, 0.5], 1e-12);

    scene.set_pose(root, Pose::at([0.0, 0.0, 5.0])).expect("known node");
    scene.world_matrices(&mut matrices);
    assert_near(at(&scene, &matrices), [1.0, 0.0, 5.0], 1e-12);
}

#[test]
fn the_axis_scale_stretches_display_and_not_data() {
    let (mut scene, ..) = arm();
    scene.set_axis_scale([1.0, 10.0, 0.5]).expect("positive");
    let bounds = scene.bounds().expect("one box");
    assert_near(bounds.max, [10.5, 20.0, 0.25], 1e-12);
    assert_near(scene.to_data(bounds.max), [10.5, 2.0, 0.5], 1e-12);
    assert_eq!(scene.set_axis_scale([1.0, 0.0, 1.0]), Err(SceneError::NotPositive("axis scale")));
}

#[test]
fn hiding_or_removing_a_parent_takes_the_children() {
    let (mut scene, mesh, root, child) = arm();
    let label = scene.add_label(Anchor::Node(child, [0.0; 3]), "tip").expect("known node");
    scene.set_visible(root, false).expect("known node");
    assert_eq!(scene.bounds(), None);
    let mut matrices = Vec::new();
    scene.world_matrices(&mut matrices);
    assert_eq!(matrices, [None, None]);

    assert_eq!(scene.remove_mesh(mesh), Err(SceneError::MeshInUse(mesh, child)));
    scene.remove_node(root).expect("known node");
    assert_eq!(scene.nodes().count() + scene.labels().count(), 0);
    scene.remove_mesh(mesh).expect("free now");
    // Ids kept by the app do not become something else.
    let other = scene.add_node(Node::default()).expect("valid node");
    assert!(other != root && other != child);
    assert_eq!(scene.set_pose(child, Pose::IDENTITY), Err(SceneError::UnknownNode(child)));
    assert_eq!(scene.set_label_text(label, "x"), Err(SceneError::UnknownLabel(label)));
}

#[test]
fn the_revision_grows_only_when_something_changes() {
    let (mut scene, mesh, root, _) = arm();
    let start = scene.revision();
    let pose = scene.node(root).expect("known node").pose;
    scene.set_pose(root, pose).expect("known node");
    scene.set_visible(root, true).expect("known node");
    scene.set_layer("forces", Layer::default()).expect("empty");
    assert!(scene.set_pose(root, Pose::at([f64::NAN; 3])).is_err());
    assert!(scene.set_pose(root, Pose { rotation: [0.0; 4], ..pose }).is_err());
    assert_eq!(scene.revision(), start);
    scene.set_mesh(mesh, Mesh::cuboid([0.0; 3], [4.0; 3])).expect("known mesh");
    assert!(scene.revision() > start);
    assert_eq!(scene.mesh_bounds(mesh).map(|b| b.max), Some([2.0; 3]));
}

#[test]
fn a_clone_shares_the_triangles() {
    let (mut scene, mesh, ..) = arm();
    let sent = scene.clone();
    let shared = |a: &Scene, b: &Scene| std::sync::Arc::ptr_eq(a.mesh(mesh).expect("a"), b.mesh(mesh).expect("b"));
    assert!(shared(&scene, &sent));
    scene.set_mesh(mesh, Mesh::cuboid([0.0; 3], [1.0; 3])).expect("known mesh");
    assert!(!shared(&scene, &sent));
}

#[test]
fn layers_count_in_the_bounds_and_vanish_when_empty() {
    let mut scene = Scene::new(UpAxis::Z);
    let weight = Arrow { origin: [0.0, 0.0, 1.0], vector: [0.0, 0.0, -3.0], width_px: 2.0, tint: Tint::Token(SceneToken::Danger) };
    scene.set_layer("forces", Layer { arrows: vec![weight], ..Layer::default() }).expect("finite");
    assert_eq!(scene.bounds().map(|b| (b.min[2], b.max[2])), Some((-2.0, 1.0)));
    let broken = Layer { arrows: vec![Arrow { vector: [f64::INFINITY; 3], ..weight }], ..Layer::default() };
    assert_eq!(scene.set_layer("forces", broken), Err(SceneError::NotFinite("layer")));
    scene.set_layer("forces", Layer::default()).expect("empty");
    assert_eq!((scene.layers().count(), scene.bounds()), (0, None));
}

#[test]
fn references_from_elsewhere_are_refused() {
    let (other, mesh, root, _) = arm();
    let mut scene = Scene::new(UpAxis::Y);
    assert_eq!(scene.add_node(Node { mesh: Some(mesh), ..Node::default() }), Err(SceneError::UnknownMesh(mesh)));
    assert_eq!(scene.add_node(Node { parent: Some(root), ..Node::default() }), Err(SceneError::UnknownNode(root)));
    let image: ImageId = other.clone().add_image(Image::new([1, 1], vec![255; 4]).expect("one pixel"));
    let textured = Material { texture: Some(image), ..Material::default() };
    assert_eq!(scene.add_material(textured), Err(SceneError::UnknownImage(image)));
    assert!(Image::new([2, 2], vec![0; 15]).is_err());
}

#[test]
fn the_theme_decides_the_tokens_only() {
    let theme = |token| if token == SceneToken::Accent { [1, 2, 3, 255] } else { [0; 4] };
    assert_eq!(Tint::Token(SceneToken::Accent).resolve(theme), [1, 2, 3, 255]);
    assert_eq!(Tint::Srgb([9, 8, 7, 6]).resolve(theme), [9, 8, 7, 6]);
}
