//! RQ-02: `MasterDetail` con righe dell'app, selezione multipla, menu contestuale, gruppi, barra di gruppo e stati.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, Render, SharedString, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{ListItem, ListStatus, MasterDetail, MasterDetailEvent, MasterDetailSelection, MenuEntry, MenuItemSpec, install, presets};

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

fn center(text: &str) -> gpui_kit::Point<gpui_kit::Pixels> {
    inspect::nodes().iter().find(|n| n.probe.text.as_deref() == Some(text) && n.probe.role == Role::ListItem).unwrap_or_else(|| panic!("manca la riga {text}")).bounds.center()
}

fn ids(v: &[&str]) -> Vec<SharedString> {
    v.iter().map(|s| SharedString::from(s.to_string())).collect()
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn righe_proprie_selezione_multipla_gruppi_e_stati(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let picked: Rc<RefCell<Vec<MasterDetailSelection>>> = Rc::default();
    let singles: Rc<RefCell<Vec<String>>> = Rc::default();
    let (p, s) = (picked.clone(), singles.clone());
    let handle: Rc<RefCell<Option<Entity<MasterDetail>>>> = Rc::default();
    let hh = handle.clone();
    let window = cx.add_window(move |window, cx| {
        let items = vec![ListItem::group("g", "Cartella"), ListItem::new("a", "Alfa"), ListItem::new("b", "Beta"), ListItem::new("c", "Gamma")];
        let md = cx.new(|cx| {
            MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx)
                .multi_select()
                .row(|it, st, _, _| div().h(px(24.)).child(format!("{}{}", it.title, if st.selected { "*" } else { "" })).into_any_element())
                .menu(|_, _| vec![MenuEntry::from(MenuItemSpec::new("Apri"))])
                .footer(|sel, _, _| (sel.len() > 1).then(|| div().child(format!("{} scelti", sel.len())).into_any_element()))
        });
        cx.subscribe(&md, move |_, _, ev: &MasterDetailSelection, _| p.borrow_mut().push(ev.clone())).detach();
        cx.subscribe(&md, move |_, _, ev: &MasterDetailEvent, _| {
            let MasterDetailEvent::Selected(id) = ev else { return };
            s.borrow_mut().push(id.to_string());
        })
        .detach();
        *hh.borrow_mut() = Some(md.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vista(md)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);

    // Il gruppo non è una riga selezionabile; le voci portano id stabili dagli id dell'app.
    let nodes = inspect::nodes();
    assert!(nodes.iter().all(|n| n.probe.text.as_deref() != Some("Cartella") || n.probe.role != Role::ListItem), "il gruppo non è una ListItem");

    // Clic semplice: una voce. Ctrl+clic: si aggiunge. Maiusc+clic: intervallo dall'ancora.
    let a = center("Alfa");
    vcx.simulate_click(a, Modifiers::default());
    draw(&mut vcx);
    let c = center("Gamma");
    vcx.simulate_click(c, Modifiers::control());
    draw(&mut vcx);
    assert_eq!(picked.borrow().last().unwrap().ids, ids(&["a", "c"]));
    assert_eq!(picked.borrow().last().unwrap().active, Some("c".into()));
    // Con due voci selezionate la barra di gruppo compare.
    let a = center("Alfa");
    vcx.simulate_click(a, Modifiers::default());
    draw(&mut vcx);
    let c = center("Gamma");
    vcx.simulate_click(c, Modifiers::shift());
    draw(&mut vcx);
    assert_eq!(picked.borrow().last().unwrap().ids, ids(&["a", "b", "c"]));

    // Tasto destro su una voce fuori dalla selezione: diventa l'unica; dentro la selezione: la selezione resta.
    let b = center("Beta");
    vcx.simulate_mouse_down(b, MouseButton::Right, Modifiers::default());
    vcx.simulate_mouse_up(b, MouseButton::Right, Modifiers::default());
    draw(&mut vcx);
    assert_eq!(picked.borrow().last().unwrap().ids, ids(&["a", "b", "c"]), "destro dentro la selezione non la cambia");
    vcx.simulate_click(a, Modifiers::default());
    draw(&mut vcx);
    let c = center("Gamma");
    vcx.simulate_mouse_down(c, MouseButton::Right, Modifiers::default());
    draw(&mut vcx);
    assert_eq!(picked.borrow().last().unwrap().ids, ids(&["c"]), "destro fuori la selezione la sostituisce");
    assert_eq!(singles.borrow().last().map(String::as_str), Some("c"));

    // Stato dell'elenco dato dall'app: le righe spariscono.
    let md = handle.borrow().clone().unwrap();
    vcx.update(|_, cx| md.update(cx, |md, cx| md.set_status(Some(ListStatus::unknown("Archivio assente").detail("Non ho potuto chiedere")), cx)));
    draw(&mut vcx);
    assert!(inspect::nodes().iter().all(|n| n.probe.role != Role::ListItem));
    vcx.update(|_, cx| md.update(cx, |md, cx| md.set_status(None, cx)));
    // Dettaglio nascosto sopra la soglia: resta solo l'elenco.
    vcx.update(|_, cx| md.update(cx, |md, cx| md.set_detail_hidden(true, cx)));
    draw(&mut vcx);
    assert!(inspect::nodes().iter().any(|n| n.probe.text.as_deref() == Some("Alfa")));
    inspect::set_active(false);
}

#[test]
fn filter_keeps_a_group_only_with_a_matching_item() {
    let items = vec![ListItem::group("g1", "Uno"), ListItem::new("a", "Alfa"), ListItem::group("g2", "Due"), ListItem::new("b", "Beta")];
    assert_eq!(kosmos::filter_items(&items, "beta"), vec![2, 3]);
    assert_eq!(kosmos::filter_items(&items, ""), vec![0, 1, 2, 3]);
    assert!(kosmos::filter_items(&items, "zzz").is_empty());
}
