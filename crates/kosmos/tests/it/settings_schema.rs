//! RQ-04 (3/3): `SettingsSchema`, impostazioni da schema con origine, rischio, gesto forte, cronologia e ripristino.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Gesture, HistoryEntry, Risk, RiskLevel, SchemaEvent, SchemaSection, SettingScope, SettingControl, SettingSpec, SettingValue, SettingsSchema, ValueOrigin, install, presets};

struct Vista(Entity<SettingsSchema>);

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

fn has(text: &str) -> bool {
    inspect::nodes().iter().any(|n| n.probe.text.as_deref() == Some(text))
}

fn click(vcx: &mut VisualTestContext, role: Role, text: &str) {
    let at = inspect::nodes().iter().find(|n| n.probe.role == role && n.probe.text.as_deref() == Some(text)).unwrap_or_else(|| panic!("manca {text}")).bounds.center();
    vcx.simulate_click(at, Modifiers::default());
    draw(vcx);
}

fn on_risk(v: &SettingValue) -> Risk {
    if *v == SettingValue::Bool(true) { Risk::new(RiskLevel::High).text("Esegue senza chiedere") } else { Risk::new(RiskLevel::None) }
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn schema_origine_rischio_gesto_cronologia(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let events: Rc<RefCell<Vec<SchemaEvent>>> = Rc::default();
    let ev = events.clone();
    let handle: Rc<RefCell<Option<Entity<SettingsSchema>>>> = Rc::default();
    let hh = handle.clone();
    let window = cx.add_window(move |window, cx| {
        let specs = vec![
            SettingSpec::new("auto", "Automatico", SettingControl::Switch(false), SettingValue::Bool(false))
                .scopes([SettingScope::All, SettingScope::Project])
                .risk(on_risk)
                .cost("0,02 €/h")
                .gesture(Gesture::Fingerprint)
                .history(vec![HistoryEntry::new("h2", "12:04", "attivo").by("host-a"), HistoryEntry::new("h1", "09:30", "spento")]),
            SettingSpec::new("log", "Registro", SettingControl::Switch(false), SettingValue::Bool(false)).risk(|_| Risk::new(RiskLevel::Low)),
        ];
        let schema = cx.new(|cx| SettingsSchema::new(vec![SchemaSection::new("Test", specs)], window, cx));
        cx.subscribe(&schema, move |_, _, e: &SchemaEvent, _| ev.borrow_mut().push(e.clone())).detach();
        *hh.borrow_mut() = Some(schema.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vista(schema)), window, cx)
    });
    let schema = handle.borrow().clone().unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(900.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);

    // Valore iniziale dal controllo, nessuna allentata; origine e rischio accanto al valore.
    assert_eq!(vcx.update(|_, cx| schema.read(cx).value("auto").cloned()), Some(SettingValue::Bool(false)));
    assert!(vcx.update(|_, cx| schema.read(cx).loosened()).is_empty());
    assert!(has("Predefinito") && has("Nessun rischio") && has("Richiede impronta"));

    // Senza gesto: l'evento passa subito, il valore resta all'app (controllato).
    click(&mut vcx, Role::Switch, "Registro");
    assert_eq!(events.borrow().last().unwrap(), &SchemaEvent::Change { key: "log".into(), value: SettingValue::Bool(true) });
    assert_eq!(vcx.update(|_, cx| schema.read(cx).value("log").cloned()), Some(SettingValue::Bool(false)));

    // Alzare il rischio chiede il gesto: attesa visibile, «Annulla» la scarta senza `Change`.
    click(&mut vcx, Role::Switch, "Automatico");
    assert_eq!(events.borrow().last().unwrap(), &SchemaEvent::ConfirmRequested { key: "auto".into(), value: SettingValue::Bool(true), gesture: Gesture::Fingerprint });
    assert_eq!(vcx.update(|_, cx| schema.read(cx).pending("auto").cloned()), Some(SettingValue::Bool(true)));
    let n = events.borrow().len();
    click(&mut vcx, Role::Button, "Annulla");
    assert_eq!(events.borrow().len(), n);
    assert_eq!(vcx.update(|_, cx| schema.read(cx).pending("auto").cloned()), None);

    // Gesto concesso: `Change`; l'app fissa valore e origine, il riepilogo conta l'allentata.
    click(&mut vcx, Role::Switch, "Automatico");
    vcx.update(|_, cx| schema.update(cx, |s, cx| s.confirm("auto", true, cx)));
    assert_eq!(events.borrow().last().unwrap(), &SchemaEvent::Change { key: "auto".into(), value: SettingValue::Bool(true) });
    vcx.update(|_, cx| schema.update(cx, |s, cx| s.set_value("auto", SettingValue::Bool(true), ValueOrigin::Scope(SettingScope::Project), cx)));
    draw(&mut vcx);
    assert_eq!(vcx.update(|_, cx| schema.read(cx).loosened()), vec![gpui_kit::SharedString::from("auto")]);
    assert!(has("Da: Progetto") && has("Rischio alto"));

    // Abbassare il rischio non chiede gesti.
    click(&mut vcx, Role::Switch, "Automatico");
    assert_eq!(events.borrow().last().unwrap(), &SchemaEvent::Change { key: "auto".into(), value: SettingValue::Bool(false) });

    // Cronologia: si apre, «Ripristina» emette l'id della voce.
    click(&mut vcx, Role::Button, "Cronologia (2)");
    click(&mut vcx, Role::Button, "Ripristina");
    assert_eq!(events.borrow().last().unwrap(), &SchemaEvent::Rollback { key: "auto".into(), id: "h2".into() });
    inspect::set_active(false);
}
