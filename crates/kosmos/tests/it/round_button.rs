//! Pulsante tondo di vetro: bersaglio da dito, nome accessibile, stato acceso e disabilitato.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div};
use kosmos::inspect::{self, Node, Role};
use kosmos::touch::{MIN_TARGET, RoundButton};
use kosmos::{install, presets};

struct View {
    on: bool,
    presses: Rc<Cell<usize>>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let presses = self.presses.clone();
        let view = cx.entity();
        div()
            .flex()
            .child(RoundButton::new("torcia", "icons/flashlight.svg", "Torcia").active(self.on).on_press(move |_, _, cx| {
                view.update(cx, |v, cx| {
                    v.on = !v.on;
                    cx.notify();
                })
            }))
            .child(RoundButton::new("telefono", "icons/phone.svg", "Telefono").on_press(move |_, _, _| presses.set(presses.get() + 1)))
            .child(RoundButton::new("spento", "icons/camera.svg", "Fotocamera").disabled(true).on_press(|_, _, _| panic!("disabilitato")))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn node(name: &str) -> Node {
    let nodes = inspect::nodes();
    nodes.iter().find(|n| n.probe.text.as_deref() == Some(name)).cloned().unwrap_or_else(|| panic!("manca «{name}»: {nodes:?}"))
}

#[gpui_kit::test]
fn named_finger_target_with_active_state(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let presses: Rc<Cell<usize>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| View { on: false, presses: presses.clone() });
        gpui_kit::base::Root::new(v, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    for name in ["Torcia", "Telefono", "Fotocamera"] {
        let n = node(name);
        assert!(n.bounds.size.width >= MIN_TARGET && n.bounds.size.height >= MIN_TARGET, "{name}: {:?}", n.bounds.size);
    }
    assert_eq!((node("Telefono").probe.role, node("Telefono").probe.checked), (Role::Button, None));
    assert_eq!((node("Torcia").probe.role, node("Torcia").probe.checked), (Role::Toggle, Some(false)));

    for name in ["Torcia", "Telefono", "Fotocamera"] {
        vcx.simulate_click(node(name).bounds.center(), Modifiers::default());
        draw(&mut vcx);
    }
    assert_eq!(presses.get(), 1);
    let torch = node("Torcia").probe;
    assert_eq!((torch.checked, torch.selected), (Some(true), true));
    inspect::set_active(false);
}
