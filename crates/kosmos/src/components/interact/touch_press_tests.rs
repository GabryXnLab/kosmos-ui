//! La pressione a dito giù, letta dai [`Levels`](super::Levels) con il movimento ridotto (il livello salta al valore).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext, Window, div, point, px, size};

use super::Control;
use crate::inspect::Role;
use crate::{install, presets};

struct Vista {
    press: Rc<Cell<f32>>,
    clicks: Rc<RefCell<usize>>,
}

impl Render for Vista {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (press, clicks) = (self.press.clone(), self.clicks.clone());
        let button = Control::new("premi".into(), "Premi".into(), Role::Button)
            .activate(Some(Box::new(move |_, _, _| *clicks.borrow_mut() += 1)))
            .build(px(0.), window, cx, move |lv, d| {
                press.set(lv.press);
                d.w(px(100.)).h(px(100.))
            });
        div().size_full().child(button)
    }
}

fn draw(vcx: &mut VisualTestContext) {
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn finger(vcx: &mut VisualTestContext, phase: TouchPhase, x: f32) {
    vcx.simulate_event(TouchEvent { id: TouchId(1), phase, position: point(px(x), px(50.)), predicted_position: None, force: None });
    draw(vcx);
}

#[gpui_kit::test]
fn il_dito_preme_e_la_pressione_non_resta(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        cx.set_reduce_motion(true);
    });
    let (press, clicks): (Rc<Cell<f32>>, Rc<RefCell<usize>>) = Default::default();
    let (p, c) = (press.clone(), clicks.clone());
    let window = cx.add_window(move |window, cx| {
        let vista = cx.new(|_| Vista { press: p, clicks: c });
        gpui_kit::base::Root::new(vista, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(400.)));
    draw(&mut vcx);

    finger(&mut vcx, TouchPhase::Started, 50.);
    assert_eq!(press.get(), 1., "premuto a dito giù");
    finger(&mut vcx, TouchPhase::Ended, 50.);
    assert_eq!((press.get(), *clicks.borrow()), (0., 1), "il tocco resta un clic e si rilascia");

    // Il dito che scorre toglie la pressione senza clic.
    finger(&mut vcx, TouchPhase::Started, 50.);
    finger(&mut vcx, TouchPhase::Moved, 90.);
    assert_eq!(press.get(), 0., "lo scorrimento rilascia");
    finger(&mut vcx, TouchPhase::Ended, 90.);
    assert_eq!(*clicks.borrow(), 1);

    // Dito fermo di cui non arriva più nulla: pressione lunga o tempo massimo.
    finger(&mut vcx, TouchPhase::Started, 50.);
    let max = vcx.update(|_, cx| crate::Kosmos::get(cx).theme.motion.hover_open);
    vcx.executor().advance_clock(max);
    draw(&mut vcx);
    assert_eq!(press.get(), 0., "mai uno stato che resta acceso");
    finger(&mut vcx, TouchPhase::Cancelled, 50.);

    finger(&mut vcx, TouchPhase::Started, 300.);
    assert_eq!(press.get(), 0., "fuori dal controllo non preme");
}
