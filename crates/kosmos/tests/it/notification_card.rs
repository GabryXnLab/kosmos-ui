//! Scheda di notifica in vetro: nascosta non espone il contenuto, bersagli da dito, scarto col trascinamento.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::inspect::{self, Node};
use kosmos::touch::{MIN_TARGET, NotificationCard};
use kosmos::{IconName, install, presets};

const SECRETS: [&str; 3] = ["Mittente Riservato", "codice 4711", "Azione Segreta"];

struct View {
    hidden: bool,
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (open, act, gone) = (self.log.clone(), self.log.clone(), self.log.clone());
        let card = NotificationCard::new("card", "Posta")
            .icon(IconName::Circle)
            .time("09:41")
            .title(SECRETS[0])
            .body(SECRETS[1])
            .action(SECRETS[2], move |_, _, _| act.borrow_mut().push("action"))
            .on_open(move |_, _, _| open.borrow_mut().push("open"))
            .on_dismiss(move |_, _| gone.borrow_mut().push("dismiss"));
        let card = if self.hidden { card.hidden("Contenuto nascosto") } else { card };
        div().size_full().child(card)
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn node(text: &str) -> Option<Node> {
    inspect::nodes().into_iter().find(|n| n.probe.text.as_deref().is_some_and(|t| t.contains(text)))
}

fn open(cx: &mut TestAppContext, hidden: bool) -> (VisualTestContext, Rc<RefCell<Vec<&'static str>>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let log: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|_| View { hidden, log: log.clone() });
        gpui_kit::base::Root::new(view, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(700.)));
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);
    (vcx, log)
}

/// Tutto ciò che ispettore e accessibilità dicono della finestra.
fn exposed(vcx: &mut VisualTestContext) -> (String, String) {
    let seen = format!("{:?}{:?}", inspect::nodes(), inspect::texts());
    vcx.simulate_accessibility_activation();
    draw(vcx);
    draw(vcx);
    let a11y = vcx.update(|w, _| w.debug_a11y_tree_json()).expect("albero di accessibilità");
    (seen, a11y)
}

#[gpui_kit::test]
fn visible_card_exposes_its_content(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, _) = open(cx, false);
    let (seen, a11y) = exposed(&mut vcx);
    for secret in SECRETS {
        assert!(seen.contains(secret), "{secret}: {seen}");
        assert!(a11y.contains(secret), "{secret}: {a11y}");
    }
    inspect::set_active(false);
}

#[gpui_kit::test]
fn hidden_card_exposes_no_content(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, _) = open(cx, true);
    let (seen, a11y) = exposed(&mut vcx);
    for all in [&seen, &a11y] {
        assert!(all.contains("Contenuto nascosto") && all.contains("Posta"), "{all}");
        for secret in SECRETS {
            assert!(!all.contains(secret), "{secret}: {all}");
        }
    }
    inspect::set_active(false);
}

#[gpui_kit::test]
fn tap_action_and_swipe(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, log) = open(cx, false);
    // Al tocco il pulsante che scarta non c'è.
    assert!(node("Ignora la notifica").is_none());

    let action = inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some(SECRETS[2])).expect("azione");
    assert!(action.bounds.size.width >= MIN_TARGET && action.bounds.size.height >= MIN_TARGET, "{:?}", action.bounds.size);
    vcx.simulate_click(action.bounds.center(), Modifiers::default());
    draw(&mut vcx);
    let body = node("Posta").expect("corpo").bounds.center();
    vcx.simulate_click(body, Modifiers::default());
    draw(&mut vcx);
    assert_eq!(*log.borrow(), ["action", "open"]);

    log.borrow_mut().clear();
    vcx.simulate_mouse_down(body, MouseButton::Left, Modifiers::default());
    for dx in [20., 80., 200., 320.] {
        vcx.simulate_mouse_move(point(body.x + px(dx), body.y), MouseButton::Left, Modifiers::default());
        draw(&mut vcx);
    }
    vcx.simulate_mouse_up(point(body.x + px(320.), body.y), MouseButton::Left, Modifiers::default());
    draw(&mut vcx);
    assert_eq!(*log.borrow(), ["dismiss"]);
    inspect::set_active(false);
}
