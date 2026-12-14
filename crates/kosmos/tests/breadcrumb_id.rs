//! Due `Breadcrumb` nella stessa finestra non condividono gli id delle voci (hover, focus, nodi dell'ispettore).

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::{Breadcrumb, Crumb, install, presets};

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let path = || [Crumb::new("a", "Su"), Crumb::new("b", "Giu"), Crumb::new("c", "Qui")];
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(Breadcrumb::new(path()))
            .child(Breadcrumb::new([Crumb::new("x", "Altro"), Crumb::new("y", "Fine")]))
            .child(Breadcrumb::new(path()).id("gemello"))
    }
}

#[gpui_kit::test]
fn le_voci_dei_percorsi_hanno_id_distinti(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let vista = cx.new(|_| Vista);
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(300.)));
    inspect::set_active(true);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let ids: Vec<String> = inspect::nodes().into_iter().filter(|n| n.probe.focusable).filter_map(|n| n.probe.id.map(|i| i.to_string())).collect();
    // 2 + 1 + 2 voci cliccabili (l'ultima di ogni percorso è la corrente).
    assert_eq!(ids.len(), 5, "{ids:?}");
    let mut uniq = ids.clone();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), ids.len(), "id duplicati: {ids:?}");
    inspect::set_active(false);
}
