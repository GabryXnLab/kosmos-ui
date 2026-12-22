//! P-04b lotto 2: ListRow, Pill, Card, NavItem e Dock passano dal nucleo dell'interazione. Tab li raggiunge in
//! ordine, Invio e Spazio li attivano, la riga negata resta fuori dalla tabulazione ma annunciata, l'ispettore dà
//! ruolo, etichetta e stato.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Card, Dock, DockItem, IconName, ListRow, NavItem, Pill, install, presets};

struct Vista(Rc<Cell<[u32; 6]>>);

fn bump(c: &Rc<Cell<[u32; 6]>>, i: usize) -> impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static {
    let c = c.clone();
    move |_, _, _| {
        let mut v = c.get();
        v[i] += 1;
        c.set(v);
    }
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let c = &self.0;
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(ListRow::new("riga", "Documento").selected(true).on_click(bump(c, 0)))
            .child(ListRow::new("negata", "Cestino").disabled("sola lettura").on_click(bump(c, 1)))
            .child(Pill::new("Filtro").id("pill").on_click(bump(c, 2)))
            .child(Card::new().id("card").on_click(bump(c, 3)).child(div().h(px(20.))))
            .child(NavItem::new("nav", IconName::Settings, "Impostazioni").active(true).on_click(bump(c, 4)))
            .child(Dock::new(vec![DockItem::new("dock", IconName::Settings, "Home", false).on_click(bump(c, 5))]))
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

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn lista_pillola_carta_e_navigazione_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let counts = Rc::new(Cell::new([0; 6]));
    let vista = cx.new(|_| Vista(counts.clone()));
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(vista.clone(), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(400.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);

    // Tab in ordine: riga (Invio), pillola (Spazio), carta (Invio), voce di rail (Spazio), voce del dock (Invio);
    // la riga negata è saltata e non conta nulla.
    for (i, k) in ["enter", "space", "enter", "space", "enter"].into_iter().enumerate() {
        vcx.simulate_keystrokes("tab");
        draw(&mut vcx);
        key(&mut vcx, k);
        let slot = [0, 2, 3, 4, 5][i];
        assert_eq!(counts.get()[slot], 1, "controllo {slot} dopo Tab + {k}: {:?}", counts.get());
    }
    assert_eq!(counts.get()[1], 0, "la riga negata non si attiva");

    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let find = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).cloned().unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));
    let riga = find("riga");
    assert_eq!((riga.probe.role, riga.probe.text.as_deref(), riga.probe.focusable, riga.probe.selected), (Role::ListItem, Some("Documento"), true, true));
    let negata = find("negata");
    assert_eq!((negata.probe.role, negata.probe.text.as_deref(), negata.probe.focusable, negata.probe.disabled), (Role::ListItem, Some("Cestino"), false, true));
    vcx.simulate_click(negata.bounds.center(), Modifiers::default());
    assert_eq!(counts.get()[1], 0, "clic sulla riga negata");
    let pill = find("pill");
    assert_eq!((pill.probe.role, pill.probe.text.as_deref(), pill.probe.focusable), (Role::Pill, Some("Filtro"), true));
    assert_eq!((find("card").probe.role, find("card").probe.focusable), (Role::Card, true));
    let nav = find("nav");
    assert_eq!((nav.probe.role, nav.probe.text.as_deref(), nav.probe.selected), (Role::Button, Some("Impostazioni"), true));
    assert_eq!((find("dock").probe.role, find("dock").probe.text.as_deref()), (Role::Button, Some("Home")));
    vcx.simulate_click(pill.bounds.center(), Modifiers::default());
    assert_eq!(counts.get()[2], 2, "clic sulla pillola");
    inspect::set_active(false);
}
