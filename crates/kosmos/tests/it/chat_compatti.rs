//! P-16: in un `ChatMessage` i figli compatti (Pill, Button) hanno la larghezza naturale; testo, formule e `FigureCard`
//! riempiono la riga della bolla. L'app non avvolge nulla.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::{Button, ChatMessage, FigureCard, IconName, Pill, install, presets};

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).child(
            ChatMessage::assistant("m")
                .child(div().debug_selector(|| "testo".into()).child("Risposta"))
                .child(Pill::new("Bramanti").id("pill").icon(IconName::BookOpen))
                .child(Button::new("bottone", "Apri"))
                .child(div().debug_selector(|| "formula".into()).flex().justify_center().child("f(x)"))
                .child(div().debug_selector(|| "figura".into()).child(FigureCard::new("f").body_height(px(40.)))),
        )
    }
}

#[gpui_kit::test]
fn figli_compatti_naturali_figli_fluidi_a_riga_intera(cx: &mut TestAppContext) {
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
    let nw = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}")).bounds.size.width;
    let mut w = |s: &'static str| vcx.debug_bounds(s).unwrap().size.width;
    inspect::set_active(false);
    let riga = w("testo");
    assert!(riga > px(400.), "il testo riempie la riga: {riga:?}");
    assert!(nw("pill") < px(200.), "Pill di larghezza naturale: {:?}", nw("pill"));
    assert!(nw("bottone") < px(200.), "Button di larghezza naturale: {:?}", nw("bottone"));
    assert_eq!(w("formula"), riga);
    assert_eq!(w("figura"), riga);
}
