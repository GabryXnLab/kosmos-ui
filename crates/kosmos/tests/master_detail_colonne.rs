//! RQ-18: `MasterDetail` a colonne con azioni di riga: il clic su un'azione non seleziona né apre la riga, il clic
//! sulla riga sì; cartelle e celle vivono nello stesso elenco.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Button, Column, ListCell, ListItem, MasterDetail, MasterDetailSelection, Tone, install, presets};

struct Vista(Entity<MasterDetail>);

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

fn center(role: Role, text: &str) -> gpui_kit::Point<gpui_kit::Pixels> {
    inspect::nodes().iter().find(|n| n.probe.text.as_deref() == Some(text) && n.probe.role == role).unwrap_or_else(|| panic!("manca {text}")).bounds.center()
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn il_clic_su_un_azione_non_seleziona_la_riga(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let picked: Rc<RefCell<Vec<MasterDetailSelection>>> = Rc::default();
    let acted: Rc<RefCell<Vec<String>>> = Rc::default();
    let (p, a) = (picked.clone(), acted.clone());
    let window = cx.add_window(move |window, cx| {
        let items = vec![
            ListItem::folder("lab", "Laboratorio"),
            ListItem::new("alfa", "Alfa").parent("lab").cells(vec![ListCell::text("Alfa"), ListCell::status("In linea", Tone::Ok), ListCell::number(82.)]),
            ListItem::new("beta", "Beta").parent("lab").cells(vec![ListCell::text("Beta"), ListCell::status("Ignoto", Tone::Unknown), ListCell::number(None)]),
        ];
        let cols = vec![Column::text("Nome").grow().min(px(100.)), Column::status("Stato").width(px(120.)), Column::number("Carico", 0).width(px(100.)).priority(1)];
        let md = cx.new(|cx| {
            MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx)
                .columns(cols)
                .ratio(0.6)
                .min(300., 200.)
                .on_ratio_change(|_, _, _| {})
                .row_actions(move |it, _, _, _| {
                    let (a, id) = (a.clone(), it.id.to_string());
                    Button::new(format!("act-{id}"), format!("Apri {id}")).ghost().on_click(move |_, _, _| a.borrow_mut().push(id.clone())).into_any_element()
                })
        });
        cx.subscribe(&md, move |_, _, ev: &MasterDetailSelection, _| p.borrow_mut().push(ev.clone())).detach();
        gpui_kit::base::Root::new(cx.new(|_| Vista(md)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1200.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    for _ in 0..3 {
        draw(&mut vcx);
    }
    inspect::set_active(true);
    draw(&mut vcx);

    vcx.simulate_click(center(Role::Button, "Apri alfa"), Modifiers::default());
    draw(&mut vcx);
    assert_eq!(*acted.borrow(), ["alfa"], "l'azione scatta");
    assert!(picked.borrow().is_empty(), "e la riga non si seleziona");

    vcx.simulate_click(center(Role::ListItem, "Alfa"), Modifiers::default());
    draw(&mut vcx);
    assert_eq!(picked.borrow().last().and_then(|s| s.active.clone()).as_deref(), Some("alfa"));
    assert_eq!(acted.borrow().len(), 1, "il clic sulla riga non lancia l'azione");
    inspect::set_active(false);
}
