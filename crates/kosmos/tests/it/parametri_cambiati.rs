//! Componenti senza entità i cui parametri cambiano fra un disegno e l'altro, o con valori insoliti.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::inspect;
use kosmos::{Combobox, ControlledSlider, DatePicker, IconName, NavItem, Text, install, presets};

type Build = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;
struct Vista(Build);

impl Render for Vista {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).h(px(400.)).child((self.0)(w, cx))
    }
}

fn setup(cx: &mut TestAppContext, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| Vista(Box::new(f)));
        gpui_kit::base::Root::new(v, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(400.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    vcx
}

fn draw(vcx: &mut VisualTestContext) {
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn lo_slider_segue_un_intervallo_cambiato(cx: &mut TestAppContext) {
    let (max, value) = (Rc::new(Cell::new(10.)), Rc::new(Cell::new(5.)));
    let (m, v) = (max.clone(), value.clone());
    let mut vcx = setup(cx, move |_, _| {
        let out = v.clone();
        ControlledSlider::new("s", v.get()).range(0., m.get()).step(1.).label("S").on_change(move |x, _, _| out.set(x)).into_any_element()
    });
    max.set(100.);
    draw(&mut vcx);
    draw(&mut vcx);
    let m = Modifiers::default();
    vcx.simulate_mouse_down(point(px(200.), px(8.)), MouseButton::Left, m);
    vcx.simulate_mouse_up(point(px(200.), px(8.)), MouseButton::Left, m);
    vcx.run_until_parked();
    assert_eq!(value.get(), 50., "metà di 0..100, non di 0..10");
}

#[gpui_kit::test]
fn due_voci_con_la_stessa_etichetta_restano_distinte(cx: &mut TestAppContext) {
    let log: Rc<RefCell<Vec<usize>>> = Rc::default();
    let l = log.clone();
    let mut vcx = setup(cx, move |_, _| {
        let l = l.clone();
        Combobox::new("c", ["Rossi", "Rossi"], None).on_change(move |i, _, _| l.borrow_mut().push(i)).into_any_element()
    });
    vcx.simulate_click(point(px(40.), px(16.)), Modifiers::default());
    draw(&mut vcx);
    draw(&mut vcx);
    vcx.simulate_keystrokes("down down enter");
    draw(&mut vcx);
    assert_eq!(*log.borrow(), [1]);
}

#[gpui_kit::test]
fn un_titolo_su_due_righe_si_disegna(cx: &mut TestAppContext) {
    let mut vcx = setup(cx, |_, _| Text::h2("Riga uno\nRiga due").into_any_element());
    draw(&mut vcx);
}

#[gpui_kit::test]
fn una_voce_di_navigazione_con_un_a_capo_si_disegna(cx: &mut TestAppContext) {
    let mut vcx = setup(cx, |_, _| NavItem::new("n", IconName::Search, "Riga uno\nRiga due").into_any_element());
    draw(&mut vcx);
}

#[gpui_kit::test]
fn il_mese_senza_data_non_ha_controlli_con_lo_stesso_id(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    // Senza valore né oggi si apre gennaio 1970, con in testa gli ultimi giorni del 1969.
    let mut vcx = setup(cx, |_, _| DatePicker::new("d", None).open_initially(true).into_any_element());
    inspect::set_active(true);
    inspect::clear();
    draw(&mut vcx);
    let mut ids: Vec<_> = inspect::nodes().iter().filter_map(|n| n.probe.id.as_ref().map(|i| i.to_string())).collect();
    inspect::set_active(false);
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert!(n > 40, "il mese è aperto: {n}");
    assert_eq!(ids.len(), n);
}
