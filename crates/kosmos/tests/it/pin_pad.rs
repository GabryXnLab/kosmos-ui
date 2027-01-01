//! Tastierino del PIN: una cifra per tocco, bersagli da dito e nessuna traccia delle cifre premute.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window,
    div, px, size,
};
use kosmos::inspect::{self, Node, Role};
use kosmos::touch::{MIN_TARGET, PinPad};
use kosmos::{install, presets};

const KEYS: [&str; 11] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "Cancella"];

struct View {
    log: Rc<RefCell<String>>,
    disabled: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (digits, deletes) = (self.log.clone(), self.log.clone());
        div().size_full().child(
            PinPad::new("pin")
                .disabled(self.disabled)
                .on_digit(move |d, _, _| digits.borrow_mut().push(d))
                .on_delete(move |_, _| deletes.borrow_mut().push('<')),
        )
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn key(name: &str) -> Node {
    let nodes = inspect::nodes();
    nodes
        .iter()
        .find(|n| n.probe.text.as_deref() == Some(name))
        .cloned()
        .unwrap_or_else(|| panic!("manca «{name}»: {nodes:?}"))
}

/// Ciò che l'ispettore espone, senza posizioni.
fn exposed() -> Vec<String> {
    let mut all: Vec<String> = inspect::nodes()
        .iter()
        .map(|n| format!("{:?}", n.probe))
        .collect();
    all.sort();
    all
}

#[gpui_kit::test]
fn one_digit_per_tap_and_no_trace(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let log: Rc<RefCell<String>> = Rc::default();
    let view: Rc<RefCell<Option<gpui_kit::Entity<View>>>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| View {
            log: log.clone(),
            disabled: false,
        });
        *view.borrow_mut() = Some(v.clone());
        gpui_kit::base::Root::new(v, window, cx)
    });
    let view = view.borrow().clone().expect("vista creata");
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(700.)));
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    for name in KEYS {
        let n = key(name);
        assert_eq!(n.probe.role, Role::Button, "{name}");
        assert!(
            n.bounds.size.width >= MIN_TARGET && n.bounds.size.height >= MIN_TARGET,
            "{name}: {:?}",
            n.bounds.size
        );
    }
    assert_eq!(key("0").bounds.center().x, key("8").bounds.center().x);

    let before = exposed();
    for name in ["4", "2", "0", "Cancella"] {
        vcx.simulate_click(key(name).bounds.center(), Modifiers::default());
        draw(&mut vcx);
    }
    assert_eq!(*log.borrow(), "420<");
    // Dopo i tocchi l'ispettore dice ciò che diceva prima: né fuoco sull'ultimo tasto né testo nuovo.
    assert_eq!(exposed(), before);

    view.update(&mut vcx, |v, cx| {
        v.disabled = true;
        cx.notify();
    });
    draw(&mut vcx);
    vcx.simulate_click(key("5").bounds.center(), Modifiers::default());
    assert_eq!(*log.borrow(), "420<");
    inspect::set_active(false);
}

/// Con la conferma: tasti grandi, cancellazione a sinistra dello `0`, e i due tasti spenti non rispondono.
struct Confirm {
    log: Rc<RefCell<String>>,
    ready: bool,
}

impl Render for Confirm {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (deletes, confirms) = (self.log.clone(), self.log.clone());
        div().size_full().child(
            PinPad::new("pin")
                .large()
                .can_delete(self.ready)
                .can_confirm(self.ready)
                .on_delete(move |_, _| deletes.borrow_mut().push('<'))
                .on_confirm("Conferma", move |_, _| confirms.borrow_mut().push('!')),
        )
    }
}

#[gpui_kit::test]
fn confirm_key_sits_right_of_zero(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let log: Rc<RefCell<String>> = Rc::default();
    let view: Rc<RefCell<Option<gpui_kit::Entity<Confirm>>>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| Confirm {
            log: log.clone(),
            ready: false,
        });
        *view.borrow_mut() = Some(v.clone());
        gpui_kit::base::Root::new(v, window, cx)
    });
    let view = view.borrow().clone().expect("vista creata");
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(700.)));
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    assert!(key("0").bounds.size.width >= px(64.));
    assert!(key("Cancella").bounds.right() < key("0").bounds.left());
    assert!(key("Conferma").bounds.left() > key("0").bounds.right());
    for name in ["Cancella", "Conferma"] {
        vcx.simulate_click(key(name).bounds.center(), Modifiers::default());
    }
    assert_eq!(*log.borrow(), "");
    view.update(&mut vcx, |v, cx| {
        v.ready = true;
        cx.notify();
    });
    draw(&mut vcx);
    for name in ["Cancella", "Conferma"] {
        vcx.simulate_click(key(name).bounds.center(), Modifiers::default());
    }
    assert_eq!(*log.borrow(), "<!");
    inspect::set_active(false);
}
