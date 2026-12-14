//! Ctrl K apre la palette (percorso azione globale → palette → Invio). Nota: il test platform non lease la finestra come X11, quindi non distingue la regressione del `defer`; la prova è la vetrina su Xvfb.
use gpui_kit::prelude::*;
use gpui_kit::{Action, Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};
use kosmos::overlays;

struct Vuota;
impl Render for Vuota {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui_kit::test]
fn ctrl_k_apre_la_palette(cx: &mut TestAppContext) {
    let aperta = std::rc::Rc::new(std::cell::Cell::new(false));
    let flag = aperta.clone();
    cx.update(|cx| {
        overlays::bind_keys(cx);
        overlays::on_open_palette(
            cx,
            move |_| {
                flag.set(true);
                vec![overlays::Command::new("a", "Voce", "Gruppo")]
            },
            |_, _, _| {},
        );
    });
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| Vuota);
        let _ = overlays::root(v, window, cx);
        Vuota
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    // Come sull'X11 reale: l'azione parte durante un aggiornamento della finestra.
    vcx.update(|window, cx| window.dispatch_action(overlays::OpenPalette.boxed_clone(), cx));
    vcx.run_until_parked();
    assert!(aperta.get());
}
