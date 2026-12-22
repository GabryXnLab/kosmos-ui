//! `SectionNav` compatta: le voci vanno a capo invece di tagliarsi o scorrere.
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::panels::{SectionItem, SectionNav};
use kosmos::{install, presets};

struct Host(Entity<SectionNav>);
impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(260.)).child(div().debug_selector(|| "nav".into()).child(self.0.clone()))
    }
}

#[gpui_kit::test]
fn la_riga_compatta_va_a_capo_e_set_active_non_la_sposta(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, cx| {
        let items = ["Generale", "Aspetto", "Account", "Dati", "Avanzate", "Informazioni"].map(|l| SectionItem::new(l, l));
        Host(cx.new(|_| SectionNav::new("nav", items).compact_below(px(5000.))))
    });
    let nav = window.root(cx).unwrap().read_with(cx, |h, _| h.0.clone());
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(800.), px(600.)));
    let settle = |vcx: &mut VisualTestContext| {
        for _ in 0..4 {
            vcx.run_until_parked();
            vcx.update(|w, _| w.refresh());
        }
    };
    settle(&mut vcx);
    let before = vcx.debug_bounds("nav").expect("nav");
    assert!(before.size.width <= px(260.), "non deve uscire dal contenitore: {:?}", before.size);
    assert!(before.size.height > px(60.), "sei voci in 260 px devono andare su più righe: {:?}", before.size);
    nav.update(&mut vcx, |n, cx| assert!(n.set_active("Informazioni", cx)));
    settle(&mut vcx);
    assert_eq!(vcx.debug_bounds("nav").expect("nav"), before, "set_active non sposta la riga");
}
