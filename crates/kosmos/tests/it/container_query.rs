//! `MasterDetail` sceglie il layout dal suo contenitore già al primo fotogramma (container query nativo), non dopo la sonda.
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px};
use kosmos::modules::{ListItem, MasterDetail};
use kosmos::{install, presets};

static LARGHEZZE: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());
struct Host {
    md: Entity<MasterDetail>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(500.)).h(px(600.)).child(self.md.clone())
    }
}

#[gpui_kit::test]
fn master_detail_in_contenitore_stretto_e_compatto_al_primo_fotogramma(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let detail = |_: &ListItem, _: &mut Window, _: &mut gpui_kit::App| -> AnyElement {
            let sonda = gpui_kit::canvas(|b, _, _| LARGHEZZE.lock().unwrap().push(f32::from(b.size.width)), |_, _, _, _| {}).size_full();
            div().w_full().h(px(40.)).child(sonda).into_any_element()
        };
        let md = cx.new(|cx| MasterDetail::new("md", vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta")], None, detail, window, cx));
        md.update(cx, |m, cx| {
            m.select("a", cx);
            m.open_detail(cx);
        });
        Host { md }
    });
    let _vcx = VisualTestContext::from_window(window.into(), cx);
    let prima = LARGHEZZE.lock().unwrap()[0];
    // Compatto: il dettaglio occupa il contenitore (500 px meno i margini); largo: solo la colonna destra dello Split.
    assert!(prima > 400., "layout largo al primo fotogramma in un contenitore di 500 px: dettaglio {prima} px");
}
