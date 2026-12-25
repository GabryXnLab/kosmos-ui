use kosmos_scene_core::{
    Camera, Hit, Material, Mesh, Node, NodeId, Pose, Projection, Ray, Scene, UpAxis,
    glam::{DQuat, DVec3},
};

use crate::{
    assert_near,
    shapes::{Random, blob, soup},
};

fn turned(random: &mut Random, position: [f64; 3], scale: [f64; 3]) -> Pose {
    let axis = random.point(1.0).normalize();
    let rotation = DQuat::from_axis_angle(axis, random.between(0.3, 2.8)).to_array();
    Pose { position, rotation, scale }
}

/// Every triangle of every node, in display space: the oracle shares nothing with the code under test.
struct BruteForce(Vec<(NodeId, u32, bool, [DVec3; 3])>);

impl BruteForce {
    fn new(scene: &Scene) -> Self {
        let mut matrices = Vec::new();
        scene.world_matrices(&mut matrices);
        let mut all = Vec::new();
        for (id, node) in scene.nodes() {
            let (true, Some(mesh), Some(matrix)) = (node.pickable, node.mesh, matrices[id.index()]) else { continue };
            let mesh = scene.mesh(mesh).expect("known mesh");
            // A scale of 0, own or inherited, leaves a matrix without inverse: the node is not picked.
            let parents = std::iter::successors(Some(node), |n| n.parent.and_then(|p| scene.node(p)));
            if parents.into_iter().any(|n| n.pose.scale.contains(&0.0)) {
                continue;
            }
            let both = node.material.and_then(|m| scene.material(m)).is_some_and(|m| m.double_sided);
            for (triangle, indices) in mesh.indices.as_chunks::<3>().0.iter().enumerate() {
                let mut p = [0, 1, 2].map(|i| {
                    let v = mesh.positions[indices[i] as usize].map(f64::from);
                    matrix.transform_point3(v.into())
                });
                // A mirrored triangle turns the other way round, but its outside is still outside.
                if matrix.determinant() < 0.0 {
                    p.swap(1, 2);
                }
                all.push((id, triangle as u32, both, p));
            }
        }
        Self(all)
    }

    fn pick(&self, ray: Ray) -> Option<(NodeId, u32, f64)> {
        let (origin, direction) = (DVec3::from(ray.origin), DVec3::from(ray.direction));
        let mut best: Option<(NodeId, u32, f64)> = None;
        for &(node, triangle, both, [a, b, c]) in &self.0 {
            let p = direction.cross(c - a);
            let det = (b - a).dot(p);
            if det.abs() < 1e-14 || (det < 0.0 && !both) {
                continue;
            }
            let s = origin - a;
            let q = s.cross(b - a);
            let (u, v, t) = (s.dot(p) / det, direction.dot(q) / det, (c - a).dot(q) / det);
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t >= 0.0 && best.is_none_or(|(_, _, d)| t < d) {
                best = Some((node, triangle, t));
            }
        }
        best
    }
}

/// Nodes of every kind the rule speaks of. Returns those that must and must not answer.
fn crowd(random: &mut Random) -> (Scene, Vec<NodeId>, Vec<NodeId>) {
    let mut scene = Scene::new(UpAxis::Z);
    scene.set_axis_scale([1.5, 0.7, 2.0]).expect("positive");
    let blob = scene.add_mesh(blob(random, 8, 12)).expect("valid mesh");
    let soup = scene.add_mesh(soup(random, 120)).expect("valid mesh");
    let cube = scene.add_mesh(Mesh::cuboid([0.0; 3], [1.0, 2.0, 0.5])).expect("valid mesh");
    let flat = Mesh {
        positions: vec![[0.0; 3], [1.0, 1.0, 1.0], [2.0, 2.0, 2.0], [0.5, 0.0, 0.0]],
        indices: vec![0, 1, 2, 0, 0, 3],
        ..Mesh::default()
    };
    let flat = scene.add_mesh(flat).expect("valid mesh");
    let empty = scene.add_mesh(Mesh::default()).expect("valid mesh");
    let both = scene.add_material(Material { double_sided: true, ..Material::default() }).expect("valid material");

    let mut node = |scene: &mut Scene, mesh, at: [f64; 3], scale: [f64; 3], edit: &dyn Fn(&mut Node)| {
        let mut node = Node { mesh: Some(mesh), pose: turned(random, at, scale), ..Node::default() };
        edit(&mut node);
        scene.add_node(node).expect("valid node")
    };
    let plain: &dyn Fn(&mut Node) = &|_| {};
    let root = node(&mut scene, blob, [0.0; 3], [1.0, 1.6, 0.5], plain);
    let child = node(&mut scene, cube, [2.5, 0.0, 0.0], [2.0, 0.6, 1.0], &|n| n.parent = Some(root));
    let mirrored = node(&mut scene, blob, [-3.0, 1.0, 0.0], [-1.2, 0.8, 1.0], plain);
    let open = node(&mut scene, soup, [0.0, 3.0, 1.0], [1.3, 1.0, 0.9], &|n| n.material = Some(both));
    let single = node(&mut scene, soup, [1.0, -3.0, -1.0], [1.0, 1.0, -1.4], plain);
    let hidden = node(&mut scene, cube, [0.0, 0.0, 3.0], [3.0; 3], &|n| n.visible = false);
    let under_hidden = node(&mut scene, blob, [0.0; 3], [1.0; 3], &|n| n.parent = Some(hidden));
    let deaf = node(&mut scene, blob, [0.0, 0.0, -3.0], [2.0; 3], &|n| n.pickable = false);
    let crushed = node(&mut scene, blob, [3.0, 3.0, 0.0], [1.0, 0.0, 1.0], plain);
    let under_crushed = node(&mut scene, cube, [0.0; 3], [1.0; 3], &|n| n.parent = Some(crushed));
    let degenerate = node(&mut scene, flat, [0.0; 3], [1.0; 3], &|n| n.material = Some(both));
    let nothing = node(&mut scene, empty, [0.0; 3], [1.0; 3], plain);
    let silent = vec![hidden, under_hidden, deaf, crushed, under_crushed, degenerate, nothing];
    (scene, vec![root, child, mirrored, open, single], silent)
}

#[test]
fn ten_thousand_rays_agree_with_every_triangle() {
    let mut random = Random(0x5c03);
    let (scene, heard, silent) = crowd(&mut random);
    let oracle = BruteForce::new(&scene);
    let mut hits = std::collections::BTreeMap::<NodeId, u32>::new();
    for i in 0..10_000 {
        // One ray in five starts among the objects.
        let origin = if i % 5 == 0 { random.point(3.0) } else { random.point(1.0).normalize() * 20.0 };
        let direction = (random.point(5.0) - origin).normalize();
        let ray = Ray { origin: origin.to_array(), direction: direction.to_array() };
        match (scene.pick(ray), oracle.pick(ray)) {
            (None, None) => {}
            (Some(found), Some((node, triangle, distance))) => {
                assert_eq!((found.node, found.triangle), (node, triangle), "ray {i}");
                assert!((found.distance - distance).abs() <= 1e-9 * (1.0 + distance), "ray {i}");
                assert_near(found.point, scene.to_data(ray.at(found.distance)), 1e-12);
                *hits.entry(found.node).or_default() += 1;
            }
            (found, expected) => panic!("ray {i}: {found:?} instead of {expected:?}"),
        }
    }
    // Without this the comparison could pass on rays that meet nothing.
    for node in heard {
        assert!(hits.get(&node).is_some_and(|n| *n > 100), "{node:?} in {hits:?}");
    }
    assert!(silent.iter().all(|n| !hits.contains_key(n)), "{hits:?}");
}

fn along_x(from: f64) -> Ray {
    Ray { origin: [from, 0.1, 0.2], direction: [1.0, 0.0, 0.0] }
}

fn cube_scene() -> (Scene, NodeId) {
    let mut scene = Scene::new(UpAxis::Z);
    let mesh = scene.add_mesh(Mesh::cuboid([0.0; 3], [2.0; 3])).expect("valid mesh");
    let node = scene.add_node(Node { mesh: Some(mesh), ..Node::default() }).expect("valid node");
    (scene, node)
}

fn distance(hit: Option<Hit>) -> Option<f64> {
    hit.map(|h| h.distance)
}

#[test]
fn a_back_face_answers_only_when_it_is_drawn() {
    let (mut scene, node) = cube_scene();
    assert_eq!(distance(scene.pick(along_x(-5.0))), Some(4.0));
    assert_eq!(scene.pick(along_x(0.0)), None, "from inside");
    assert_eq!(scene.pick(along_x(5.0)), None, "behind the origin");
    scene.set_pose(node, Pose { scale: [-1.0, 1.0, 1.0], ..Pose::IDENTITY }).expect("known node");
    assert_eq!(distance(scene.pick(along_x(-5.0))), Some(4.0), "a mirrored box is still seen from outside");
    assert_eq!(scene.pick(along_x(0.0)), None);
    let both = scene.add_material(Material { double_sided: true, ..Material::default() }).expect("valid material");
    scene.set_node_material(node, Some(both)).expect("known node");
    assert_eq!(distance(scene.pick(along_x(0.0))), Some(1.0));
    assert_eq!(distance(scene.pick(along_x(-5.0))), Some(4.0));
}

#[test]
fn ties_go_to_the_first_node_and_changes_reach_the_structure() {
    let (mut scene, first) = cube_scene();
    let twin = scene.node(first).expect("known node").clone();
    let mesh = twin.mesh.expect("cube");
    let second = scene.add_node(twin).expect("valid node");
    // The ray through the centre crosses the diagonal shared by two triangles.
    let centre = Ray { origin: [-5.0, 0.0, 0.0], direction: [1.0, 0.0, 0.0] };
    let hit = scene.pick(centre).expect("the box");
    assert_eq!(hit.node, first);
    let copy = scene.clone();
    scene.set_visible(first, false).expect("known node");
    assert_eq!(scene.pick(centre).map(|h| h.node), Some(second));

    scene.set_mesh(mesh, Mesh::cuboid([0.0; 3], [4.0; 3])).expect("valid mesh");
    assert_eq!(distance(scene.pick(centre)), Some(3.0));
    assert_eq!(distance(copy.pick(centre)), Some(4.0), "the clone keeps its mesh");

    let twice = Mesh { positions: vec![[0.0, -1.0, -1.0], [0.0, -1.0, 2.0], [0.0, 2.0, -1.0]], ..Mesh::default() };
    scene.set_mesh(mesh, Mesh { indices: [0, 1, 2].repeat(9), ..twice }).expect("valid mesh");
    assert_eq!(scene.pick(centre).map(|h| h.triangle), Some(0));
}

#[test]
fn a_click_answers_in_data_space() {
    let (mut scene, node) = cube_scene();
    scene.set_axis_scale([10.0, 1.0, 1.0]).expect("positive");
    let projection = Projection::Perspective { fov_y: 0.7 };
    let camera = Camera::look_at([-40.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], projection).expect("a view");
    let hit = scene.pick(camera.ray([400.0, 300.0], [800.0, 600.0])).expect("the box");
    assert_eq!(hit.node, node);
    assert_near(hit.point, [-1.0, 0.0, 0.0], 1e-12);
    assert!((hit.distance - 30.0).abs() < 1e-12);
}

/// Triangles whose boxes all have the same centre: no plane separates them.
fn nested(random: &mut Random, triangles: u32) -> Mesh {
    let mut mesh = Mesh::default();
    for i in 0..triangles {
        let [x, y, z] = [0; 3].map(|_| random.between(0.05, 1.5) as f32);
        let w = z * random.between(-1.0, 1.0) as f32;
        mesh.positions.extend([[-x, -y, -z], [x, y, z], [x, -y, w]]);
        mesh.indices.extend([3 * i, 3 * i + 1, 3 * i + 2]);
    }
    mesh
}

/// Triangles smaller and smaller towards a corner: every split leaves almost all of them on one side.
fn vanishing(random: &mut Random, triangles: u32) -> Mesh {
    let mut mesh = soup(random, triangles);
    for (i, triangle) in mesh.positions.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let size = f32::exp2(-16.0 * i as f32 / triangles as f32);
        triangle.iter_mut().flatten().for_each(|v| *v *= size);
    }
    mesh
}

#[test]
fn triangles_that_cannot_be_split_well_are_still_found() {
    let mut random = Random(0xdead);
    for (name, mesh) in [("nested", nested(&mut random, 600)), ("vanishing", vanishing(&mut random, 600))] {
        let mut scene = Scene::new(UpAxis::Z);
        let mesh = scene.add_mesh(mesh).expect("valid mesh");
        let both = scene.add_material(Material { double_sided: true, ..Material::default() }).expect("valid material");
        scene.add_node(Node { mesh: Some(mesh), material: Some(both), ..Node::default() }).expect("valid node");
        let oracle = BruteForce::new(&scene);
        let mut hits = 0;
        for i in 0..2_000 {
            let origin = random.point(1.0).normalize() * 5.0;
            let target = random.point(1.0) * f64::exp2(-12.0 * random.unit());
            let ray = Ray { origin: origin.to_array(), direction: (target - origin).normalize().to_array() };
            let found = scene.pick(ray).map(|h| (h.node, h.triangle));
            assert_eq!(found, oracle.pick(ray).map(|(node, triangle, _)| (node, triangle)), "{name}, ray {i}");
            hits += u32::from(found.is_some());
        }
        assert!(hits > 500, "{name}: {hits}");
    }
}
