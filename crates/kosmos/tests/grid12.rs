//! `Grid` sceglie gli span dalla larghezza del contenitore (non della finestra), anche con più griglie nella stessa vista.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::modules::{Col, Grid, Sidebar};
use kosmos::{install, presets};

struct Tre;
impl Render for Tre {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let griglia = |id: &'static str, w: f32, a: &'static str, b: &'static str| {
            div().w(px(w)).child(
                Grid::new(id)
                    .cell(Col::new(div().h(px(20.)).debug_selector(move || a.into())).span(12).lg(7))
                    .cell(Col::new(div().h(px(20.)).debug_selector(move || b.into())).span(12).lg(5)),
            )
        };
        div()
            .w(px(1400.))
            .child(griglia("g1", 400., "a1", "b1"))
            .child(griglia("g2", 700., "a2", "b2"))
            .child(griglia("g3", 900., "a3", "b3"))
            .child(div().w(px(900.)).child(Sidebar::new("s1", px(280.)).aside(div().h(px(20.)).debug_selector(|| "aside".into())).main(div().h(px(20.)).debug_selector(|| "main".into()))))
            .child(div().w(px(500.)).child(Sidebar::new("s2", px(280.)).aside(div().h(px(20.)).debug_selector(|| "aside-s".into())).main(div().h(px(20.)).debug_selector(|| "main-s".into()))))
    }
}

#[gpui_kit::test]
fn gli_span_seguono_il_contenitore(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Tre);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1500.), px(900.)));
    for _ in 0..4 {
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
    }
    let mut b = |n: &'static str| vcx.debug_bounds(n).unwrap_or_else(|| panic!("manca {n}"));
    // 400 e 700 px: impilate, tutta la larghezza.
    for (a, c, w) in [("a1", "b1", 400.), ("a2", "b2", 700.)] {
        let (a, c) = (b(a), b(c));
        assert_eq!(a.origin.x, c.origin.x, "dovrebbero essere impilate a {w}");
        assert!(c.origin.y > a.origin.y);
        assert_eq!(f32::from(a.size.width), w);
    }
    // 900 px (lg): 7+5 affiancate, a ≈ 7/5 di b.
    let (a, c) = (b("a3"), b("b3"));
    assert_eq!(a.origin.y, c.origin.y, "7+5 dovrebbero stare sulla stessa riga a 900");
    let (wa, wc) = (f32::from(a.size.width), f32::from(c.size.width));
    // Con gutter g: colonna = (900 - 11 g) / 12; 7 col + 6 g, 5 col + 4 g.
    let g = 16.;
    let col = (900. - 11. * g) / 12.;
    assert!((wa - (7. * col + 6. * g)).abs() < 1., "a: {wa}");
    assert!((wc - (5. * col + 4. * g)).abs() < 1., "b: {wc}");
    // Sidebar: affiancata a 900, impilata a 500 (contenuto sotto metà).
    assert_eq!(b("aside").origin.y, b("main").origin.y);
    assert_eq!(f32::from(b("aside").size.width), 280.);
    assert!(b("main").origin.y == b("aside").origin.y && b("main").size.width > px(500.));
    assert!(b("main-s").origin.y > b("aside-s").origin.y, "sidebar a 500 deve impilare");
}
