//! La pastiglia di attività: bersaglio più grande della pastiglia, nome accessibile, tocco.

use gpui_kit::prelude::*;
use gpui_kit::{Context, Modifiers, TestAppContext, VisualTestContext, Window, div, point, px};
use kosmos::inspect::{self, Role};
use kosmos::{ActivityPill, install, presets};

struct View {
    taps: u32,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div().size_full().flex().items_start().child(ActivityPill::new("forno", "Timer Forno", "12:40").on_click(move |_, _, cx| view.update(cx, |v, _| v.taps += 1)))
    }
}

#[gpui_kit::test]
fn activity_pill_target_name_and_tap(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let window = cx.add_window(|_, _| View { taps: 0 });
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);

    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    inspect::set_active(false);
    let n = nodes.iter().find(|n| n.probe.id.as_deref() == Some("forno")).unwrap_or_else(|| panic!("manca la pastiglia: {nodes:?}"));
    assert_eq!((n.probe.role, n.probe.label.as_deref(), n.probe.interactive), (Role::Pill, Some("Timer Forno, 12:40"), true));
    assert_eq!(n.bounds.size.height, px(48.));
    assert!(n.bounds.size.width >= px(48.), "{:?}", n.bounds);

    // Sopra i 32 px visibili, dentro i 48 del bersaglio.
    vcx.simulate_click(point(n.bounds.center().x, n.bounds.origin.y + px(2.)), Modifiers::default());
    view.update(&mut vcx, |v, _| assert_eq!(v.taps, 1));
}
