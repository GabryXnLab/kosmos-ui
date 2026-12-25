//! Time of the selection on 80,000 triangles, nothing is asserted:
//! `cargo run --release -p kosmos-scene-core --features examples --example misura_pick`.

use std::time::Instant;

use kosmos_scene_core::{Mesh, Node, Ray, Scene, UpAxis};

#[path = "../tests/it/shapes.rs"]
mod shapes;

use shapes::{Random, blob, soup};

fn main() {
    let mut random = Random(80);
    let mut scene = Scene::new(UpAxis::Z);
    let mesh = blob(&mut random, 200, 200);
    let shapes = [("blob", mesh), ("soup", soup(&mut random, 80_000))];
    let id = scene.add_mesh(Mesh::default()).expect("valid mesh");
    scene.add_node(Node { mesh: Some(id), ..Node::default() }).expect("valid node");
    for (name, mesh) in shapes {
        let triangles = mesh.triangle_count();
        let mut build = Vec::new();
        for _ in 0..5 {
            scene.set_mesh(id, mesh.clone()).expect("valid mesh");
            let start = Instant::now();
            scene.pick(Ray { origin: [50.0; 3], direction: [1.0, 0.0, 0.0] });
            build.push(start.elapsed());
        }
        build.sort();
        let (mut times, mut hits) = (Vec::new(), 0);
        for _ in 0..10_000 {
            let origin = random.point(1.0).normalize() * 5.0;
            let direction = (random.point(1.0) - origin).normalize();
            let ray = Ray { origin: origin.to_array(), direction: direction.to_array() };
            let start = Instant::now();
            hits += u32::from(scene.pick(ray).is_some());
            times.push(start.elapsed());
        }
        times.sort();
        let (p50, p95) = (times[5_000], times[9_500]);
        println!("{name}: {triangles} triangles, build {:?}, pick p50 {p50:?} p95 {p95:?}, {hits} hits", build[2]);
    }
}
