//! A-19: pill cliccabile e freccia «indietro» di `PageHeader` misurano almeno `min_target`, anche in Mono.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Kosmos, PageHeader, Pill, Theme, install, presets};

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(PageHeader::new("Dettaglio").eyebrow("Materie").back("Materie", |_, _| {}))
            .child(Pill::new("filtro").id("pill-a19").on_click(|_, _, _| {}))
    }
}

fn misure(cx: &mut TestAppContext, theme: Theme) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(theme, true, cx);
    });
    let window = cx.add_window(|_, _| Vista);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let min = vcx.update(|_, cx| Kosmos::get(cx).theme.controls.min_target);
    let nodes = inspect::nodes();
    inspect::set_active(false);
    assert!(nodes.iter().any(|n| n.probe.role == Role::Pill) && nodes.iter().any(|n| n.probe.role == Role::Button), "mancano i nodi");
    let sotto: Vec<String> = nodes
        .iter()
        .filter(|n| n.probe.interactive && matches!(n.probe.role, Role::Button | Role::Pill))
        .filter(|n| n.bounds.size.height < min)
        .map(|n| format!("{:?} {:?} {:?}", n.probe.role, n.probe.label, n.bounds.size))
        .collect();
    assert!(sotto.is_empty(), "sotto {min:?}: {sotto:?}");
}

#[gpui_kit::test]
fn pill_and_back_meet_the_minimum_target_in_every_theme(cx: &mut TestAppContext) {
    let _g = crate::serial();
    misure(cx, presets::athena());
    misure(cx, presets::riftgate_mono());
}
