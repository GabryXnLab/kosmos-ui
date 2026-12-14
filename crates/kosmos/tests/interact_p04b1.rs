//! P-04b lotto 1: Switch, Checkbox, Segmented, Tabs, ChipGroup e Breadcrumb passano dal nucleo. Tab li raggiunge in
//! ordine di documento, Invio e Spazio li attivano, il disabilitato è fuori dalla tabulazione, l'ispettore dà
//! ruolo, etichetta e stato.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Breadcrumb, Checkbox, ChipGroup, Crumb, Segmented, Switch, Tabs, install, presets};

type Log = Rc<RefCell<Vec<String>>>;

struct Vista(Log);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let l = |name: &'static str| {
            let log = self.0.clone();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, _: &mut gpui_kit::App| log.borrow_mut().push(name.into())
        };
        let (s1, s2, s3, s4, s5) = (self.0.clone(), self.0.clone(), self.0.clone(), self.0.clone(), self.0.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(Switch::new("sw", true, "Notifiche").on_click(l("switch")))
            .child(Checkbox::new("cb", false, "Accetto").on_click(l("checkbox")))
            .child(Switch::new("sw-off", false, "Spento").enabled(false).on_click(l("disabled")))
            .child(Segmented::new("seg", ["Uno", "Due", "Tre"], 1).on_select(move |i, _, _| s1.borrow_mut().push(format!("seg{i}"))))
            .child(ChipGroup::new("chips", ["Alfa", "Beta"]).selected(["Beta"]).on_toggle(move |k, _, _| s2.borrow_mut().push(format!("chip-{k}"))))
            .child(
                Tabs::new("tabs", ["Prima", "Seconda"], 0)
                    .on_select(move |i, _, _| s3.borrow_mut().push(format!("tab{i}")))
                    .closable(move |i, _, _| s4.borrow_mut().push(format!("close{i}"))),
            )
            .child(
                Breadcrumb::new([Crumb::new("root", "Radice"), Crumb::new("cur", "Corrente")])
                    .on_click(move |id, _, _| s5.borrow_mut().push(format!("crumb-{id}"))),
            )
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
fn controlli_del_lotto_1_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let vista = cx.new(|_| Vista(log.clone()));
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);
    // Tab in ordine di documento: il disabilitato si salta; Invio e Spazio alternati attivano ognuno il suo.
    // Segmented, ChipGroup e Tabs sono gruppi con una sola fermata (il selezionato, P-05); le «x» restano fermate proprie.
    let ordine = ["switch", "checkbox", "seg1", "chip-Beta", "tab0", "close0", "close1", "crumb-root"];
    for (n, nome) in ordine.iter().enumerate() {
        vcx.simulate_keystrokes("tab");
        draw(&mut vcx);
        key(&mut vcx, if n % 2 == 0 { "enter" } else { "space" });
        assert_eq!(log.borrow().last().map(String::as_str), Some(*nome), "passo {n}: {:?}", log.borrow());
    }
    assert_eq!(log.borrow().len(), ordine.len(), "nessuna attivazione in più (il disabilitato e la voce corrente non scattano)");

    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let find = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).cloned().unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));

    let sw = find("sw");
    assert_eq!((sw.probe.role, sw.probe.text.as_deref(), sw.probe.checked, sw.probe.focusable), (Role::Switch, Some("Notifiche"), Some(true), true));
    let cb = find("cb");
    assert_eq!((cb.probe.role, cb.probe.text.as_deref(), cb.probe.checked), (Role::Checkbox, Some("Accetto"), Some(false)));
    let off = find("sw-off");
    assert!(off.probe.disabled && !off.probe.focusable, "{off:?}");
    vcx.simulate_click(off.bounds.center(), Modifiers::default());
    assert!(!log.borrow().contains(&"disabled".to_string()), "clic sul disabilitato");

    let seg1 = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Due")).expect("segmento");
    assert!(seg1.probe.role == Role::Tab && seg1.probe.selected && seg1.probe.focusable);
    let seg0 = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Uno")).expect("segmento");
    assert!(!seg0.probe.selected);
    let chip_b = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Beta")).expect("chip");
    assert!(chip_b.probe.role == Role::Toggle && chip_b.probe.selected);
    let tab0 = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Prima") && n.probe.role == Role::Tab).expect("scheda");
    assert!(tab0.probe.selected && tab0.probe.focusable);
    assert!(nodes.iter().any(|n| n.probe.role == Role::Button && n.probe.text.as_deref() == Some("Chiudi")), "la x delle schede ha nome");
    let crumb = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Radice")).expect("voce");
    assert!(crumb.probe.role == Role::Button && crumb.probe.focusable);

    // Clic del mouse: la x chiude senza selezionare la scheda.
    let before = log.borrow().len();
    let x = nodes.iter().filter(|n| n.probe.text.as_deref() == Some("Chiudi")).nth(1).expect("x seconda scheda");
    vcx.simulate_click(x.bounds.center(), Modifiers::default());
    assert_eq!(&log.borrow()[before..], ["close1"], "clic sulla x");
    inspect::set_active(false);
}
