//! Popover e HoverCard: ribaltamento vicino al bordo, Esc, ritardi dai token Motion.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::{Align, HoverCard, Placement, Popover, install, presets};

/// Innesco 100x30 a `top`; contenuto alto 200 px.
struct Harness {
    top: f32,
    placement: Placement,
    hover: bool,
    left: f32,
    initial: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let trigger = div().w(px(100.)).h(px(30.)).debug_selector(|| "innesco".into());
        let content = |_: &mut Window, _: &mut gpui_kit::App| div().w(px(120.)).h(px(200.)).debug_selector(|| "contenuto".into());
        let el = if self.hover {
            HoverCard::new("hc", trigger, content).placement(self.placement).align(Align::Start).into_any_element()
        } else {
            Popover::new("pop").trigger(trigger).content(content).placement(self.placement).open_initially(self.initial).into_any_element()
        };
        div().size_full().child(div().absolute().left(px(self.left)).top(px(self.top)).child(el))
    }
}

fn setup(cx: &mut TestAppContext, h: Harness) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| h);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(800.), px(600.)));
    vcx.run_until_parked();
    draw(&mut vcx);
    vcx
}

fn draw(vcx: &mut VisualTestContext) {
    vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        window.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn popover_sits_below_when_there_is_room(cx: &mut TestAppContext) {
    let mut vcx = setup(cx, Harness { top: 100., placement: Placement::Bottom, hover: false, left: 100., initial: true });
    let (t, c) = (vcx.debug_bounds("innesco").unwrap(), vcx.debug_bounds("contenuto").expect("aperto"));
    assert!(c.top() >= t.bottom(), "{t:?} {c:?}");
}

#[gpui_kit::test]
fn popover_flips_above_near_the_bottom_edge(cx: &mut TestAppContext) {
    let mut vcx = setup(cx, Harness { top: 540., placement: Placement::Bottom, hover: false, left: 100., initial: true });
    let (t, c) = (vcx.debug_bounds("innesco").unwrap(), vcx.debug_bounds("contenuto").expect("aperto"));
    assert!(c.bottom() <= t.top(), "non ribaltato: {t:?} {c:?}");
}

#[gpui_kit::test]
fn popover_flips_to_the_left_near_the_right_edge(cx: &mut TestAppContext) {
    // innesco a x 200..300 in una finestra di 360: a destra restano 60 px, a sinistra 200
    let mut vcx = setup(cx, Harness { top: 100., placement: Placement::Right, hover: false, left: 200., initial: true });
    vcx.simulate_resize(size(px(360.), px(600.)));
    vcx.run_until_parked();
    draw(&mut vcx);
    let (t, c) = (vcx.debug_bounds("innesco").unwrap(), vcx.debug_bounds("contenuto").unwrap());
    assert!(c.right() <= t.left(), "non ribaltato: {t:?} {c:?}");
}

#[gpui_kit::test]
fn escape_closes_the_popover(cx: &mut TestAppContext) {
    let mut vcx = setup(cx, Harness { top: 100., placement: Placement::Bottom, hover: false, left: 100., initial: false });
    assert!(vcx.debug_bounds("contenuto").is_none());
    let on = vcx.debug_bounds("innesco").unwrap().center();
    vcx.simulate_click(on, Default::default());
    draw(&mut vcx);
    assert!(vcx.debug_bounds("contenuto").is_some(), "il clic non apre");
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);
    assert!(vcx.debug_bounds("contenuto").is_none(), "Esc non chiude");
}

#[gpui_kit::test]
fn hover_card_waits_for_the_token_delays(cx: &mut TestAppContext) {
    let m = presets::athena().motion;
    let mut vcx = setup(cx, Harness { top: 100., placement: Placement::Bottom, hover: true, left: 100., initial: false });
    let on = vcx.debug_bounds("innesco").unwrap().center();
    vcx.simulate_mouse_move(on, None, Default::default());
    vcx.executor().advance_clock(m.hover_open / 2);
    vcx.run_until_parked();
    draw(&mut vcx);
    assert!(vcx.debug_bounds("contenuto").is_none(), "aperta troppo presto");
    vcx.executor().advance_clock(m.hover_open);
    vcx.run_until_parked();
    draw(&mut vcx);
    assert!(vcx.debug_bounds("contenuto").is_some(), "non si apre dopo il ritardo");

    vcx.simulate_mouse_move(point(px(700.), px(500.)), None, Default::default());
    vcx.executor().advance_clock(m.hover_close / 2);
    vcx.run_until_parked();
    draw(&mut vcx);
    assert!(vcx.debug_bounds("contenuto").is_some(), "chiusa senza tolleranza");
    vcx.executor().advance_clock(m.hover_close);
    vcx.run_until_parked();
    draw(&mut vcx);
    assert!(vcx.debug_bounds("contenuto").is_none(), "non si chiude");
}
