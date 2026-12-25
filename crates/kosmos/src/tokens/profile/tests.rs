use gpui_kit::px;

use super::RenderProfile;
use crate::presets;
use crate::{Elevation, Kosmos, Theme};

const ALL: [Elevation; 5] = [Elevation::Flat, Elevation::Card, Elevation::AccentGlow, Elevation::Float, Elevation::Modal];

fn themes() -> Vec<Theme> {
    [presets::athena(), presets::iris(), presets::riftgate_mono()].into_iter().flat_map(|t| [t, t.high_contrast()]).collect()
}

#[test]
fn full_is_the_theme_unchanged() {
    for t in themes() {
        assert_eq!(t.for_profile(RenderProfile::Full), t);
    }
}

#[test]
fn lite_has_no_large_shadow_glow_or_aura_and_keeps_shape_colour_and_motion() {
    for t in themes() {
        let l = t.for_profile(RenderProfile::Lite);
        for (full, p) in [(t.light, l.light), (t.dark, l.dark)] {
            for e in ALL {
                assert!(p.shadow(e, true).iter().all(|s| s.blur_radius <= px(2.)), "{e:?}");
            }
            assert!(p.shadow(Elevation::AccentGlow, true).is_empty() && p.shadow(Elevation::Card, true).is_empty());
            assert!(p.shadow_lift(Elevation::Card, true, 1.).is_empty());
            assert!(p.shadow_side(true).iter().chain(&p.shadow_side(false)).all(|s| s.blur_radius <= px(2.)));
            assert!(p.caret_glow().is_empty() && !p.ambient_motion() && p.aura == 0.);
            assert_eq!((p.bg, p.surface, p.accent, p.gradient_top), (full.bg, full.surface, full.accent, full.gradient_top));
        }
        assert!(!l.shape.card_shadow && l.motion.shimmer.is_zero());
        assert_eq!((l.shape.r_md, l.shape.r_lg, l.motion.base, l.motion.spin), (t.shape.r_md, t.shape.r_lg, t.motion.base, t.motion.spin));
    }
}

#[gpui_kit::test]
fn profile_survives_accessibility_changes_and_goes_back(cx: &mut gpui_kit::TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(presets::athena(), true, cx);
        let full = Kosmos::get(cx).theme;
        crate::set_render_profile(RenderProfile::Lite, cx);
        crate::set_accessibility(true, 1.25, cx);
        let k = Kosmos::get(cx);
        assert_eq!((k.profile, k.dark, k.high_contrast, k.text_scale), (RenderProfile::Lite, true, true, 1.25));
        assert!(!k.theme.shape.card_shadow && !k.palette().ambient_motion());
        crate::set_accessibility(false, 1., cx);
        crate::set_render_profile(RenderProfile::Full, cx);
        assert_eq!(Kosmos::get(cx).theme, full);
    });
}
