//! P-04c lotto B: `TreeView` con sezioni. Tab raggiunge l'intestazione di sezione (controllo del nucleo) e poi l'albero
//! (un solo tab stop: la tastiera delle righe è del contenitore), Invio e Spazio chiudono e aprono la sezione, Giù
//! seleziona la riga e Invio la apre; l'ispettore vede le intestazioni con ruolo e nome.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{TreeEvent, TreeItem, TreeSection, TreeView, install, presets};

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

#[gpui_kit::test]
fn albero_con_sezioni_da_tastiera(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let view = cx.new(|_| {
        TreeView::new("t")
            .items(vec![TreeItem::new("a", "Alfa"), TreeItem::new("b", "Beta"), TreeItem::new("c", "Gamma")])
            .sections(vec![TreeSection::new("s0", "Prime", "a"), TreeSection::new("s1", "Seconde", "c")])
    });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(view.clone(), window, cx));
    let vcx = &mut VisualTestContext::from_window(window.into(), cx);
    let events: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = events.clone();
    let _sub = vcx.update(|_, cx| {
        cx.subscribe(&view, move |_, e: &TreeEvent, _| match e {
            TreeEvent::Open(id) => log.borrow_mut().push(format!("open-{id}")),
            TreeEvent::Select(ids) => log.borrow_mut().push(format!("select-{}", ids.join(","))),
            TreeEvent::Toggle { id, open } => log.borrow_mut().push(format!("toggle-{id}-{open}")),
            _ => {}
        })
    });
    vcx.simulate_resize(size(px(400.), px(400.)));
    vcx.update(|w, _| w.activate_window());
    draw(vcx);
    draw(vcx);
    inspect::set_active(true);
    draw(vcx);
    let nodes = inspect::nodes();
    for t in ["PRIME", "SECONDE"] {
        let n = nodes.iter().find(|n| n.probe.text.as_deref() == Some(t)).unwrap_or_else(|| panic!("manca {t}: {nodes:?}"));
        assert!(n.probe.role == Role::Button && n.probe.focusable, "{n:?}");
    }
    inspect::set_active(false);

    // Tab → intestazione «Prime» (l albero non è un tab stop se non con Maiusc+Tab dal basso); Invio la chiude, Spazio la riapre.
    vcx.simulate_keystrokes("tab");
    draw(vcx);
    key(vcx, "enter");
    assert_eq!(events.borrow().as_slice(), ["toggle-s0-false"], "Invio chiude la sezione");
    key(vcx, "space");
    assert_eq!(events.borrow().as_slice(), ["toggle-s0-false", "toggle-s0-true"], "Spazio la riapre");

    // Maiusc+Tab → albero: Giù seleziona la prima riga, Invio la apre.
    vcx.simulate_keystrokes("shift-tab");
    draw(vcx);
    key(vcx, "down");
    key(vcx, "enter");
    let ev = events.borrow().clone();
    assert!(ev.iter().any(|e| e.starts_with("select-")) && ev.iter().any(|e| e.starts_with("open-")), "eventi: {ev:?}");
}
