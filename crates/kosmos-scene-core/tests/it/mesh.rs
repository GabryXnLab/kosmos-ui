use kosmos_scene_core::{Mesh, MorphTarget, Scene, SceneError, SkinWeights, UpAxis, glam::Vec3};

fn quad() -> Mesh {
    Mesh {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        indices: vec![0, 1, 2, 0, 2, 3],
        ..Mesh::default()
    }
}

#[test]
fn the_faces_of_a_box_look_outwards() {
    let center = Vec3::new(1.0, 2.0, 3.0);
    let mesh = Mesh::cuboid(center.to_array(), [2.0, 4.0, 6.0]);
    let normals = mesh.normals.as_ref().expect("flat normals");
    assert_eq!(mesh.triangle_count(), 12);
    let mut area = 0.0;
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.positions[i as usize]));
        let face = (b - a).cross(c - a);
        area += face.length() / 2.0;
        assert!(face.dot(a - center) > 0.0, "clockwise face {t:?}");
        assert!(face.normalize().distance(normals[t[0] as usize].into()) < 1e-6);
    }
    assert_eq!(area, 88.0);
    let bounds = mesh.bounds().expect("not empty");
    assert_eq!((bounds.min, bounds.max), ([0.0, 0.0, 0.0], [2.0, 4.0, 6.0]));
}

#[test]
fn smooth_normals_weigh_the_area_and_survive_flat_triangles() {
    let mut mesh = quad();
    // A large wall along the edge 0-1, and a triangle without area on a vertex of its own.
    mesh.positions.extend([[0.0, 0.0, 3.0], [1.0, 0.0, 3.0], [9.0, 9.0, 9.0]]);
    mesh.indices.extend([0, 4, 5, 0, 5, 1, 6, 6, 6]);
    let normals = mesh.smooth_normals();
    assert_eq!(normals[2], [0.0, 0.0, 1.0]);
    assert_eq!(normals[6], [0.0, 0.0, 1.0]);
    // Vertex 1: one face of the quad (area ½ along z), one of the wall (area 3/2 along y).
    assert!(Vec3::from(normals[1]).distance(Vec3::new(0.0, 3.0, 1.0).normalize()) < 1e-6, "{:?}", normals[1]);
}

#[test]
fn the_scene_adds_the_missing_normals() {
    let mut scene = Scene::new(UpAxis::Z);
    let id = scene.add_mesh(quad()).expect("valid");
    assert_eq!(scene.mesh(id).and_then(|m| m.normals.clone()), Some(vec![[0.0, 0.0, 1.0]; 4]));
}

#[test]
fn a_broken_mesh_is_refused_with_its_reason() {
    let refused = |change: fn(&mut Mesh)| {
        let mut mesh = quad();
        change(&mut mesh);
        Scene::new(UpAxis::Y).add_mesh(mesh).expect_err("must be refused")
    };
    assert_eq!(refused(|m| m.indices.truncate(5)), SceneError::PartialTriangle(5));
    assert_eq!(refused(|m| m.indices[4] = 4), SceneError::IndexOutOfRange { index: 4, vertices: 4 });
    assert_eq!(refused(|m| m.positions[2][1] = f32::NAN), SceneError::NotFinite("positions"));
    assert_eq!(
        refused(|m| m.colors = Some(vec![[0; 4]; 3])),
        SceneError::LengthMismatch { attribute: "colors", found: 3, expected: 4 }
    );
    assert_eq!(
        refused(|m| m.skin = Some(SkinWeights { joints: vec![[0; 4]; 4], weights: vec![] })),
        SceneError::LengthMismatch { attribute: "skin weights", found: 0, expected: 4 }
    );
    assert_eq!(
        refused(|m| {
            m.morphs = vec![MorphTarget { vertices: vec![7], positions: vec![[0.0; 3]], ..MorphTarget::default() }]
        }),
        SceneError::IndexOutOfRange { index: 7, vertices: 4 }
    );
}
