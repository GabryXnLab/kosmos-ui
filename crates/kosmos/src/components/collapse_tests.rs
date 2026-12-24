//! P-12: l'altezza a metà corsa sta fra chiusa e aperta, a fine corsa è quella del contenuto; con il movimento ridotto
//! è subito quella finale.
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, div, px};

use super::Collapsible;
use crate::components::motion::test_clock;
use crate::Kosmos;

struct Harness(bool);

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(200.)).child(
            div().debug_selector(|| "box".into()).child(
                Collapsible::new("c", self.0).child(div().h(px(20.))).content(div().h(px(100.))),
            ),
        )
    }
}

fn setup(cx: &mut TestAppContext, reduce: bool) -> (Entity<Harness>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let (view, vcx) = cx.add_window_view(|_, _| Harness(false));
    (view, vcx.clone())
}

fn height(vcx: &mut VisualTestContext) -> Pixels {
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    vcx.debug_bounds("box").expect("box disegnato").size.height
}

fn toggle(view: &Entity<Harness>, vcx: &mut VisualTestContext, open: bool) {
    vcx.update(|_, cx| view.update(cx, |h, cx| {
        h.0 = open;
        cx.notify();
    }));
}

#[gpui_kit::test]
fn height_is_between_closed_and_open_midway_and_full_at_the_end(cx: &mut TestAppContext) {
    let (view, mut vcx) = setup(cx, false);
    assert_eq!(height(&mut vcx), px(20.));
    let base = vcx.update(|_, cx| Kosmos::get(cx).theme.motion.base);
    test_clock::advance(Duration::ZERO);
    toggle(&view, &mut vcx, true);
    height(&mut vcx);
    test_clock::advance(base / 2);
    let mid = height(&mut vcx);
    assert!(mid > px(20.) && mid < px(120.), "a metà corsa {mid:?}");
    test_clock::advance(base + Duration::from_micros(20_000));
    assert_eq!(height(&mut vcx), px(120.));
    // Si richiude: a fine corsa resta l'intestazione.
    toggle(&view, &mut vcx, false);
    height(&mut vcx);
    test_clock::advance(base + Duration::from_micros(20_000));
    assert_eq!(height(&mut vcx), px(20.));
}

#[gpui_kit::test]
fn reduced_motion_jumps_to_the_final_height(cx: &mut TestAppContext) {
    let (view, mut vcx) = setup(cx, true);
    toggle(&view, &mut vcx, true);
    height(&mut vcx);
    assert_eq!(height(&mut vcx), px(120.));
}
