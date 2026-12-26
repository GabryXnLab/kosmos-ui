//! La ricerca a pillola: ingombro nelle tre classi di larghezza, bersaglio, nome accessibile, scrittura.

use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Modifiers, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{SearchPill, install, presets};

struct View {
    named: Entity<InputState>,
    bare: Entity<InputState>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(SearchPill::new("app", &self.named).accessory("Locale"))
            .child(SearchPill::new("vuota", &self.bare))
    }
}

#[gpui_kit::test]
fn search_pill_geometry_target_and_name(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let window = cx.add_window(|w, cx| View {
        named: cx.new(|cx| InputState::new(w, cx).placeholder("Cerca app e file")),
        bare: cx.new(|cx| InputState::new(w, cx)),
    });
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    inspect::set_active(true);

    for (window_w, pill_w) in [(390., 390.), (800., 600.), (1280., 1280.)] {
        vcx.simulate_resize(size(px(window_w), px(800.)));
        vcx.run_until_parked();
        inspect::clear();
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        let nodes = inspect::nodes();
        for (id, name) in [("app", "Cerca app e file"), ("vuota", "Cerca")] {
            let n = nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));
            assert_eq!((n.probe.role, n.probe.label.as_deref(), n.probe.interactive), (Role::TextInput, Some(name), true));
            assert_eq!((n.bounds.size.width, n.bounds.size.height), (px(pill_w), px(50.)), "{id} a {window_w}");
        }
    }
    inspect::set_active(false);

    // Il bordo alto della pillola, sul margine sinistro: è già il campo.
    vcx.simulate_click(point(px(6.), px(3.)), Modifiers::default());
    vcx.simulate_input("meteo");
    view.update(&mut vcx, |v, cx| assert_eq!(v.named.read(cx).value().as_ref(), "meteo"));
}
