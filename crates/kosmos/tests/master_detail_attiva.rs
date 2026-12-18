//! K-RG-02: rifiniture di `MasterDetail` a colonne (attivazione, tooltip di stato, azioni di riga, colore della cartella, token nelle colonne).

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Button, Column, ListCell, ListItem, MasterDetail, MasterDetailEvent, install, presets};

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

fn press(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    draw(vcx);
}

fn click(vcx: &mut VisualTestContext, p: gpui_kit::Point<gpui_kit::Pixels>, count: usize) {
    vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: p, modifiers: Modifiers::none(), click_count: count, first_mouse: false });
    vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: p, modifiers: Modifiers::none(), click_count: count });
    draw(vcx);
}

type Events = Rc<RefCell<Vec<MasterDetailEvent>>>;

fn setup(cx: &mut TestAppContext, events: &Events, build: impl FnOnce(&mut Window, &mut Context<MasterDetail>) -> MasterDetail + 'static) -> (VisualTestContext, Entity<MasterDetail>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let handle: Rc<RefCell<Option<Entity<MasterDetail>>>> = Rc::default();
    let hh = handle.clone();
    let ev = events.clone();
    let window = cx.add_window(move |window, cx| {
        let md = cx.new(|cx| build(window, cx));
        cx.subscribe(&md, move |_, _, e: &MasterDetailEvent, _| ev.borrow_mut().push(e.clone())).detach();
        *hh.borrow_mut() = Some(md.clone());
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
    let md = handle.borrow().clone().expect("elenco creato");
    (vcx, md)
}

#[gpui_kit::test]
fn doppio_clic_e_invio_attivano_la_voce_ma_non_la_cartella(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let events: Events = Rc::default();
    let (mut vcx, _md) = setup(cx, &events, |window, cx| {
        let items = vec![ListItem::folder("lab", "Laboratorio"), ListItem::new("a", "Alfa").parent("lab"), ListItem::new("b", "Beta").parent("lab")];
        MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx)
    });
    let activated = || events.borrow().iter().filter(|e| matches!(e, MasterDetailEvent::Activated(_))).count();
    click(&mut vcx, center(Role::ListItem, "Alfa"), 1);
    assert_eq!(activated(), 0, "il clic semplice non attiva");
    click(&mut vcx, center(Role::ListItem, "Beta"), 1);
    click(&mut vcx, center(Role::ListItem, "Beta"), 2);
    assert_eq!(events.borrow().last(), Some(&MasterDetailEvent::Activated("b".into())), "doppio clic");
    assert_eq!(activated(), 1);
    press(&mut vcx, "enter");
    assert_eq!(activated(), 2, "Invio sulla riga");
    click(&mut vcx, center(Role::ListItem, "Laboratorio"), 2);
    assert_eq!(activated(), 2, "la cartella non si attiva");
    inspect::set_active(false);
}

fn bounds(role: Role, text: &str) -> gpui_kit::Bounds<gpui_kit::Pixels> {
    inspect::nodes().iter().find(|n| n.probe.text.as_deref() == Some(text) && n.probe.role == role).unwrap_or_else(|| panic!("manca {text}")).bounds
}

fn with_actions(window: &mut Window, cx: &mut Context<MasterDetail>, tweak: impl FnOnce(MasterDetail) -> MasterDetail) -> MasterDetail {
    let items = vec![
        ListItem::new("host", "Host").cells(vec![ListCell::text("Host"), ListCell::text("x")]),
        ListItem::new("cart", "Cartella").cells(vec![ListCell::text("Cartella"), ListCell::text("y")]),
    ];
    let md = MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx)
        .columns(vec![Column::text("Nome").grow().min(px(100.)), Column::text("Altro").width(px(100.))])
        .row_actions(|it, _, _, _| {
            let n = if it.id == "host" { 2 } else { 1 };
            div().flex().children((0..n).map(|i| Button::new(format!("a{i}-{}", it.id), format!("A{i} {}", it.id)).ghost())).into_any_element()
        });
    tweak(md)
}

#[gpui_kit::test]
fn le_azioni_di_riga_riservano_la_stessa_larghezza_per_tutte_le_righe(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let events: Events = Rc::default();
    let (mut vcx, md) = setup(cx, &events, |window, cx| with_actions(window, cx, |m| m));
    vcx.update(|_, cx| md.update(cx, |md, cx| md.set_detail_hidden(true, cx)));
    for _ in 0..3 {
        draw(&mut vcx);
    }
    let row = bounds(Role::ListItem, "Cartella");
    let wide = bounds(Role::Button, "A1 host");
    assert!(wide.right() <= row.right(), "il pulsante più largo sta nella riga ({:?} > {:?})", wide.right(), row.right());
    inspect::set_active(false);
}

#[gpui_kit::test]
fn row_actions_width_fissa_lo_spazio_delle_azioni(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let events: Events = Rc::default();
    let (mut vcx, md) = setup(cx, &events, |window, cx| with_actions(window, cx, |m| m.row_actions_width(kosmos::Extent::Units(80))));
    vcx.update(|_, cx| md.update(cx, |md, cx| md.set_detail_hidden(true, cx)));
    for _ in 0..3 {
        draw(&mut vcx);
    }
    let row = bounds(Role::ListItem, "Host");
    let first = bounds(Role::Button, "A0 host");
    // 80 passi di 4 px = 320 px riservati a destra, più il margine della riga: i pulsanti partono ben prima del bordo.
    assert!(row.right() - first.left() >= px(320.), "slot fisso di 320 px (inizio a {:?}, bordo {:?})", first.left(), row.right());
    inspect::set_active(false);
}
