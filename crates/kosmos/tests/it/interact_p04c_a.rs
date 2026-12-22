//! P-04c-A: i controlli grezzi di `modules/` (PageHeader «indietro», giorni di MiniMonth, righe di MasterDetail, azione
//! della tessera di Timeline in griglia settimanale) passano dal nucleo: Tab, Invio e Spazio, clic, ruolo, etichetta e
//! stato nell'ispettore.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{CalDate, ListItem, MasterDetail, MasterDetailEvent, MiniMonth, MiniMonthEvent, PageHeader, Timeline, TimelineDay, TimelineItem, install, presets};

type Log = Rc<RefCell<Vec<String>>>;

struct Vista {
    log: Log,
    mini: Entity<MiniMonth>,
    list: Entity<MasterDetail>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (l1, l2) = (self.log.clone(), self.log.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(PageHeader::new("Titolo").back("Torna", move |_, _| l1.borrow_mut().push("indietro".into())))
            .child(div().h(px(300.)).child(self.mini.clone()))
            .child(div().h(px(160.)).child(self.list.clone()))
            .child(
                Timeline::new(vec![TimelineDay::new("Lun", "12").items([TimelineItem::new("t1", "Lezione").action("Apri lezione", move |_, _| l2.borrow_mut().push("azione".into()))])])
                    .week_grid(),
            )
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
fn controlli_dei_moduli_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Log = Rc::default();
    let list_picked = Rc::new(std::cell::Cell::new(false));
    let lp = list_picked.clone();
    let window = cx.add_window(|window, cx| {
        let mini = cx.new(|cx| {
            let mut m = MiniMonth::new(CalDate::new(2026, 11, 12), cx);
            m.set_today(CalDate::new(2026, 11, 12), cx);
            m
        });
        let list = cx.new(|cx| {
            MasterDetail::new("md", vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta")], None, |_, _, _| div().into_any_element(), window, cx)
        });
        let l = log.clone();
        cx.subscribe(&mini, move |_, _, ev: &MiniMonthEvent, _| {
            if let MiniMonthEvent::Select(d) = ev {
                l.borrow_mut().push(format!("giorno{}", d.d));
            }
        })
        .detach();
        cx.subscribe(&list, move |_, _, _: &MasterDetailEvent, _| lp.set(true)).detach();
        gpui_kit::base::Root::new(cx.new(|_| Vista { log: log.clone(), mini, list }), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(900.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);

    // Tab: il primo controllo è «indietro»; Invio lo attiva, Spazio lo riattiva.
    vcx.simulate_keystrokes("tab");
    draw(&mut vcx);
    key(&mut vcx, "enter");
    key(&mut vcx, "space");
    assert_eq!(*log.borrow(), ["indietro", "indietro"]);

    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let find = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).cloned().unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));
    let back = find("kosmos-page-back");
    assert_eq!((back.probe.role, back.probe.text.as_deref(), back.probe.focusable), (Role::Button, Some("Torna"), true));
    let day = nodes.iter().find(|n| n.probe.text.as_deref() == Some("12 novembre")).expect("giorno del mini-calendario");
    assert!(day.probe.role == Role::Button && day.probe.focusable && !day.probe.selected);
    let riga = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Beta")).expect("riga");
    assert!(riga.probe.role == Role::ListItem && riga.probe.focusable);
    let az = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Apri lezione")).expect("azione della tessera");
    assert!(az.probe.role == Role::Button && az.probe.focusable);

    let before = log.borrow().len();
    vcx.simulate_click(day.bounds.center(), Modifiers::default());
    vcx.simulate_click(riga.bounds.center(), Modifiers::default());
    vcx.simulate_click(az.bounds.center(), Modifiers::default());
    let new = log.borrow()[before..].to_vec();
    assert!(new.contains(&"giorno12".to_string()) && new.contains(&"azione".to_string()) && list_picked.get(), "{new:?}");
    inspect::set_active(false);
}
