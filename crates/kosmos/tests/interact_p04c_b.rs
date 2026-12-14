//! P-04c lotto B: controlli di `components/` e `panels/` sul nucleo. Tab li raggiunge in ordine di documento, Invio e
//! Spazio li attivano, l'ispettore dà ruolo, etichetta e stato; `MenuTrigger` prende il focus e si apre da tastiera.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{ActionTile, CheckList, CheckRow, FlipCard, IconName, LegendChip, ObjectGroup, ObjectList, ObjectRow, RatingOption, RatingRow, Tone, install, menu_button, menu_item, presets};

type Log = Rc<RefCell<Vec<String>>>;

struct Vista(Log);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let l = |name: &'static str| {
            let log = self.0.clone();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, _: &mut gpui_kit::App| log.borrow_mut().push(name.into())
        };
        let (c1, c2, c3, c4, c5) = (self.0.clone(), self.0.clone(), self.0.clone(), self.0.clone(), self.0.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(ActionTile::new("tile", IconName::Plus, "Nuovo quiz").on_click(l("tile")))
            .child(LegendChip::new("Serie A").id("chip").on_click(l("legend")))
            .child(CheckList::new("cl", "Tutti").row(CheckRow::new("Riga uno", false)).on_toggle_all(move |v, _, _| c4.borrow_mut().push(format!("all-{v}"))).on_toggle(move |i, v, _, _| c1.borrow_mut().push(format!("check{i}-{v}"))))
            .child(RatingRow::new("rr", [RatingOption::new("Facile", "ok", Tone::Ok)]).on_pick(move |i, _, _| c2.borrow_mut().push(format!("rate{i}"))))
            .child(FlipCard::new("fc").label("Carta").on_flip(move |v, _, _| c3.borrow_mut().push(format!("flip{v}"))))
            .child(ObjectList::new("ol").group(ObjectGroup::new("g", "Gruppo").on_toggle(l("gruppo"))).on_add(l("aggiungi")))
            .child(ObjectRow::new("or").note("Riga oggetto").on_select(l("riga")))
            .child(menu_button("mb", (IconName::Ellipsis, "Altre azioni".into()), move |m, _, _| m.item(menu_item("Voce", None, None, { let c5 = c5.clone(); move |_, _| c5.borrow_mut().push("voce".into()) }))))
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
    draw(vcx);
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn controlli_del_lotto_b_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let vista = cx.new(|_| Vista(log.clone()));
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(700.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);
    let ordine = ["tile", "legend", "all-true", "check0-true", "rate0", "flip true", "gruppo", "aggiungi", "riga"];
    for (n, nome) in ordine.iter().enumerate() {
        vcx.simulate_keystrokes("tab");
        draw(&mut vcx);
        key(&mut vcx, if n % 2 == 0 { "enter" } else { "space" });
        let want = match *nome {
            "flip true" => "fliptrue",
            n => n,
        };
        assert_eq!(log.borrow().last().map(String::as_str), Some(want), "passo {n}: {:?}", log.borrow());
    }

    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let by_text = |t: &str| nodes.iter().find(|n| n.probe.text.as_deref() == Some(t)).cloned().unwrap_or_else(|| panic!("manca «{t}»: {nodes:?}"));
    for (text, role) in [("Nuovo quiz", Role::Button), ("Serie A", Role::Toggle), ("Riga uno", Role::Checkbox), ("Facile", Role::Button), ("Carta", Role::Button), ("Gruppo", Role::Button), ("Riga oggetto", Role::ListItem)] {
        let n = by_text(text);
        assert!(n.probe.role == role && n.probe.focusable, "{text}: {n:?}");
    }
    assert_eq!(by_text("Riga uno").probe.checked, Some(false));
    assert!(nodes.iter().any(|n| n.probe.role == Role::Button && n.probe.text.as_deref() == Some("Aggiungi una riga")), "riga aggiungi");
    inspect::set_active(false);

    // MenuTrigger: Tab lo raggiunge, Invio lo apre, Giù + Invio scelgono la voce.
    vcx.simulate_keystrokes("tab");
    draw(&mut vcx);
    key(&mut vcx, "enter");
    vcx.run_until_parked();
    key(&mut vcx, "down");
    key(&mut vcx, "enter");
    vcx.run_until_parked();
    assert_eq!(log.borrow().last().map(String::as_str), Some("voce"), "{:?}", log.borrow());
}
