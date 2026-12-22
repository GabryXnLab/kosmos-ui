//! P-04a: il nucleo dell'interazione. Tab raggiunge `Button` e `IconButton`, Invio e Spazio li attivano, un bottone
//! disabilitato (anche per stato forzato) non riceve né focus né clic, l'ispettore dà ruolo, etichetta e `focusable`.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::inspect::{self, Role};
use kosmos::interact::{ForcedState, force_for, set_forced};
use kosmos::{Button, IconButton, IconName, install, presets};

#[derive(Default)]
struct Clicks {
    a: Cell<u32>,
    b: Cell<u32>,
    c: Cell<u32>,
}

struct Vista(Rc<Clicks>);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (a, b, c) = (self.0.clone(), self.0.clone(), self.0.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(Button::new("a", "Salva").on_click(move |_, _, _| a.a.set(a.a.get() + 1)))
            .child(IconButton::new("b", IconName::Settings, "Impostazioni").on_click(move |_, _, _| b.b.set(b.b.get() + 1)))
            .child(Button::new("c", "Elimina").disabled(true).on_click(move |_, _, _| c.c.set(c.c.get() + 1)))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

/// Pressione e rilascio veri: l'attivazione da tastiera di gpui scatta sul rilascio.
fn key(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    draw(vcx);
}

fn counts(k: &Clicks) -> (u32, u32, u32) {
    (k.a.get(), k.b.get(), k.c.get())
}

// Un solo test: l'ispettore e lo stato forzato sono globali al processo e i test girano in parallelo.
#[gpui_kit::test]
fn tastiera_clic_e_ispettore_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let clicks = Rc::new(Clicks::default());
    let vista = cx.new(|_| Vista(clicks.clone()));
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);

    // Tab sul primo, Invio; Tab sul secondo, Spazio; Tab salta il disabilitato e torna al primo.
    vcx.simulate_keystrokes("tab");
    draw(&mut vcx);
    assert!(vcx.update(|w, cx| w.focused(cx).is_some()), "Tab dà il focus");
    key(&mut vcx, "enter");
    assert_eq!(counts(&clicks), (1, 0, 0), "Tab + Invio attiva Button");
    vcx.simulate_keystrokes("tab");
    key(&mut vcx, "space");
    assert_eq!(counts(&clicks), (1, 1, 0), "Tab + Spazio attiva IconButton");
    vcx.simulate_keystrokes("tab");
    key(&mut vcx, "enter");
    assert_eq!(counts(&clicks), (2, 1, 0), "il disabilitato è fuori dalla tabulazione");

    // Il disabilitato non prende il clic (rettangolo dall'ispettore).
    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let find = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).cloned().unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));
    for (id, text) in [("a", "Salva"), ("b", "Impostazioni")] {
        let n = find(id);
        assert_eq!((n.probe.role, n.probe.text.as_deref(), n.probe.focusable, n.probe.disabled), (Role::Button, Some(text), true, false), "{id}");
    }
    let c = find("c");
    assert!(!c.probe.focusable && c.probe.disabled);
    vcx.simulate_click(c.bounds.center(), Modifiers::default());
    assert_eq!(counts(&clicks).2, 0, "clic sul disabilitato");
    let a = find("a");
    vcx.simulate_click(a.bounds.center(), Modifiers::default());
    assert_eq!(counts(&clicks).0, 3, "clic sul primo");

    // Stato forzato: disabilitato per id e per tutti; da spento torna com'era.
    force_for("a", Some(ForcedState::Disabled));
    draw(&mut vcx);
    assert!(find_now("a").probe.disabled);
    vcx.simulate_click(a.bounds.center(), Modifiers::default());
    assert_eq!(counts(&clicks).0, 3, "forzato disabilitato: niente clic");
    force_for("a", None);
    set_forced(Some(ForcedState::Disabled));
    draw(&mut vcx);
    assert!(find_now("b").probe.disabled);
    set_forced(None);
    draw(&mut vcx);
    assert!(!find_now("a").probe.disabled && !find_now("b").probe.disabled);
    vcx.simulate_click(point(a.bounds.center().x, a.bounds.center().y), Modifiers::default());
    assert_eq!(counts(&clicks).0, 4);
    inspect::set_active(false);
}

fn find_now(id: &str) -> inspect::Node {
    inspect::nodes().into_iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}"))
}
