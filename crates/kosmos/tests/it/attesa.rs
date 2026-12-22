//! P-13a: `Button::loading` non emette clic, tiene la larghezza e si dichiara occupato all'ispettore; lo `Spinner` e lo
//! `Skeleton` leggono i periodi dai token e con il movimento ridotto restano fermi.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::{Button, ButtonSize, IconName, Skeleton, Spinner, install, presets};

struct Vista {
    loading: bool,
    clicks: Rc<Cell<u32>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (l, c1, c2) = (self.loading, self.clicks.clone(), self.clicks.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(10.))
            .gap(px(8.))
            .child(Button::new("solo", "Salva").loading(l).on_click(move |_, _, _| c1.set(c1.get() + 1)))
            .child(Button::new("icona", "Invia").icon(IconName::Check).loading(l).on_click(move |_, _, _| c2.set(c2.get() + 1)))
            .child(Button::new("piccolo", "Annulla").ghost().size(ButtonSize::Sm).loading(l))
            .child(Spinner::new("spin"))
            .child(Skeleton::new("sk").w(px(80.)).h(px(10.)))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn key(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    draw(vcx);
}

fn width_busy(id: &str) -> (f32, bool, bool) {
    let n = inspect::nodes().into_iter().find(|n| n.probe.id.as_deref() == Some(id)).expect("nodo");
    (f32::from(n.bounds.size.width), n.probe.busy, n.probe.focusable)
}

// Un solo test: l'ispettore è globale al processo e i test girano in parallelo.
#[gpui_kit::test]
fn bottone_in_attesa_non_clicca_tiene_la_larghezza_ed_e_occupato(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let clicks = Rc::new(Cell::new(0));
    let vista = cx.new(|_| Vista { loading: false, clicks: clicks.clone() });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);

    let (w_solo, busy_solo, _) = width_busy("solo");
    let (w_icona, busy_icona, _) = width_busy("icona");
    let w_piccolo = width_busy("piccolo").0;
    assert!(!busy_solo && !busy_icona);

    key(&mut vcx, "tab");
    key(&mut vcx, "enter");
    assert_eq!(clicks.get(), 1, "a riposo il tasto attiva");

    vista.update(&mut vcx, |v, cx| {
        v.loading = true;
        cx.notify();
    });
    draw(&mut vcx);
    let (w, busy, focusable) = width_busy("solo");
    assert!((w - w_solo).abs() < 0.5, "larghezza senza icona: {w} contro {w_solo}");
    assert!(busy && focusable, "occupato ma ancora a fuoco");
    let (w, busy, _) = width_busy("icona");
    assert!((w - w_icona).abs() < 0.5, "larghezza con icona: {w} contro {w_icona}");
    assert!(busy);
    let w = width_busy("piccolo").0;
    assert!((w - w_piccolo).abs() < 0.5, "ghost Sm: {w} contro {w_piccolo}");
    key(&mut vcx, "enter");
    key(&mut vcx, "space");
    assert_eq!(clicks.get(), 1, "in attesa nessun clic");

    // Movimento ridotto: lo spinner e lo scheletro si disegnano ancora (fotogramma unico) e il bottone resta occupato.
    vcx.update(|_, cx| cx.set_reduce_motion(true));
    draw(&mut vcx);
    assert!(width_busy("solo").1);
    assert!(inspect::to_json(size(px(400.), px(300.)), px(24.)).contains("\"busy\": true"));
    inspect::set_active(false);
}
