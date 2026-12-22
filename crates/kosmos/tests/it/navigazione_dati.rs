//! P-13c: `Pagination` e `Stepper` (frecce, Invio, estremi spenti, evento una volta sola, ruolo ed etichetta
//! nell'ispettore) e l'azione dello stato vuoto di `DataView`.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Button, Cell, Column, DataView, PageState, Pagination, Stepper, TableSource, install, presets};

type Log = Rc<RefCell<Vec<String>>>;

struct Vista {
    log: Log,
    page: Rc<StdCell<usize>>,
    step: Rc<StdCell<usize>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (pg, st) = (self.page.clone(), self.step.clone());
        let (l1, l2) = (self.log.clone(), self.log.clone());
        let (p2, s2) = (self.page.clone(), self.step.clone());
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(20.))
            .child(Pagination::new("pag", p2.get(), 5).on_change(move |to, _, _| {
                l1.borrow_mut().push(format!("pagina{to}"));
                pg.set(to);
            }))
            .child(Stepper::new("pass", ["Account", "Dati", "Fine"], s2.get()).on_select(move |to, _, _| {
                l2.borrow_mut().push(format!("passo{to}"));
                st.set(to);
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

struct Vuota;
impl TableSource for Vuota {
    fn rows(&self) -> usize {
        0
    }
    fn cell(&self, _: usize, _: usize) -> Cell {
        Cell::Empty
    }
}

struct Vuoto {
    view: Entity<DataView>,
}
impl Render for Vuoto {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.view.clone())
    }
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn paginazione_passi_e_vista_vuota(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (log, page, step): (Log, _, _) = (Rc::default(), Rc::new(StdCell::new(0)), Rc::new(StdCell::new(1)));
    let (l, p, s) = (log.clone(), page.clone(), step.clone());
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| Vista { log: l, page: p, step: s }), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(400.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);

    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let text = |t: &str| nodes.iter().find(|n| n.probe.text.as_deref() == Some(t)).cloned().unwrap_or_else(|| panic!("manca «{t}»: {nodes:?}"));
    let prev = text("Pagina precedente");
    assert!(prev.probe.role == Role::Button && prev.probe.disabled && !prev.probe.focusable, "estremo: {prev:?}");
    let next = text("Pagina successiva");
    assert!(next.probe.role == Role::Button && next.probe.focusable && !next.probe.disabled);
    assert!(text("Pagina 1").probe.selected);
    assert!(!text("Pagina 2").probe.selected);
    let s1 = text("Passo 1: Account");
    assert!(s1.probe.role == Role::Button && s1.probe.focusable);
    assert!(text("Passo 2: Dati").probe.selected);
    assert!(text("Passo 3: Fine").probe.disabled);

    inspect::set_active(false);
    vcx.simulate_click(next.bounds.center(), kosmos_mods());
    draw(&mut vcx);
    assert_eq!(*log.borrow(), ["pagina1"]);
    // Il focus è sul bottone cliccato: Invio lo riattiva, ←/→ cambiano pagina, una chiamata a tasto.
    key(&mut vcx, "enter");
    key(&mut vcx, "right");
    key(&mut vcx, "left");
    assert_eq!(*log.borrow(), ["pagina1", "pagina2", "pagina3", "pagina2"]);
    assert_eq!(page.get(), 2);
    key(&mut vcx, "home");
    key(&mut vcx, "left"); // estremo: nessun evento
    assert_eq!(log.borrow().last().map(String::as_str), Some("pagina0"));
    assert_eq!(log.borrow().len(), 5);
    key(&mut vcx, "end");
    key(&mut vcx, "right"); // estremo
    assert_eq!((page.get(), log.borrow().len()), (4, 6));
    // L'estremo ha spento il bottone a fuoco: il fuoco è passato alla pagina corrente (5), quindi Maiusc+Tab arriva
    // alla pagina 4 e Invio la apre. Con il fuoco rimasto sul bottone spento si fermerebbe sulla pagina corrente.
    key(&mut vcx, "shift-tab");
    key(&mut vcx, "enter");
    assert_eq!((page.get(), log.borrow().last().map(String::as_str)), (3, Some("pagina3")));
    key(&mut vcx, "home");
    key(&mut vcx, "right");
    assert_eq!(page.get(), 1);

    // Passi: clic sul passo fatto, poi Invio sul passo fatto già a fuoco non lo cambia di nuovo.
    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    let first = nodes.iter().find(|n| n.probe.text.as_deref() == Some("Passo 1: Account")).expect("passo 1").clone();
    inspect::set_active(false);
    let before = log.borrow().len();
    vcx.simulate_click(first.bounds.center(), kosmos_mods());
    draw(&mut vcx);
    assert_eq!(log.borrow()[before..], ["passo0"]);
    assert_eq!(step.get(), 0);
    key(&mut vcx, "left"); // già al primo passo
    assert_eq!(log.borrow().len(), before + 1);
    key(&mut vcx, "right");
    assert_eq!(log.borrow().last().map(String::as_str), Some("passo1"));
    // Il passo a fuoco si spegne tornando indietro: il fuoco segue il passo corrente.
    key(&mut vcx, "right");
    key(&mut vcx, "left");
    key(&mut vcx, "shift-tab");
    key(&mut vcx, "enter");
    assert_eq!((step.get(), log.borrow().last().map(String::as_str)), (0, Some("passo0")));

    // DataView vuota: l'azione compare, nell'ispettore come bottone.
    let held: Rc<RefCell<Option<Entity<DataView>>>> = Rc::default();
    let h = held.clone();
    let w2 = cx.add_window(|window, cx| {
        let view = cx.new(|cx| {
            DataView::new("vuota", vec![Column::text("Fonte")], Vuota, window, cx)
                .empty_action(|_, _| Button::new("aggiungi", "Aggiungi una fonte").into_any_element())
        });
        *h.borrow_mut() = Some(view.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vuoto { view }), window, cx)
    });
    let mut v2 = VisualTestContext::from_window(w2.into(), cx);
    v2.simulate_resize(size(px(700.), px(400.)));
    let has_action = |v: &mut VisualTestContext| {
        draw(v);
        draw(v);
        inspect::nodes().iter().any(|n| n.probe.text.as_deref() == Some("Aggiungi una fonte") && n.probe.role == Role::Button && n.probe.focusable)
    };
    inspect::set_active(true);
    assert!(has_action(&mut v2), "tabella senza righe: {:?}", inspect::nodes());
    let view = held.borrow().clone().expect("vista");
    v2.update(|_, cx| view.update(cx, |v, cx| v.set_state(PageState::empty("Nessuna fonte"), cx)));
    assert!(has_action(&mut v2), "PageState::Empty: {:?}", inspect::nodes());
    v2.update(|_, cx| view.update(cx, |v, cx| v.set_state(PageState::error("Rotto"), cx)));
    assert!(!has_action(&mut v2));
    inspect::set_active(false);
}

fn kosmos_mods() -> gpui_kit::Modifiers {
    gpui_kit::Modifiers::default()
}
