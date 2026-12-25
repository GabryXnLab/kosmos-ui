use kosmos_scene_core::{Camera, Projection, glam::{DVec3, DVec4}};

use crate::assert_near;

const VIEWPORT: [f64; 2] = [1280.0, 720.0];

fn cameras() -> [Camera; 2] {
    [Projection::Perspective { fov_y: 0.7 }, Projection::Orthographic { height: 9.0 }]
        .map(|p| Camera::look_at([4.0, -6.0, 5.0], [0.5, 0.2, 1.0], [0.0, 0.0, 1.0], p).expect("valid view"))
}

#[test]
fn the_target_is_in_the_middle_and_up_is_up() {
    for camera in cameras() {
        let p = camera.project([0.5, 0.2, 1.0], VIEWPORT).expect("in front");
        assert_near(p.position, [640.0, 360.0], 1e-9);
        let above = camera.project([0.5, 0.2, 2.0], VIEWPORT).expect("in front");
        assert!(above.position[1] < 360.0, "a higher point is higher on screen");
        assert_near([above.position[0]], [640.0], 1e-9);
    }
}

#[test]
fn a_ray_goes_back_through_the_projected_point() {
    for camera in cameras() {
        for point in [[0.5, 0.2, 1.0], [2.0, 1.5, -1.0], [-3.0, 0.0, 0.3], [1.0, -2.0, 2.0]] {
            let p = camera.project(point, VIEWPORT).expect("in front");
            let ray = camera.ray(p.position, VIEWPORT);
            assert_near([DVec3::from(ray.direction).length()], [1.0], 1e-12);
            let along = (DVec3::from(point) - DVec3::from(ray.origin)).dot(ray.direction.into());
            assert_near(ray.at(along), point, 1e-9);
        }
    }
}

/// The renderer uses the matrices, labels and picking use `project`: they must agree.
#[test]
fn the_matrices_give_the_same_place_as_project() {
    for camera in cameras() {
        let matrix = camera.projection_matrix(VIEWPORT[0] / VIEWPORT[1]) * camera.view_matrix();
        let mut last = f64::INFINITY;
        for point in [[2.6, -4.0, 3.5], [0.5, 0.2, 1.0], [-3.0, 4.0, -2.0]] {
            let clip = matrix * DVec4::from((DVec3::from(point), 1.0));
            let ndc = clip / clip.w;
            let expected = camera.project(point, VIEWPORT).expect("in front").position;
            assert_near([(ndc.x + 1.0) * 640.0, (1.0 - ndc.y) * 360.0], expected, 1e-9);
            assert!(ndc.z > 0.0 && ndc.z < 1.0 && ndc.z < last, "reversed depth: {} after {last}", ndc.z);
            last = ndc.z;
        }
    }
}

#[test]
fn behind_the_eye_there_is_nothing() {
    let [perspective, _] = cameras();
    assert_eq!(perspective.project([8.0, -12.0, 9.0], VIEWPORT), None);
}

#[test]
fn one_pixel_is_one_pixel_at_every_depth() {
    for camera in cameras() {
        for depth in [2.0, 20.0, 200.0] {
            let point = DVec3::from(camera.eye()) + DVec3::from(camera.forward()) * depth;
            let step = DVec3::from(camera.right()) * camera.units_per_pixel(depth, VIEWPORT[1]);
            let p = camera.project((point + step).to_array(), VIEWPORT).expect("in front");
            assert_near(p.position, [641.0, 360.0], 1e-9);
        }
    }
}

#[test]
fn a_view_without_direction_is_refused() {
    let p = Projection::default();
    assert_eq!(Camera::look_at([1.0; 3], [1.0; 3], [0.0, 1.0, 0.0], p), None);
    assert_eq!(Camera::look_at([0.0; 3], [0.0, 3.0, 0.0], [0.0, 1.0, 0.0], p), None);
}
