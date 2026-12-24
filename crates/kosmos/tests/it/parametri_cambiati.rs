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

#[gpui_kit::test]
fn lo_slider_esce_da_un_valore_non_numerico(cx: &mut TestAppContext) {
    use kosmos::inspect::Role;
    let _serial = crate::serial();
    let value = Rc::new(Cell::new(f32::NAN));
    let v = value.clone();
    let mut vcx = setup(cx, move |_, _| ControlledSlider::new("s", v.get()).label("S").into_any_element());
    value.set(0.5);
    draw(&mut vcx);
    inspect::set_active(true);
    inspect::clear();
    draw(&mut vcx);
    let shown = inspect::nodes().iter().find(|n| n.probe.role == Role::Slider).and_then(|n| n.probe.text.clone());
    inspect::set_active(false);
    assert_eq!(shown.as_deref(), Some("0.50"));
}

#[gpui_kit::test]
fn lo_slider_con_intervallo_nullo_o_rovesciato_non_da_valori_fuori(cx: &mut TestAppContext) {
    let (range, log) = (Rc::new(Cell::new((3., 3.))), Rc::new(RefCell::new(Vec::new())));
    let (r, l) = (range.clone(), log.clone());
    let mut vcx = setup(cx, move |_, _| {
        let l = l.clone();
        ControlledSlider::new("s", 3.).range(r.get().0, r.get().1).step(1.).label("S").on_change(move |x, _, _| l.borrow_mut().push(x)).into_any_element()
    });
    let m = Modifiers::default();
    for (lo, hi) in [(3., 3.), (10., 0.)] {
        range.set((lo, hi));
        draw(&mut vcx);
        log.borrow_mut().clear();
        for x in [2., 200., 398.] {
            vcx.simulate_mouse_down(point(px(x), px(8.)), MouseButton::Left, m);
            vcx.simulate_mouse_up(point(px(x), px(8.)), MouseButton::Left, m);
        }
        vcx.simulate_keystrokes("right left home end");
        draw(&mut vcx);
        assert!(log.borrow().iter().all(|v| (hi.min(lo)..=lo.max(hi)).contains(v)), "{:?}", log.borrow());
    }
}

#[gpui_kit::test]
fn la_scelta_cambiata_dall_app_durante_la_ricerca_e_quella_giusta(cx: &mut TestAppContext) {
    let (sel, log) = (Rc::new(Cell::new(None)), Rc::new(RefCell::new(Vec::new())));
    let (s, l) = (sel.clone(), log.clone());
    let mut vcx = setup(cx, move |_, _| {
        let l = l.clone();
        Combobox::new("c", ["Ada", "Bruno", "Carla", "Bice"], s.get()).on_change(move |i, _, _| l.borrow_mut().push(i)).into_any_element()
    });
    vcx.simulate_click(point(px(40.), px(16.)), Modifiers::default());
    draw(&mut vcx);
    draw(&mut vcx);
    vcx.simulate_input("b");
    vcx.executor().advance_clock(std::time::Duration::from_secs(1));
    draw(&mut vcx);
    // Con «b» restano Bruno e Bice; l'app intanto sceglie Bruno (indice 1, che nell'elenco filtrato è Bice).
    sel.set(Some(1));
    draw(&mut vcx);
    draw(&mut vcx);
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx);
    assert_eq!(*log.borrow(), [1]);
}

/// Voci nuove mentre si cerca: il testo resta applicato e Invio (subito) sceglie una voce che lo contiene.
#[gpui_kit::test]
fn le_voci_cambiate_durante_la_ricerca_restano_filtrate(cx: &mut TestAppContext) {
    for selected in [None, Some(0)] {
        let (swap, log) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
        let (s, l) = (swap.clone(), log.clone());
        let mut vcx = setup(cx, move |_, _| {
            let l = l.clone();
            let items = if s.get() { ["Ada", "Carla", "Bice", "Bruno"] } else { ["Ada", "Bruno", "Carla", "Bice"] };
            Combobox::new("c", items, selected).on_change(move |i, _, _| l.borrow_mut().push(i)).into_any_element()
        });
        vcx.simulate_click(point(px(40.), px(16.)), Modifiers::default());
        draw(&mut vcx);
        draw(&mut vcx);
        vcx.simulate_input("b");
        vcx.executor().advance_clock(std::time::Duration::from_secs(1));
        draw(&mut vcx);
        swap.set(true);
        draw(&mut vcx);
        vcx.simulate_keystrokes("enter");
        draw(&mut vcx);
        assert_eq!(*log.borrow(), [2], "con la scelta {selected:?} la prima voce con «b» è Bice");
    }
}

/// Chiusa la ricerca dopo voci nuove, torna la scelta dell'app: Invio alla riapertura la conferma.
#[gpui_kit::test]
fn esc_dopo_voci_cambiate_in_ricerca_riporta_la_scelta_dell_app(cx: &mut TestAppContext) {
    let (swap, log) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
    let (s, l) = (swap.clone(), log.clone());
    let mut vcx = setup(cx, move |_, _| {
        let l = l.clone();
        let items = if s.get() { ["Ada", "Carla", "Bice", "Bruno"] } else { ["Ada", "Bruno", "Carla", "Bice"] };
        Combobox::new("c", items, Some(1)).on_change(move |i, _, _| l.borrow_mut().push(i)).into_any_element()
    });
    let open = |vcx: &mut VisualTestContext| {
        vcx.simulate_click(point(px(40.), px(16.)), Modifiers::default());
        draw(vcx);
        draw(vcx);
    };
    open(&mut vcx);
    vcx.simulate_input("b");
    vcx.executor().advance_clock(std::time::Duration::from_secs(1));
    draw(&mut vcx);
    swap.set(true);
    draw(&mut vcx);
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);
    draw(&mut vcx);
    open(&mut vcx);
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx);
    assert_eq!(*log.borrow(), [1]);
}

/// Un tasto premuto e rilasciato, con il disegno e il tempo che servono alle entrate e alle uscite.
fn key(vcx: &mut VisualTestContext, k: &'static str, wait_ms: u64) {
    let keystroke = gpui_kit::Keystroke::parse(k).unwrap();
    vcx.simulate_event(gpui_kit::KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(gpui_kit::KeyUpEvent { keystroke });
    vcx.executor().advance_clock(std::time::Duration::from_millis(wait_ms));
    draw(vcx);
    draw(vcx);
}

#[gpui_kit::test]
fn il_mese_riaperto_subito_parte_dalla_data_appena_scelta(cx: &mut TestAppContext) {
    use kosmos::CalDate;
    let value = Rc::new(Cell::new(CalDate::new(2026, 6, 10)));
    let v = value.clone();
    let mut vcx = setup(cx, move |_, _| {
        let out = v.clone();
        DatePicker::new("d", Some(v.get())).on_change(move |d, _, _| out.set(d)).into_any_element()
    });
    key(&mut vcx, "tab", 600);
    for (step, want) in [("right", 11), ("right", 12), ("down", 19)] {
        key(&mut vcx, "enter", 600);
        key(&mut vcx, step, 600);
        // Un istante dopo la scelta: il mese sta ancora uscendo.
        key(&mut vcx, "enter", 10);
        assert_eq!(value.get(), CalDate::new(2026, 6, want));
    }
}

#[gpui_kit::test]
fn le_voci_aggiornate_durante_la_ricerca_non_cancellano_il_testo_scritto(cx: &mut TestAppContext) {
    let (more, log) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Vec::new())));
    let (m, l) = (more.clone(), log.clone());
    let mut vcx = setup(cx, move |_, _| {
        let l = l.clone();
        let mut options = vec!["Ivo", "Bruno", "Bice"];
        if m.get() {
            options.push("Dora");
        }
        Combobox::new("c", options, None).on_change(move |i, _, _| l.borrow_mut().push(i)).into_any_element()
    });
    vcx.simulate_click(point(px(40.), px(16.)), Modifiers::default());
    draw(&mut vcx);
    draw(&mut vcx);
    let wait = |vcx: &mut VisualTestContext| {
        vcx.executor().advance_clock(std::time::Duration::from_secs(1));
        draw(vcx);
        draw(vcx);
    };
    vcx.simulate_input("b");
    wait(&mut vcx);
    // L'app aggiunge una voce mentre si scrive: «b» resta, e con «i» si arriva a «bi».
    more.set(true);
    wait(&mut vcx);
    vcx.simulate_input("i");
    wait(&mut vcx);
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx);
    assert_eq!(*log.borrow(), [2], "Bice, non Ivo");
}
