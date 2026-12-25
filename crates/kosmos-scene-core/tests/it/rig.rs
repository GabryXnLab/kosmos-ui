use kosmos_scene_core::{Aabb, CameraRig, Projection, StandardView, UpAxis, glam::DVec3};

use crate::assert_near;

const BOX: Aabb = Aabb { min: [-3.0, 1.0, -0.5], max: [2.0, 2.0, 4.0] };

#[test]
fn standard_views_look_along_the_named_axis() {
    use StandardView::*;
    let cases = [
        (UpAxis::Z, Front, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        (UpAxis::Z, Right, [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        (UpAxis::Z, Top, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        (UpAxis::Z, Bottom, [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
        (UpAxis::Y, Front, [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        (UpAxis::Y, Left, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        (UpAxis::Y, Back, [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        (UpAxis::Y, Top, [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]),
    ];
    for (up, view, forward, top) in cases {
        let mut rig = CameraRig::new(up);
        rig.set_view(view);
        let camera = rig.camera();
        assert_near(camera.forward(), forward, 1e-12);
        assert_near(camera.up(), top, 1e-12);
        let right = DVec3::from(camera.forward()).cross(camera.up().into());
        assert_near(camera.right(), right.to_array(), 1e-12);
    }
}

#[test]
fn framing_fills_the_viewport_without_cutting() {
    for projection in [Projection::Perspective { fov_y: 0.7 }, Projection::Orthographic { height: 1.0 }] {
        for view in [StandardView::Front, StandardView::Top, StandardView::Isometric] {
            for viewport in [[1280.0, 720.0], [400.0, 900.0]] {
                let mut rig = CameraRig::new(UpAxis::Z);
                rig.set_projection(projection);
                rig.set_view(view);
                rig.frame(&BOX, viewport[0] / viewport[1]);
                let camera = rig.camera();
                // Largest distance from the middle, 1 at the border.
                let filled = BOX.corners().iter().fold(0.0_f64, |most, c| {
                    let p = camera.project(*c, viewport).expect("in front").position;
                    most.max((2.0 * p[0] / viewport[0] - 1.0).abs()).max((2.0 * p[1] / viewport[1] - 1.0).abs())
                });
                assert!((0.8..=0.96).contains(&filled), "{projection:?} {view:?} {viewport:?}: {filled}");
            }
        }
    }
}

#[test]
fn a_single_point_can_be_framed() {
    for projection in [Projection::default(), Projection::Orthographic { height: 1.0 }] {
        let mut rig = CameraRig::new(UpAxis::Y);
        rig.set_projection(projection);
        rig.frame(&Aabb { min: [7.0; 3], max: [7.0; 3] }, 1.5);
        let p = rig.camera().project([7.0; 3], [300.0, 200.0]).expect("in front");
        assert_near(p.position, [150.0, 100.0], 1e-9);
    }
}

#[test]
fn the_orbit_stops_at_the_poles_and_keeps_the_distance() {
    let mut rig = CameraRig::new(UpAxis::Z);
    rig.set_target([1.0, 2.0, 3.0]);
    rig.orbit(1.0, 9.0);
    assert_near(rig.camera().forward(), [0.0, 0.0, -1.0], 1e-12);
    rig.orbit(0.3, -0.4);
    assert_near([DVec3::from(rig.camera().eye()).distance(rig.target().into())], [rig.distance()], 1e-12);
}

#[test]
fn panning_keeps_the_point_under_the_pointer() {
    for projection in [Projection::default(), Projection::Orthographic { height: 3.0 }] {
        let mut rig = CameraRig::new(UpAxis::Y);
        rig.set_projection(projection);
        let grabbed = rig.target();
        rig.pan([37.0, -21.0], 720.0);
        let p = rig.camera().project(grabbed, [1280.0, 720.0]).expect("in front");
        assert_near(p.position, [677.0, 339.0], 1e-9);
    }
}

#[test]
fn turning_the_look_leaves_the_eye_where_it_is() {
    let mut rig = CameraRig::new(UpAxis::Z);
    rig.set_view(StandardView::Front);
    let eye = rig.camera().eye();
    rig.turn(0.2, 0.1);
    let camera = rig.camera();
    assert_near(camera.eye(), eye, 1e-12);
    assert!(camera.forward()[0] < 0.0 && camera.forward()[2] > 0.0, "left and up: {:?}", camera.forward());
}

#[test]
fn walking_stays_on_the_ground() {
    let mut rig = CameraRig::new(UpAxis::Z);
    rig.set_view(StandardView::Front);
    rig.orbit(0.0, 0.6);
    let eye = rig.camera().eye();
    rig.walk(2.0, 1.0, 0.0);
    assert_near(rig.camera().eye(), [eye[0] + 1.0, eye[1] + 2.0, eye[2]], 1e-12);
}

#[test]
fn changing_projection_keeps_the_size_at_the_target() {
    let mut rig = CameraRig::new(UpAxis::Y);
    let before = rig.camera().units_per_pixel(rig.distance(), 720.0);
    rig.set_projection(Projection::Orthographic { height: 1.0 });
    assert_near([rig.camera().units_per_pixel(0.0, 720.0)], [before], 1e-12);
    rig.zoom(2.0);
    rig.set_projection(Projection::default());
    assert_near([rig.camera().units_per_pixel(rig.distance(), 720.0)], [before / 2.0], 1e-12);
}

#[test]
fn following_does_not_depend_on_the_frame_rate() {
    let mut slow = CameraRig::new(UpAxis::Z);
    let mut fast = slow;
    slow.track([4.0, 0.0, 0.0], 0.1);
    for _ in 0..10 {
        fast.track([4.0, 0.0, 0.0], 0.01);
    }
    assert_near(slow.target(), fast.target(), 1e-9);
    let steps = (0..1000).take_while(|_| fast.track([4.0, 0.0, 0.0], 0.016)).count();
    assert!(steps < 100, "it settles: {steps} steps");
    assert_eq!(fast.target(), [4.0, 0.0, 0.0]);
}

#[test]
fn a_change_of_view_takes_the_shorter_turn() {
    let mut from = CameraRig::new(UpAxis::Y);
    let mut to = from;
    from.set_angles(3.0, 0.0);
    to.set_angles(-3.0, 0.4);
    let half = CameraRig::between(&from, &to, 0.5).angles();
    assert_near([half[0].cos(), half[1]], [-1.0, 0.2], 1e-9);
    let end = CameraRig::between(&from, &to, 1.0).camera();
    assert_near(end.eye(), to.camera().eye(), 1e-9);
}
