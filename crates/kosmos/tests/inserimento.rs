//! P-13b: `RadioGroup`, `NumberInput`, `Combobox` e `DatePicker`: valore scelto da tastiera, evento emesso una volta,
//! ruolo ed etichetta nell'ispettore.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Node, Role};
use kosmos::{CalDate, Combobox, DatePicker, NumberInput, RadioGroup, install, presets};

type Log = Rc<RefCell<Vec<String>>>;

struct Vista {
    log: Log,
    radio: Rc<StdCell<Option<usize>>>,
    number: Rc<StdCell<f64>>,
    combo: Rc<StdCell<Option<usize>>>,
    date: Rc<StdCell<Option<CalDate>>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (l1, l2, l3, l4) = (self.log.clone(), self.log.clone(), self.log.clone(), self.log.clone());
        let (r, n, c, d) = (self.radio.clone(), self.number.clone(), self.combo.clone(), self.date.clone());
        let (r2, n2, c2, d2) = (r.clone(), n.clone(), c.clone(), d.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(RadioGroup::new("rg", ["Uno", "Due", "Tre"], r.get()).on_change(move |i, _, _| {
                l1.borrow_mut().push(format!("radio{i}"));
                r2.set(Some(i));
            }))
            .child(NumberInput::new("num", n.get()).range(0., 10.).step(1.).on_change(move |v, _, _| {
                l2.borrow_mut().push(format!("num{v}"));
                n2.set(v);
            }))
            .child(Combobox::new("cb", ["Analisi", "Algebra", "Fisica", "Chimica"], c.get()).on_change(move |i, _, _| {
                l3.borrow_mut().push(format!("combo{i}"));
                c2.set(Some(i));
            }))
            .child(DatePicker::new("dp", d.get()).today(CalDate::new(2026, 11, 24)).on_change(move |v, _, _| {
                l4.borrow_mut().push(format!("data{}-{}-{}", v.y, v.m, v.d));
                d2.set(Some(v));
            }))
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

fn nodes(vcx: &mut VisualTestContext) -> Vec<Node> {
    let _serial = crate::serial();
    inspect::set_active(true);
    draw(vcx);
    let n = inspect::nodes();
    inspect::set_active(false);
    n
}

fn find(nodes: &[Node], role: Role, text: &str) -> Node {
    nodes.iter().find(|n| n.probe.role == role && n.probe.text.as_deref() == Some(text)).cloned().unwrap_or_else(|| panic!("manca {role:?} «{text}»: {:?}", nodes.iter().map(|n| (n.probe.role, n.probe.text.clone())).collect::<Vec<_>>()))
}

fn click(vcx: &mut VisualTestContext, n: &Node) {
    vcx.simulate_click(n.bounds.center(), Modifiers::default());
    draw(vcx);
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn controlli_di_inserimento(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let (radio, number, combo, date) = (Rc::new(StdCell::new(Some(0))), Rc::new(StdCell::new(5.)), Rc::new(StdCell::new(None)), Rc::new(StdCell::new(Some(CalDate::new(2026, 11, 12)))));
    let v = Vista { log: log.clone(), radio: radio.clone(), number: number.clone(), combo: combo.clone(), date: date.clone() };
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| v), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(700.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);

    // Ruolo, etichetta e stato nell'ispettore.
    let ns = nodes(&mut vcx);
    let uno = find(&ns, Role::Radio, "Uno");
    assert!(uno.probe.checked == Some(true) && uno.probe.focusable && !uno.probe.disabled, "{uno:?}");
    assert_eq!(find(&ns, Role::Radio, "Due").probe.checked, Some(false));
    let num = find(&ns, Role::SpinButton, "5");
    assert!(num.probe.focusable);
    find(&ns, Role::Button, "Aumenta");
    find(&ns, Role::Button, "Diminuisci");
    let cb = find(&ns, Role::Combobox, "Scegli…");
    assert!(cb.probe.focusable);
    let dp = find(&ns, Role::Combobox, "2026-11-12");
    assert!(dp.probe.focusable);

    // RadioGroup: clic sull'opzione, poi le frecce da tastiera, una chiamata per tasto; la scelta già fatta non rispedisce.
    click(&mut vcx, &find(&ns, Role::Radio, "Due"));
    assert_eq!(*log.borrow(), ["radio1"]);
    let due = find(&nodes(&mut vcx), Role::Radio, "Due");
    click(&mut vcx, &due);
    assert_eq!(log.borrow().len(), 1, "stessa opzione: nessun evento");
    key(&mut vcx, "down");
    key(&mut vcx, "down");
    key(&mut vcx, "up");
    assert_eq!(*log.borrow(), ["radio1", "radio2", "radio0", "radio2"]);
    let ns = nodes(&mut vcx);
    assert_eq!(find(&ns, Role::Radio, "Tre").probe.checked, Some(true));
    assert_eq!(find(&ns, Role::Radio, "Uno").probe.checked, Some(false));
    log.borrow_mut().clear();

    // NumberInput: «+» una volta; poi dal campo ↑ e ↓; agli estremi niente eventi.
    let plus = find(&nodes(&mut vcx), Role::Button, "Aumenta");
    click(&mut vcx, &plus);
    assert_eq!(*log.borrow(), ["num6"]);
    assert_eq!(number.get(), 6.);
    let ns = nodes(&mut vcx);
    find(&ns, Role::SpinButton, "6");
    click(&mut vcx, &find(&ns, Role::SpinButton, "6")); // fuoco nel campo (centro: il testo)
    key(&mut vcx, "up");
    key(&mut vcx, "down");
    key(&mut vcx, "down");
    assert_eq!(*log.borrow(), ["num6", "num7", "num6", "num5"]);
    for _ in 0..7 {
        key(&mut vcx, "down");
    }
    assert_eq!(number.get(), 0.);
    let before = log.borrow().len();
    key(&mut vcx, "down"); // estremo: nessun evento
    assert_eq!(log.borrow().len(), before);
    assert!(find(&nodes(&mut vcx), Role::Button, "Diminuisci").probe.disabled);
    log.borrow_mut().clear();

    // Combobox: si apre col clic, la tastiera sceglie, l'evento porta l'indice originale.
    click(&mut vcx, &cb);
    vcx.simulate_keystrokes("down down enter");
    vcx.run_until_parked();
    assert_eq!(log.borrow().len(), 1, "una scelta, un evento: {:?}", log.borrow());
    let chosen = combo.get().expect("scelta");
    let ns = nodes(&mut vcx);
    assert!(ns.iter().any(|n| n.probe.role == Role::Combobox && n.probe.text.as_deref() == Some(["Analisi", "Algebra", "Fisica", "Chimica"][chosen])), "{ns:?}");
    log.borrow_mut().clear();

    // DatePicker: il clic apre il mese; frecce e Invio scelgono (12 → 13), una volta; il campo mostra la data nuova.
    click(&mut vcx, &dp);
    key(&mut vcx, "right");
    key(&mut vcx, "enter");
    assert_eq!(*log.borrow(), ["data2026-11-13"], "{:?}", log.borrow());
    assert_eq!(date.get(), Some(CalDate::new(2026, 11, 13)));
    find(&nodes(&mut vcx), Role::Combobox, "2026-11-13");
}
