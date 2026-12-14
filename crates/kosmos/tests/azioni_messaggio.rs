//! AD-05: le azioni di un messaggio vanno a capo in un contenitore stretto: nessun figlio esce dal bordo destro.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::{Button, IconName, MessageAction, MessageActions, install, presets};

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(300.)).debug_selector(|| "contenitore".into()).child(
            MessageActions::new()
                .lead(Button::new("a", "Salva nel quaderno"))
                .lead(Button::new("b", "Rivedi"))
                .lead(Button::new("c", "Vedi come codice"))
                .action(MessageAction::new("copia", IconName::Copy, "copia"))
                .trail(div().child("12:30")),
        )
    }
}

#[gpui_kit::test]
fn azioni_a_capo_nessun_figlio_oltre_il_contenitore(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(700.)));
    vcx.run_until_parked();
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    let cont = vcx.debug_bounds("contenitore").unwrap();
    inspect::set_active(false);
    for id in ["a", "b", "c", "copia"] {
        let n = nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}"));
        assert!(n.bounds.right() <= cont.right(), "{id} esce dal contenitore: {:?} > {:?}", n.bounds.right(), cont.right());
    }
}
