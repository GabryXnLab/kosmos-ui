//! Margini sicuri: il contenuto rientra, il fondo no; annidati non si sommano; cambiano a caldo.

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Bounds, Context, Edges, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{SafeArea, install, presets, set_safe_insets};

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        SafeArea::new()
            .size_full()
            .flex()
            .flex_col()
            .debug_selector(|| "fondo".into())
            .child(div().flex_1().w_full().debug_selector(|| "esterno".into()).child(SafeArea::new().size_full().child(div().size_full().debug_selector(|| "interno".into()))))
    }
}

fn bounds(vcx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    vcx.debug_bounds(name).unwrap_or_else(|| panic!("manca {name}"))
}

/// `(alto, destra, basso, sinistra)` di `name` rispetto a una finestra 400 × 600.
fn gaps(vcx: &mut VisualTestContext, name: &'static str) -> [Pixels; 4] {
    let b = bounds(vcx, name);
    [b.top(), px(400.) - b.right(), px(600.) - b.bottom(), b.left()]
}

#[gpui_kit::test]
fn i_margini_rientrano_il_contenuto(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| Vista), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(600.)));
    vcx.run_until_parked();

    let zero = [px(0.); 4];
    assert_eq!(gaps(&mut vcx, "interno"), zero, "senza margini nulla cambia");

    for (top, right, bottom, left) in [(30., 0., 0., 0.), (0., 20., 0., 0.), (0., 0., 40., 0.), (0., 0., 0., 10.), (30., 20., 40., 10.), (0., 0., 0., 0.)] {
        let insets = Edges { top: px(top), right: px(right), bottom: px(bottom), left: px(left) };
        vcx.update(|w, cx| set_safe_insets(insets, w, cx));
        vcx.run_until_parked();
        let expected = [px(top), px(right), px(bottom), px(left)];
        assert_eq!(gaps(&mut vcx, "fondo"), zero, "il fondo resta a tutto schermo");
        assert_eq!(gaps(&mut vcx, "esterno"), expected);
        assert_eq!(gaps(&mut vcx, "interno"), expected, "annidata non somma");
    }
}
