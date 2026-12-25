//! Componenti da tocco (notifica, controllo rapido, tastiera): nome accessibile, ruolo, bersaglio minimo ed eventi.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, Point, Pixels, Render, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Node, Role};
use kosmos::touch::keyboard::{ITALIAN, KeyboardEvent, LONG_PRESS, TouchKeyboard};
use kosmos::touch::{MIN_TARGET, Notification, NotificationAction, QuickToggle, ToggleState};
use kosmos::{IconName, install, presets};

type Log = Rc<RefCell<Vec<String>>>;

struct Vista {
    log: Log,
    keyboard: Entity<TouchKeyboard>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let push = |what: &'static str| {
            let log = self.log.clone();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, _: &mut gpui_kit::App| log.borrow_mut().push(what.into())
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(Notification::new("n", "Titolo").app("Posta").on_dismiss(push("ignora")).action(NotificationAction::new("Rispondi", push("rispondi"))))
            .child(QuickToggle::new("wifi", IconName::Wifi, "Rete", ToggleState::Off).wide(true).on_toggle(push("rete")).on_details(push("dettagli")))
            .child(QuickToggle::new("torcia", IconName::Flashlight, "Torcia", ToggleState::Unavailable).on_toggle(push("torcia")))
            .child(self.keyboard.clone())
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn node(text: &str) -> Node {
    let nodes = inspect::nodes();
    nodes.iter().find(|n| n.probe.text.as_deref() == Some(text)).cloned().unwrap_or_else(|| panic!("manca «{text}»: {nodes:?}"))
}

fn tap(vcx: &mut VisualTestContext, text: &str) {
    vcx.simulate_click(node(text).bounds.center(), Modifiers::default());
    draw(vcx);
}

#[gpui_kit::test]
fn nomi_bersagli_ed_eventi(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let window = cx.add_window(|window, cx| {
        let keyboard = cx.new(|cx| TouchKeyboard::new([&ITALIAN], cx));
        let l = log.clone();
        cx.subscribe(&keyboard, move |_, _, ev: &KeyboardEvent, _| {
            if let KeyboardEvent::Text(t) = ev {
                l.borrow_mut().push(t.to_string());
            }
        })
        .detach();
        gpui_kit::base::Root::new(cx.new(|_| Vista { log: log.clone(), keyboard }), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(900.)));
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    for (name, role) in [("Ignora la notifica", Role::Button), ("Rispondi", Role::Button), ("Rete, Spento", Role::Switch), ("Dettagli di Rete", Role::Button), ("q", Role::Button), ("Maiuscole", Role::Button), ("Cancella", Role::Button)] {
        let n = node(name);
        assert_eq!(n.probe.role, role, "{name}");
        assert!(n.bounds.size.width >= MIN_TARGET && n.bounds.size.height >= MIN_TARGET, "{name}: {:?}", n.bounds.size);
    }

    for name in ["Ignora la notifica", "Rispondi", "Rete, Spento", "Dettagli di Rete", "Torcia, Non disponibile", "q", "Maiuscole", "Q", "q"] {
        tap(&mut vcx, name);
    }
    assert_eq!(*log.borrow(), ["ignora", "rispondi", "rete", "dettagli", "q", "Q", "q"]);
    inspect::set_active(false);
}

fn finger(vcx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>) {
    vcx.simulate_event(TouchEvent { id: TouchId(1), phase, position, predicted_position: None, force: None });
    draw(vcx);
}

/// Prima il ripiego su GPUI (un dito), poi i tocchi grezzi: una battuta per dito, mai due.
#[gpui_kit::test]
fn la_tastiera_col_dito(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let board: Rc<RefCell<Option<Entity<TouchKeyboard>>>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let keyboard = cx.new(|cx| TouchKeyboard::new([&ITALIAN], cx));
        *board.borrow_mut() = Some(keyboard.clone());
        let l = log.clone();
        cx.subscribe(&keyboard, move |_, _, ev: &KeyboardEvent, _| {
            if let KeyboardEvent::Text(t) = ev {
                l.borrow_mut().push(t.to_string());
            }
        })
        .detach();
        gpui_kit::base::Root::new(cx.new(|_| Vista { log: log.clone(), keyboard }), window, cx)
    });
    let keyboard = board.borrow().clone().expect("tastiera creata");
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(900.)));
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);
    let at = |name: &str| node(name).bounds.center();
    let (q, w, e) = (at("q"), at("w"), at("e"));

    finger(&mut vcx, TouchPhase::Started, q);
    assert!(log.borrow().is_empty(), "esce al rilascio");
    finger(&mut vcx, TouchPhase::Ended, q);
    assert_eq!(*log.borrow(), ["q"]);
    finger(&mut vcx, TouchPhase::Started, q);
    finger(&mut vcx, TouchPhase::Cancelled, q);
    assert_eq!(*log.borrow(), ["q"]);

    let raw = |vcx: &mut VisualTestContext, id: u64, phase: TouchPhase, position: Point<Pixels>| {
        keyboard.update_in(vcx, |kb, window, cx| kb.handle_touch(TouchId(id), phase, position, window, cx));
        draw(vcx);
    };
    log.borrow_mut().clear();
    raw(&mut vcx, 1, TouchPhase::Started, q);
    raw(&mut vcx, 2, TouchPhase::Started, w);
    assert_eq!(*log.borrow(), ["q"], "il secondo dito conferma il primo");
    raw(&mut vcx, 1, TouchPhase::Ended, q);
    raw(&mut vcx, 2, TouchPhase::Ended, w);
    assert_eq!(*log.borrow(), ["q", "w"]);
    // Lo stesso tocco arriva anche al riconoscitore di GPUI: non batte due volte.
    raw(&mut vcx, 1, TouchPhase::Started, q);
    finger(&mut vcx, TouchPhase::Started, q);
    raw(&mut vcx, 1, TouchPhase::Ended, q);
    finger(&mut vcx, TouchPhase::Ended, q);
    assert_eq!(*log.borrow(), ["q", "w", "q"]);

    log.borrow_mut().clear();
    raw(&mut vcx, 1, TouchPhase::Started, e);
    vcx.executor().advance_clock(LONG_PRESS);
    draw(&mut vcx);
    let variant = at("Varianti di è");
    raw(&mut vcx, 1, TouchPhase::Moved, variant);
    raw(&mut vcx, 1, TouchPhase::Ended, variant);
    assert_eq!(*log.borrow(), ["è"]);
    inspect::set_active(false);
}

struct SoloTastiera {
    visibile: Rc<Cell<bool>>,
    keyboard: Entity<TouchKeyboard>,
}

impl Render for SoloTastiera {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().children(self.visibile.get().then(|| self.keyboard.clone()))
    }
}

/// Dito giù e `Cancelled` che non arriva (finestra disattivata, vista sparita, fonte staccata): la ripetizione si ferma
/// e al rilascio non esce nulla.
#[gpui_kit::test]
fn la_tastiera_abbandona_i_tocchi_interrotti(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let visibile = Rc::new(Cell::new(true));
    let board: Rc<RefCell<Option<Entity<TouchKeyboard>>>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let keyboard = cx.new(|cx| TouchKeyboard::new([&ITALIAN], cx));
        *board.borrow_mut() = Some(keyboard.clone());
        let l = log.clone();
        cx.subscribe(&keyboard, move |_, _, ev: &KeyboardEvent, _| l.borrow_mut().push(format!("{ev:?}"))).detach();
        gpui_kit::base::Root::new(cx.new(|_| SoloTastiera { visibile: visibile.clone(), keyboard }), window, cx)
    });
    let keyboard = board.borrow().clone().expect("tastiera creata");
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(900.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);
    let (q, cancella) = (node("q").bounds.center(), node("Cancella").bounds.center());
    let raw = |vcx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>| {
        keyboard.update_in(vcx, |kb, window, cx| kb.handle_touch(TouchId(1), phase, position, window, cx));
        draw(vcx);
    };
    let attendi = |vcx: &mut VisualTestContext| {
        for _ in 0..4 {
            vcx.executor().advance_clock(LONG_PRESS);
            draw(vcx);
        }
    };
    // Chi interrompe: la finestra, la vista, l'app che stacca la fonte.
    for causa in ["finestra", "vista", "fonte"] {
        raw(&mut vcx, TouchPhase::Started, cancella);
        attendi(&mut vcx);
        assert!(!log.borrow().is_empty(), "{causa}: la ripetizione era partita");
        match causa {
            "finestra" => vcx.deactivate_window(),
            "vista" => visibile.set(false),
            _ => keyboard.update_in(&mut vcx, |kb, window, cx| kb.cancel_touches(window, cx)),
        }
        draw(&mut vcx);
        draw(&mut vcx);
        log.borrow_mut().clear();
        attendi(&mut vcx);
        assert!(log.borrow().is_empty(), "{causa}: ripete ancora {:?}", log.borrow());
        visibile.set(true);
        vcx.update(|w, _| w.activate_window());
        draw(&mut vcx);
        raw(&mut vcx, TouchPhase::Ended, cancella);
        assert!(log.borrow().is_empty(), "{causa}: {:?}", log.borrow());
    }
    raw(&mut vcx, TouchPhase::Started, q);
    keyboard.update_in(&mut vcx, |kb, window, cx| kb.cancel_touches(window, cx));
    raw(&mut vcx, TouchPhase::Ended, q);
    assert!(log.borrow().is_empty(), "il dito abbandonato non scrive: {:?}", log.borrow());
    inspect::set_active(false);
}
