//! Alt+←/→ arrivano ai gestori di `on_navigate` (tasti legati con `bind_navigation_keys`), anche senza focus.
use std::{cell::Cell, rc::Rc};

use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};
use kosmos::{bind_navigation_keys, on_navigate};

struct Vuota;
impl Render for Vuota {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui_kit::test]
fn alt_frecce_muovono_la_cronologia(cx: &mut TestAppContext) {
    let (back, fwd) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (b, f) = (back.clone(), fwd.clone());
    cx.update(|cx| {
        bind_navigation_keys(cx);
        on_navigate(cx, move |_, _| b.set(b.get() + 1), move |_, _| f.set(f.get() + 1));
    });
    let window = cx.add_window(|_, _| Vuota);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_keystrokes("alt-left");
    vcx.run_until_parked();
    vcx.simulate_keystrokes("alt-right");
    vcx.run_until_parked();
    assert_eq!((back.get(), fwd.get()), (1, 1));
}
