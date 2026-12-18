//! `Stages`: ogni tappa è un controllo con etichetta e selezione nell'ispettore, il clic chiama con l'indice.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Stage, StageComponent, Stages, Tone, install, presets};

struct Vista {
    log: Rc<RefCell<Vec<usize>>>,
    chosen: Rc<StdCell<usize>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (log, chosen) = (self.log.clone(), self.chosen.clone());
        let stage = |code: &'static str, title: &'static str, i: usize| Stage::new(code, title).reached(Some(i < 2)).current(i == 1).chosen(i == self.chosen.get());
        div().size_full().child(
            Stages::new("st", [
                stage("L0", "Base", 0).component(StageComponent::new("ssh", Tone::Ok, "installato")),
                stage("L1", "Agente", 1).summary("Misura e riporta"),
                stage("L2", "Controllo", 2).note("Non misurato"),
            ])
            .on_select(move |i, _, _| {
                log.borrow_mut().push(i);
                chosen.set(i);
            }),
        )
    }
}

#[gpui_kit::test]
fn le_tappe_sono_controlli_con_stato(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    for theme in [presets::athena(), presets::riftgate_mono()] {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(theme, true, cx);
        });
        let (log, chosen): (Rc<RefCell<Vec<usize>>>, _) = (Rc::default(), Rc::new(StdCell::new(1)));
        let (l, c) = (log.clone(), chosen.clone());
        let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| Vista { log: l, chosen: c }), window, cx));
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(500.), px(500.)));
        vcx.update(|w, _| w.activate_window());
        vcx.run_until_parked();
        inspect::set_active(true);
        inspect::clear();
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
        let nodes = inspect::nodes();
        let text = |t: &str| nodes.iter().find(|n| n.probe.text.as_deref() == Some(t)).cloned().unwrap_or_else(|| panic!("manca «{t}»: {nodes:?}"));
        let (l0, l1) = (text("Passo 1: Base"), text("Passo 2: Agente"));
        assert!(l0.probe.role == Role::Button && l0.probe.focusable && !l0.probe.selected);
        assert!(l1.probe.selected);
        inspect::set_active(false);
        vcx.simulate_click(l0.bounds.center(), Modifiers::default());
        vcx.run_until_parked();
        assert_eq!(*log.borrow(), [0]);
        assert_eq!(chosen.get(), 0);
    }
}
