use gpui_kit::{hsla, transparent_black};

use super::mix;

#[test]
fn mix_ends_middle_and_clamp() {
    let (a, b) = (hsla(0., 0., 0., 1.), hsla(0., 0., 1., 1.));
    assert_eq!(mix(a, b, 0.).to_rgb().r, 0.);
    assert!((mix(a, b, 1.).to_rgb().r - 1.).abs() < 1e-4);
    assert!((mix(a, b, 0.5).to_rgb().r - 0.5).abs() < 1e-4);
    assert!((mix(a, b, 2.).to_rgb().r - 1.).abs() < 1e-4);
    assert_eq!(mix(a, b, -1.).to_rgb().r, 0.);
}

#[test]
fn mix_from_transparent_keeps_target_tint() {
    let c = hsla(0.6, 0.5, 0.5, 0.8);
    let (m, c) = (mix(transparent_black(), c, 0.5).to_rgb(), c.to_rgb());
    assert!((m.r - c.r).abs() < 1e-4 && (m.b - c.b).abs() < 1e-4);
    assert!((m.a - c.a * 0.5).abs() < 1e-4);
}

#[test]
fn shadow_side_projects_toward_the_center_without_negative_spread() {
    use gpui_kit::px;
    for th in [crate::presets::athena(), crate::presets::riftgate_mono()] {
        for p in [&th.dark, &th.light] {
            for (left, sign) in [(true, 1.), (false, -1.)] {
                let v = p.shadow_side(left);
                assert!(!v.is_empty());
                for sh in &v {
                    assert!(sh.offset.x * sign >= px(0.) && sh.offset.y == px(0.), "{} left={left}", th.name);
                    assert!(sh.spread_radius >= px(0.));
                }
                let far = v.last().unwrap();
                assert!(far.offset.x.abs() >= px(8.), "l'ombra lontana deve staccarsi dal bordo");
            }
        }
    }
}
