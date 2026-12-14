//! Ispettore testuale (S-05): l'albero dei controlli registrato al prepaint, con bounds, ruolo, testo e stato.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Button, Checkbox, ListRow, install, presets};

struct Vista;

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(Button::new("salva", "Salva").disabled(true))
            .child(Checkbox::new("spunta", true, "Ricordami"))
            .child(ListRow::new("riga", "Analisi 1").selected(true))
    }
}

fn disegna(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

// Un solo test: `set_active` è globale al processo e i test girano in parallelo.
#[gpui_kit::test]
fn l_albero_ha_rettangolo_testo_e_stato_dei_controlli(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();

    disegna(&mut vcx);
    assert!(inspect::nodes().is_empty(), "ispettore spento: nessun nodo");

    inspect::set_active(true);
    disegna(&mut vcx);
    let nodes = inspect::nodes();
    let find = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));

    let b = find("salva");
    assert_eq!((b.probe.role, b.probe.text.as_deref(), b.probe.disabled), (Role::Button, Some("Salva"), true));
    assert_eq!((b.bounds.origin.x, b.bounds.origin.y), (px(10.), px(10.)), "il padding della vista");
    assert!(b.bounds.size.width > px(20.) && b.visible);

    let c = find("spunta");
    assert_eq!((c.probe.role, c.probe.text.as_deref(), c.probe.checked), (Role::Checkbox, Some("Ricordami"), Some(true)));
    assert!(c.bounds.origin.y >= b.bounds.origin.y + b.bounds.size.height + px(8.), "la casella sta sotto il bottone");

    let r = find("riga");
    assert_eq!((r.probe.role, r.probe.text.as_deref(), r.probe.selected), (Role::ListItem, Some("Analisi 1"), true));
    assert_eq!(nodes.len(), 3, "un nodo per controllo, un solo fotogramma");

    let json = inspect::to_json(size(px(600.), px(400.)), px(24.));
    assert!(json.contains(r#""id": "salva", "role": "button", "text": "Salva", "label": null, "level": null, "bounds": {"x": 10.0, "y": 10.0"#), "{json}");
    assert!(json.contains(r#""checked": true"#) && json.contains(r#""viewport": {"w": 600, "h": 400}"#), "{json}");
    inspect::set_active(false);
}
