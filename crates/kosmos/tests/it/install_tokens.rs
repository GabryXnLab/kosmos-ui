//! `install_tokens` mette il global senza toccare il tema di gpui-component, e `set_dark` lo rispetta.
use gpui_kit::component::theme::Theme as KitTheme;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use kosmos::{Kosmos, install, install_tokens, presets, set_dark};

#[gpui_kit::test]
fn install_tokens_leaves_component_theme_alone(cx: &mut TestAppContext) {
    // Aggiornamento a parte: gpui-kit dà un nome al proprio font di sistema alla fine di quello che ha eseguito `init`.
    cx.update(gpui_kit::init);
    let (before, family) = cx.update(|cx| {
        let t = KitTheme::global(cx);
        let before = (t.colors.background, t.radius);
        install_tokens(presets::riftgate_mono(), true, cx);
        assert!(Kosmos::get(cx).dark);
        let t = KitTheme::global(cx);
        assert_eq!((t.colors.background, t.radius), before);
        (before, t.font_family.clone())
    });
    let window = cx.add_window(|_, _| gpui_kit::Empty);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.update(|w, cx| set_dark(false, w, cx));
    cx.update(|cx| {
        assert!(!Kosmos::get(cx).dark);
        let t = KitTheme::global(cx);
        assert_eq!((t.colors.background, t.radius), before);
        assert_eq!(t.font_family, family);
    });
}

#[gpui_kit::test]
fn install_syncs_component_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::riftgate_mono(), true, cx);
        assert_eq!(KitTheme::global(cx).radius, presets::riftgate_mono().shape.r_md);
    });
}
