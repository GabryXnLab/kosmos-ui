//! P-10: aspetto e preferenze del sistema, scala del testo e alto contrasto sul tema globale.
use gpui_kit::component::theme::Theme as KitTheme;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use kosmos::{Kosmos, SystemOptions, follow_window_appearance, install_system, presets, set_accessibility};

#[gpui_kit::test]
fn forced_values_win_and_theme_derives_from_base(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        let o = SystemOptions { dark: Some(true), reduce_motion: Some(true), high_contrast: Some(false), text_scale: Some(1.25), ..Default::default() };
        install_system(presets::athena(), o, cx);
        let base = presets::athena();
        let k = Kosmos::get(cx);
        assert!(k.dark && cx.reduce_motion());
        assert_eq!(k.theme.type_scale.body.size, base.type_scale.body.size * 1.25);
        assert_eq!(k.theme.shape.control_h, base.shape.control_h * 1.25);
        assert_eq!(KitTheme::global(cx).font_size, k.theme.type_scale.body.size);
        // tornare a 1 e senza contrasto restituisce il tema dell'app, bit per bit
        set_accessibility(false, 1., cx);
        assert_eq!(Kosmos::get(cx).theme, base);
        set_accessibility(true, 1., cx);
        assert_eq!(Kosmos::get(cx).theme.dark, base.high_contrast().dark);
        assert_ne!(Kosmos::get(cx).theme.dark.fg, base.dark.fg);
    });
}

/// La finestra di prova nasce chiara: seguire il sistema porta il tema globale (scuro) al suo aspetto, senza riaprire;
/// con `dark` forzato la finestra non conta.
#[gpui_kit::test]
fn follow_window_appearance_aligns_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install_system(presets::athena(), SystemOptions { reduce_motion: Some(false), high_contrast: Some(false), text_scale: Some(1.), ..Default::default() }, cx);
    });
    let window = cx.add_window(|_, _| gpui_kit::Empty);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.update(follow_window_appearance);
    vcx.update(|_, cx| assert!(!Kosmos::get(cx).dark, "la finestra di prova è chiara"));

    vcx.update(|w, cx| {
        install_system(presets::athena(), SystemOptions { dark: Some(true), reduce_motion: Some(false), high_contrast: Some(false), text_scale: Some(1.), ..Default::default() }, cx);
        follow_window_appearance(w, cx);
        assert!(Kosmos::get(cx).dark);
    });
}
