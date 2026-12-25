mod anim;
mod camera;
mod gltf;
mod mailbox;
mod mesh;
mod pick;
mod rig;
mod scene;
mod shapes;

/// Within `tolerance` on every component.
#[track_caller]
fn assert_near<const N: usize>(found: [f64; N], expected: [f64; N], tolerance: f64) {
    let near = found.iter().zip(&expected).all(|(a, b)| (a - b).abs() <= tolerance);
    assert!(near, "{found:?} instead of {expected:?}");
}
