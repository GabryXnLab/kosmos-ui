//! `ToolGrid`: dopo aver digitato nella ricerca, frecce e Invio aprono la card selezionata.
use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{Entity, SharedString, TestAppContext, VisualTestContext, size, px};
use kosmos::{IconName, IconSource, ToolCategory, ToolEntry, ToolGrid, install, presets};

fn setup(cx: &mut TestAppContext) -> (Entity<ToolGrid>, VisualTestContext, Rc<RefCell<Vec<SharedString>>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let cats = vec![ToolCategory::new("calcolo", "Calcolo", IconSource::from(IconName::Search)), ToolCategory::new("algebra", "Algebra", IconSource::from(IconName::Search))];
        let t = |id: &'static str, name: &'static str, cat: &'static str, sum: &'static str| ToolEntry::new(id, name, cat, IconSource::from(IconName::Search)).summary(sum);
        let tools = vec![
            t("derivata", "Derivate", "calcolo", "Deriva una funzione"),
            t("integrale", "Integrali", "calcolo", "Calcola integrali"),
            t("limite", "Limiti", "calcolo", "Calcola un limite, anche derivato"),
            t("equazioni", "Equazioni", "algebra", "Trova le soluzioni"),
        ];
        ToolGrid::new("t", tools, cats, window, cx)
    });
    let grid = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    vcx.update(|_, cx| grid.update(cx, |g, _| g.on_open(move |id, _, _| l.borrow_mut().push(id.clone()))));
    vcx.simulate_resize(size(px(900.), px(700.)));
    frames(&mut vcx);
    vcx.update(|w, cx| grid.update(cx, |g, cx| g.focus_search(w, cx)));
    (grid, vcx, log)
}

fn frames(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
}

#[gpui_kit::test]
fn invio_dopo_la_ricerca_apre_il_primo_risultato(cx: &mut TestAppContext) {
    let (_grid, mut vcx, log) = setup(cx);
    vcx.simulate_input("der");
    frames(&mut vcx);
    vcx.simulate_keystrokes("enter");
    frames(&mut vcx);
    assert_eq!(*log.borrow(), vec![SharedString::from("derivata")]);
}

#[gpui_kit::test]
fn freccia_giu_e_invio_aprono_la_card_selezionata(cx: &mut TestAppContext) {
    let (_grid, mut vcx, log) = setup(cx);
    vcx.simulate_input("der");
    frames(&mut vcx);
    // Risultati: Derivate (nome), Limiti (descrizione contiene «derivato»). Il primo tasto sceglie la prima card.
    vcx.simulate_keystrokes("down");
    frames(&mut vcx);
    vcx.simulate_keystrokes("enter");
    frames(&mut vcx);
    assert_eq!(*log.borrow(), vec![SharedString::from("derivata")]);
}

#[gpui_kit::test]
fn freccia_destra_dalla_ricerca_sposta_la_selezione(cx: &mut TestAppContext) {
    let (_grid, mut vcx, log) = setup(cx);
    vcx.simulate_input("der");
    frames(&mut vcx);
    vcx.simulate_keystrokes("down right enter");
    frames(&mut vcx);
    assert_eq!(*log.borrow(), vec![SharedString::from("limite")]);
}

#[gpui_kit::test]
fn preferiti_cambiati_non_spostano_la_card_scelta(cx: &mut TestAppContext) {
    let (grid, mut vcx, log) = setup(cx);
    vcx.simulate_keystrokes("down");
    frames(&mut vcx);
    // La sezione dei preferiti compare davanti: la posizione scelta indicherebbe un altro strumento.
    vcx.update(|_, cx| grid.update(cx, |g, cx| g.set_favorites(vec!["equazioni".into()], cx)));
    frames(&mut vcx);
    vcx.simulate_keystrokes("enter");
    frames(&mut vcx);
    assert!(!log.borrow().contains(&SharedString::from("equazioni")), "{:?}", log.borrow());
}
