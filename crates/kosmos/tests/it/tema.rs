//! Cambio di tema a caldo: `replace_theme` pubblica il tema nuovo senza toccare le scelte dell'utente.
use gpui_kit::component::theme::Theme as KitTheme;
use gpui_kit::TestAppContext;
use kosmos::{Kosmos, SystemOptions, install_system, presets, replace_theme};

#[gpui_kit::test]
fn replace_theme_keeps_appearance_and_accessibility(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        let o = SystemOptions { dark: Some(true), reduce_motion: Some(false), high_contrast: Some(true), text_scale: Some(1.25), ..Default::default() };
        install_system(presets::athena(), o, cx);
        let next = presets::respiro();
        replace_theme(next, cx);
        let k = Kosmos::get(cx);
        assert!(k.dark && k.high_contrast && k.text_scale == 1.25);
        assert_eq!(k.theme, next.high_contrast().scaled(1.25));
        assert_eq!(KitTheme::global(cx).font_size, k.theme.type_scale.body.size);
    });
}
