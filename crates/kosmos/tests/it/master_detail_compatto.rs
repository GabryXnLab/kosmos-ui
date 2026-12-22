//! In compatto (una colonna alla volta) il dettaglio si apre per un gesto dell'utente, non per `select` dell'app:
//! una selezione iniziale non deve nascondere l'elenco (rev. RQ-15, punto 11).
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px};
use kosmos::modules::{ListItem, MasterDetail};
use kosmos::{install, presets};

static DETTAGLIO: std::sync::Mutex<u32> = std::sync::Mutex::new(0);
struct Host {
    md: Entity<MasterDetail>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(500.)).h(px(600.)).child(self.md.clone())
    }
}

#[gpui_kit::test]
fn select_programmatico_in_compatto_non_apre_il_dettaglio(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let detail = |_: &ListItem, _: &mut Window, _: &mut gpui_kit::App| -> AnyElement {
            *DETTAGLIO.lock().unwrap() += 1;
            div().w_full().h(px(40.)).into_any_element()
        };
        let md = cx.new(|cx| MasterDetail::new("md", vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta")], None, detail, window, cx));
        md.update(cx, |m, cx| m.select("a", cx));
        Host { md }
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    assert_eq!(*DETTAGLIO.lock().unwrap(), 0, "select() ha aperto il dettaglio in compatto: l'elenco è sparito");
    let md = window.read_with(&vcx, |h, _| h.md.clone()).unwrap();
    vcx.update(|_, cx| md.update(cx, |m, cx| m.open_detail(cx)));
    vcx.run_until_parked();
    assert!(*DETTAGLIO.lock().unwrap() > 0, "open_detail() non mostra il dettaglio in compatto");
}
