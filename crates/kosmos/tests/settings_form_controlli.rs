//! RQ-05: `SettingsForm` con numero, lista modificabile, azione lunga, riga dell'app e stato posseduto dall'app.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{InputState, NumberSpec, SettingChanged, SettingControl, SettingRow, SettingValue, SettingsForm, SettingsSection, TaskState, install, presets};

struct Vista(Entity<SettingsForm>);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn click(vcx: &mut VisualTestContext, role: Role, text: &str) {
    let at = inspect::nodes().iter().find(|n| n.probe.role == role && n.probe.text.as_deref() == Some(text)).unwrap_or_else(|| panic!("manca {text}")).bounds.center();
    vcx.simulate_click(at, Modifiers::default());
    draw(vcx);
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn controlli_nuovi_e_stato_dell_app(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let events: Rc<RefCell<Vec<SettingChanged>>> = Rc::default();
    let ev = events.clone();
    let handle: Rc<RefCell<Option<Entity<SettingsForm>>>> = Rc::default();
    let hh = handle.clone();
    let window = cx.add_window(move |window, cx| {
        let alias = cx.new(|cx| InputState::new(window, cx));
        let rows = vec![
            SettingRow::new("ctl", "Controllato", SettingControl::Switch(false)).controlled(),
            SettingRow::new("loc", "Locale", SettingControl::Switch(false)),
            SettingRow::new("soglia", "Soglia", SettingControl::Number(NumberSpec::new(5., 0., 10., 1.))),
            SettingRow::new("alias", "Alias", SettingControl::List(vec!["uno".into()], alias.clone())),
            SettingRow::new("verifica", "Verifica", SettingControl::task("Verifica ora")),
            SettingRow::new("riga", "Propria", SettingControl::custom(|_, _| div().child("CONTROLLO-APP").into_any_element())),
        ];
        let form = cx.new(|cx| SettingsForm::new(vec![SettingsSection::new("Test", rows)], window, cx));
        cx.subscribe(&form, move |_, _, e: &SettingChanged, _| ev.borrow_mut().push(e.clone())).detach();
        *hh.borrow_mut() = Some(form.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vista(form)), window, cx)
    });
    let form = handle.borrow().clone().unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(900.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);

    // Il campo numerico ha il nome della riga (C-05: albero.py lo trovava senza nome).
    let spin = inspect::nodes().into_iter().find(|n| n.probe.role == Role::SpinButton).expect("spinbutton");
    assert_eq!(spin.probe.label.as_deref(), Some("Soglia"));

    // Stato posseduto dall'app: l'evento c'è, il valore non cambia finché l'app non lo imposta; la riga locale cambia.
    click(&mut vcx, Role::Switch, "Controllato");
    click(&mut vcx, Role::Switch, "Locale");
    assert_eq!(events.borrow()[0], SettingChanged { id: "ctl".into(), value: SettingValue::Bool(true) });
    assert_eq!(vcx.update(|_, cx| form.read(cx).value("ctl")), Some(SettingValue::Bool(false)));
    assert_eq!(vcx.update(|_, cx| form.read(cx).value("loc")), Some(SettingValue::Bool(true)));
    vcx.update(|_, cx| form.update(cx, |f, cx| f.set_value("ctl", SettingValue::Bool(true), cx)));
    assert_eq!(vcx.update(|_, cx| form.read(cx).value("ctl")), Some(SettingValue::Bool(true)));

    // Numero: valore iniziale e set_value; rispetta il tipo.
    assert_eq!(vcx.update(|_, cx| form.read(cx).value("soglia")), Some(SettingValue::Number(5.)));
    vcx.update(|_, cx| form.update(cx, |f, cx| f.set_value("soglia", SettingValue::Number(7.), cx)));
    assert_eq!(vcx.update(|_, cx| form.read(cx).value("soglia")), Some(SettingValue::Number(7.)));

    // Lista: «togli» emette l'elenco senza la voce; aggiungere con campo vuoto non fa nulla.
    draw(&mut vcx);
    click(&mut vcx, Role::Button, "Aggiungi");
    assert!(events.borrow().iter().all(|e| e.id != "alias"), "campo vuoto: nessuna aggiunta");
    click(&mut vcx, Role::Button, "Rimuovi uno");
    assert_eq!(events.borrow().last().unwrap(), &SettingChanged { id: "alias".into(), value: SettingValue::List(vec![]) });

    // Azione lunga: clic = Clicked e «in corso»; poi l'app chiude con un esito.
    click(&mut vcx, Role::Button, "Verifica ora");
    assert_eq!(events.borrow().last().unwrap().value, SettingValue::Clicked);
    vcx.update(|_, cx| form.update(cx, |f, cx| f.set_task("verifica", TaskState::failed("Chiave non valida"), cx)));
    draw(&mut vcx);
    assert!(inspect::nodes().iter().any(|n| n.probe.text.as_deref() == Some("Chiave non valida")));
    inspect::set_active(false);
}
