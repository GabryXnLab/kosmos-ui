//! A-18: l'elenco di `MasterDetail` è una sola fermata di Tab (la riga selezionata); le frecce spostano il focus reale
//! e la selezione, Tab esce dall'elenco.

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::{Button, ListItem, MasterDetail, install, presets};

struct Vista(Entity<MasterDetail>);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().child(Button::new("prima", "Prima")).child(div().flex_1().child(self.0.clone())).child(Button::new("dopo", "Dopo"))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn key(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    vcx.executor().advance_clock(std::time::Duration::from_millis(600));
    draw(vcx);
}

fn focused(vcx: &mut VisualTestContext) -> String {
    draw(vcx);
    let mut v: Vec<String> = inspect::nodes().into_iter().filter(|n| n.probe.focused).filter_map(|n| n.probe.text.map(|t| t.to_string())).collect();
    v.dedup();
    assert!(v.len() <= 1, "più controlli a fuoco: {v:?}");
    v.into_iter().next().unwrap_or_default()
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn una_fermata_e_frecce(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let items = vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta"), ListItem::new("c", "Gamma"), ListItem::folder("F", "Cartella"), ListItem::new("x", "Xi").parent("F")];
        let md = cx.new(|cx| {
            let mut md = MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx);
            md.select("b", cx);
            md
        });
        gpui_kit::base::Root::new(cx.new(|_| Vista(md)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    key(&mut vcx, "tab");
    assert_eq!(focused(&mut vcx), "Prima");
    key(&mut vcx, "tab");
    assert_eq!(focused(&mut vcx), "Beta", "Tab entra sulla riga selezionata");
    key(&mut vcx, "tab");
    assert_eq!(focused(&mut vcx), "Dopo", "una sola fermata: il Tab dopo esce dall'elenco");
    key(&mut vcx, "shift-tab");
    assert_eq!(focused(&mut vcx), "Beta", "Maiusc+Tab rientra sulla selezionata");
    key(&mut vcx, "down");
    assert_eq!(focused(&mut vcx), "Gamma", "↓ sposta il focus reale");
    key(&mut vcx, "up");
    key(&mut vcx, "up");
    assert_eq!(focused(&mut vcx), "Alfa", "↑ sposta il focus reale");
    key(&mut vcx, "down");
    key(&mut vcx, "down");
    key(&mut vcx, "down");
    assert_eq!(focused(&mut vcx), "Cartella");
    let righe = |_: &mut VisualTestContext| inspect::nodes().iter().filter(|n| n.probe.role == kosmos::inspect::Role::ListItem).count();
    assert_eq!(righe(&mut vcx), 5);
    key(&mut vcx, "enter");
    assert_eq!(righe(&mut vcx), 4, "Invio chiude la cartella una volta sola");
    key(&mut vcx, "tab");
    assert_eq!(focused(&mut vcx), "Dopo");
    inspect::set_active(false);
}
