//! RQ-10: `MasterDetail` con cartelle: clic, tastiera, `MasterDetailToggle` e `MasterDetailMove` (Alt+frecce).

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{ListItem, MasterDetail, MasterDetailMove, MasterDetailSelection, MasterDetailToggle, install, presets};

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

fn visible() -> Vec<String> {
    inspect::nodes().iter().filter(|n| n.probe.role == Role::ListItem).filter_map(|n| n.probe.text.as_ref().map(|t| t.to_string())).collect()
}

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn cartelle_clic_tastiera_e_spostamenti(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let toggles: Rc<RefCell<Vec<MasterDetailToggle>>> = Rc::default();
    let moves: Rc<RefCell<Vec<MasterDetailMove>>> = Rc::default();
    let sels: Rc<RefCell<Vec<MasterDetailSelection>>> = Rc::default();
    let (t, m, s) = (toggles.clone(), moves.clone(), sels.clone());
    let window = cx.add_window(move |window, cx| {
        let items = vec![ListItem::folder("F", "Cartella"), ListItem::new("a", "Alfa").parent("F"), ListItem::new("b", "Beta").parent("F"), ListItem::new("c", "Gamma")];
        let md = cx.new(|cx| MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx).multi_select().reorder());
        cx.subscribe(&md, move |_, _, ev: &MasterDetailToggle, _| t.borrow_mut().push(ev.clone())).detach();
        cx.subscribe(&md, move |_, _, ev: &MasterDetailMove, _| m.borrow_mut().push(ev.clone())).detach();
        cx.subscribe(&md, move |_, _, ev: &MasterDetailSelection, _| s.borrow_mut().push(ev.clone())).detach();
        gpui_kit::base::Root::new(cx.new(|_| Vista(md)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);
    assert_eq!(visible(), ["Cartella", "Alfa", "Beta", "Gamma"]);

    // Clic sulla cartella: si chiude, nessuna selezione.
    vcx.simulate_click(center("Cartella"), Modifiers::default());
    draw(&mut vcx);
    assert_eq!(visible(), ["Cartella", "Gamma"]);
    assert_eq!(toggles.borrow().last(), Some(&MasterDetailToggle { id: "F".into(), open: false }));
    assert!(sels.borrow().is_empty());
    vcx.simulate_click(center("Cartella"), Modifiers::default());
    draw(&mut vcx);
    assert_eq!(visible(), ["Cartella", "Alfa", "Beta", "Gamma"]);

    // Tastiera da una voce: Alt+↓ su Alfa la porta dopo Beta, cioè in coda a F.
    vcx.simulate_click(center("Alfa"), Modifiers::default());
    draw(&mut vcx);
    vcx.simulate_keystrokes("alt-down");
    assert_eq!(moves.borrow().last(), Some(&MasterDetailMove { ids: vec!["a".into()], into: Some("F".into()), before: None }));
    // Alt+← la porta fuori dalla cartella, prima di Gamma.
    vcx.simulate_keystrokes("alt-left");
    assert_eq!(moves.borrow().last().map(|m| m.before.clone()), Some(Some("c".into())));
    // ↑ da Alfa: il cursore va sulla cartella senza cambiare la selezione; ← la chiude, → la riapre.
    let n = sels.borrow().len();
    vcx.simulate_keystrokes("up");
    assert_eq!(sels.borrow().len(), n, "su una cartella si sposta solo il cursore");
    vcx.simulate_keystrokes("left");
    draw(&mut vcx);
    assert_eq!(visible(), ["Cartella", "Gamma"]);
    vcx.simulate_keystrokes("right");
    draw(&mut vcx);
    assert_eq!(visible(), ["Cartella", "Alfa", "Beta", "Gamma"]);
    inspect::set_active(false);
}

type Log<T> = Rc<RefCell<Vec<T>>>;

/// Elenco F(a, b), c, d con `multi_select` e `reorder`; ispettore attivo.
fn setup(cx: &mut TestAppContext) -> (VisualTestContext, Log<MasterDetailMove>, Log<MasterDetailToggle>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (moves, toggles): (Log<MasterDetailMove>, Log<MasterDetailToggle>) = Default::default();
    let (m, t) = (moves.clone(), toggles.clone());
    let window = cx.add_window(move |window, cx| {
        let items = vec![
            ListItem::folder("F", "Cartella"),
            ListItem::new("a", "Alfa").parent("F"),
            ListItem::new("b", "Beta").parent("F"),
            ListItem::new("c", "Gamma"),
            ListItem::new("d", "Delta"),
        ];
        let md = cx.new(|cx| MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx).multi_select().reorder());
        cx.subscribe(&md, move |_, _, ev: &MasterDetailMove, _| m.borrow_mut().push(ev.clone())).detach();
        cx.subscribe(&md, move |_, _, ev: &MasterDetailToggle, _| t.borrow_mut().push(ev.clone())).detach();
        gpui_kit::base::Root::new(cx.new(|_| Vista(md)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);
    (vcx, moves, toggles)
}

fn bounds(text: &str) -> gpui_kit::Bounds<gpui_kit::Pixels> {
    inspect::nodes().iter().find(|n| n.probe.text.as_deref() == Some(text) && n.probe.role == Role::ListItem).unwrap_or_else(|| panic!("manca la riga {text}")).bounds
}

/// Punto della riga a frazione `frac` dell'altezza, al centro in orizzontale.
fn at(text: &str, frac: f32) -> gpui_kit::Point<gpui_kit::Pixels> {
    let b = bounds(text);
    gpui_kit::point(b.center().x, b.origin.y + b.size.height * frac)
}

fn press(vcx: &mut VisualTestContext, from: gpui_kit::Point<gpui_kit::Pixels>) {
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_move(from + gpui_kit::point(px(0.), px(6.)), MouseButton::Left, Modifiers::default());
}

fn hover(vcx: &mut VisualTestContext, to: gpui_kit::Point<gpui_kit::Pixels>) {
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
    draw(vcx);
}

fn release(vcx: &mut VisualTestContext, at: gpui_kit::Point<gpui_kit::Pixels>) {
    vcx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn drag_su_cartella_e_su_quarto_alto(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, _) = setup(cx);
    // Metà centrale di una cartella: dentro.
    press(&mut vcx, center("Gamma"));
    let to = at("Cartella", 0.5);
    hover(&mut vcx, to);
    release(&mut vcx, to);
    assert_eq!(*moves.borrow(), [MasterDetailMove { ids: vec!["c".into()], into: Some("F".into()), before: None }]);
    moves.borrow_mut().clear();
    draw(&mut vcx);
    // Quarto alto di una voce: prima di quella.
    press(&mut vcx, center("Gamma"));
    let to = at("Delta", 0.1);
    hover(&mut vcx, to);
    release(&mut vcx, to);
    assert_eq!(*moves.borrow(), [MasterDetailMove { ids: vec!["c".into()], into: None, before: Some("d".into()) }]);
    inspect::set_active(false);
}

#[gpui_kit::test]
fn drag_con_due_selezionate_esc_e_fuori(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, _) = setup(cx);
    // Ctrl+clic: Alfa e Gamma selezionate; si trascina Gamma, ids in ordine d'elenco.
    let ctrl = Modifiers { control: true, ..Default::default() };
    vcx.simulate_click(center("Alfa"), Modifiers::default());
    vcx.simulate_click(center("Gamma"), ctrl);
    draw(&mut vcx);
    press(&mut vcx, center("Gamma"));
    let to = at("Delta", 0.9);
    hover(&mut vcx, to);
    release(&mut vcx, to);
    let m = moves.borrow().clone();
    assert_eq!(m.len(), 1, "{m:?}");
    assert_eq!(m[0].ids.iter().map(|i| i.to_string()).collect::<Vec<_>>(), ["a", "c"]);
    moves.borrow_mut().clear();
    draw(&mut vcx);

    // Esc durante il trascinamento, poi rilascio sopra una voce: nessun evento.
    press(&mut vcx, center("Delta"));
    let to = at("Beta", 0.5);
    hover(&mut vcx, to);
    vcx.simulate_keystrokes("escape");
    release(&mut vcx, to);
    assert!(moves.borrow().is_empty(), "{:?}", moves.borrow());

    // Rilascio fuori dall'elenco: nessun evento.
    press(&mut vcx, center("Delta"));
    hover(&mut vcx, at("Beta", 0.5));
    let out = gpui_kit::point(px(890.), px(490.));
    hover(&mut vcx, out);
    release(&mut vcx, out);
    assert!(moves.borrow().is_empty(), "{:?}", moves.borrow());
    inspect::set_active(false);
}

#[gpui_kit::test]
fn drag_apre_la_cartella_chiusa_dopo_hover_open(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, toggles) = setup(cx);
    vcx.simulate_click(center("Cartella"), Modifiers::default());
    draw(&mut vcx);
    toggles.borrow_mut().clear();
    press(&mut vcx, center("Gamma"));
    let to = at("Cartella", 0.5);
    hover(&mut vcx, to);
    assert!(toggles.borrow().is_empty(), "si apre subito");
    let wait = presets::athena().motion.hover_open;
    vcx.executor().advance_clock(wait + std::time::Duration::from_millis(50));
    vcx.run_until_parked();
    assert_eq!(*toggles.borrow(), [MasterDetailToggle { id: "F".into(), open: true }]);
    release(&mut vcx, to);
    assert!(moves.borrow().len() <= 1);
    inspect::set_active(false);
}

fn folder_probe() -> kosmos::inspect::Probe {
    inspect::nodes().iter().find(|n| n.probe.text.as_deref() == Some("Cartella") && n.probe.role == Role::ListItem).expect("la cartella").probe.clone()
}

// RQ-15 8.2: la cartella espone all'ispettore stato aperto/chiuso e conteggio nel nome accessibile (`text` resta il titolo).
#[gpui_kit::test]
fn la_cartella_dichiara_stato_e_conteggio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, _moves, _toggles) = setup(cx);
    let aperta = folder_probe();
    assert_eq!(aperta.label.as_deref(), Some("Cartella, aperta, elementi: 2"));
    assert_eq!(aperta.level, Some(1));
    let semplice = inspect::nodes().iter().find(|n| n.probe.text.as_deref() == Some("Alfa")).expect("Alfa").probe.clone();
    assert_eq!(semplice.label, None, "una riga semplice non cambia");
    vcx.simulate_click(center("Cartella"), Modifiers::default());
    draw(&mut vcx);
    assert_eq!(folder_probe().label.as_deref(), Some("Cartella, chiusa, elementi: 2"));
    inspect::set_active(false);
}

/// Come `setup`, ma con un gruppo in mezzo e l'entità in mano al test.
fn setup_gruppo(cx: &mut TestAppContext) -> (VisualTestContext, Log<MasterDetailMove>, Entity<MasterDetail>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let moves: Log<MasterDetailMove> = Default::default();
    let slot: Rc<RefCell<Option<Entity<MasterDetail>>>> = Rc::default();
    let (m, s) = (moves.clone(), slot.clone());
    let window = cx.add_window(move |window, cx| {
        let md = cx.new(|cx| MasterDetail::new("md", voci(), None, |_, _, _| div().into_any_element(), window, cx).reorder());
        cx.subscribe(&md, move |_, _, ev: &MasterDetailMove, _| m.borrow_mut().push(ev.clone())).detach();
        *s.borrow_mut() = Some(md.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vista(md)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);
    let md = slot.borrow().clone().unwrap();
    (vcx, moves, md)
}

fn voci() -> Vec<ListItem> {
    vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta"), ListItem::group("g", "Gruppo"), ListItem::new("c", "Gamma"), ListItem::new("d", "Delta")]
}

#[gpui_kit::test]
fn un_gruppo_altrove_non_annulla_il_bersaglio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, _) = setup_gruppo(cx);
    press(&mut vcx, center("Delta"));
    let to = at("Alfa", 0.1);
    hover(&mut vcx, to);
    vcx.simulate_mouse_move(to + gpui_kit::point(px(1.), px(0.)), MouseButton::Left, Modifiers::default());
    release(&mut vcx, to);
    inspect::set_active(false);
    assert_eq!(*moves.borrow(), [MasterDetailMove { ids: vec!["d".into()], into: None, before: Some("a".into()) }]);
}

#[gpui_kit::test]
fn voci_sostituite_durante_il_trascinamento(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, md) = setup_gruppo(cx);
    let senza_gruppo = |ids: &[&'static str]| ids.iter().map(|i| ListItem::new(*i, *i)).collect::<Vec<_>>();
    // L'elenco si riordina con Delta in mano: si muove ancora Delta.
    press(&mut vcx, center("Delta"));
    draw(&mut vcx);
    md.update(&mut vcx, |m, cx| m.set_items(senza_gruppo(&["d", "c", "b", "a", "z"]), cx));
    draw(&mut vcx);
    let to = at("a", 0.1);
    hover(&mut vcx, to);
    release(&mut vcx, to);
    assert_eq!(*moves.borrow(), [MasterDetailMove { ids: vec!["d".into()], into: None, before: Some("a".into()) }]);
    // Delta sparisce e l'elenco si accorcia: nessun evento, nessun panico, anche senza altri movimenti.
    for sposta in [true, false] {
        moves.borrow_mut().clear();
        md.update(&mut vcx, |m, cx| m.set_items(voci(), cx));
        draw(&mut vcx);
        press(&mut vcx, center("Delta"));
        let to = at("Gamma", 0.1);
        hover(&mut vcx, to);
        md.update(&mut vcx, |m, cx| m.set_items(senza_gruppo(&["a"]), cx));
        draw(&mut vcx);
        let to = if sposta { at("a", 0.1) } else { to };
        if sposta {
            hover(&mut vcx, to);
        }
        release(&mut vcx, to);
        assert!(moves.borrow().is_empty(), "{:?}", moves.borrow());
    }
    inspect::set_active(false);
}

#[gpui_kit::test]
fn le_stesse_voci_ricaricate_non_perdono_il_bersaglio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, md) = setup_gruppo(cx);
    let con_cartella = || {
        let mut v = voci();
        v.insert(0, ListItem::folder("F", "Cartella"));
        v
    };
    let ricaricate: [(Vec<ListItem>, bool); 3] = [
        (con_cartella(), true),
        // Cambia solo un sottotitolo: la struttura è la stessa.
        (con_cartella().into_iter().map(|v| v.subtitle("ora")).collect(), true),
        // Un'altra voce davanti: gli indici non valgono più.
        (std::iter::once(ListItem::new("n", "Nuova")).chain(con_cartella()).collect(), false),
    ];
    for (voci, resta) in ricaricate {
        moves.borrow_mut().clear();
        md.update(&mut vcx, |m, cx| m.set_items(con_cartella(), cx));
        draw(&mut vcx);
        press(&mut vcx, center("Delta"));
        let to = at("Cartella", 0.5);
        hover(&mut vcx, to);
        // La striscia della radice compare al primo passaggio e sposta le righe: ci si riporta sulla cartella.
        let to = at("Cartella", 0.5);
        hover(&mut vcx, to);
        md.update(&mut vcx, |m, cx| m.set_items(voci, cx));
        draw(&mut vcx);
        release(&mut vcx, to);
        let attese = if resta { vec![MasterDetailMove { ids: vec!["d".into()], into: Some("F".into()), before: None }] } else { vec![] };
        assert_eq!(*moves.borrow(), attese);
    }
    inspect::set_active(false);
}

#[gpui_kit::test]
fn una_cartella_chiusa_durante_il_trascinamento_non_inghiotte_la_voce(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, moves, md) = setup_gruppo(cx);
    let items = || vec![ListItem::folder("F", "Cartella"), ListItem::new("a", "Alfa").parent("F"), ListItem::new("b", "Beta").parent("F"), ListItem::new("c", "Gamma"), ListItem::new("d", "Delta")];
    for (closed, want) in [(false, 1), (true, 0)] {
        vcx.update(|_, cx| md.update(cx, |m, cx| {
            m.set_items(items(), cx);
            m.set_collapsed(Vec::<String>::new(), cx);
        }));
        draw(&mut vcx);
        draw(&mut vcx);
        moves.borrow_mut().clear();
        // «Gamma» in coda alla cartella, sotto Beta; intanto l'app la chiude e il rilascio arriva a puntatore fermo.
        press(&mut vcx, center("Gamma"));
        let to = at("Beta", 0.9);
        hover(&mut vcx, to);
        if closed {
            vcx.update(|_, cx| md.update(cx, |m, cx| m.set_collapsed(["F"], cx)));
            draw(&mut vcx);
        }
        release(&mut vcx, to);
        assert_eq!(moves.borrow().len(), want, "chiusa: {closed}, {:?}", moves.borrow());
    }
    inspect::set_active(false);
}

#[gpui_kit::test]
fn tolta_la_riga_a_fuoco_le_frecce_continuano(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, _, md) = setup_gruppo(cx);
    let set = |vcx: &mut VisualTestContext, ids: &[&'static str]| {
        let items = ids.iter().map(|i| ListItem::new(*i, *i)).collect();
        vcx.update(|_, cx| md.update(cx, |m, cx| m.set_items(items, cx)));
        draw(vcx);
        draw(vcx);
    };
    set(&mut vcx, &["a", "b", "c", "d"]);
    vcx.simulate_click(center("b"), Modifiers::default());
    draw(&mut vcx);
    // Canc nell'app: la voce scelta sparisce e la selezione con lei.
    set(&mut vcx, &["a", "c", "d"]);
    vcx.simulate_keystrokes("down");
    draw(&mut vcx);
    assert!(md.read_with(&vcx, |m, _| m.selected().is_some()), "la tastiera è ancora nell'elenco");
    inspect::set_active(false);
}

/// Un clic fra i dati nuovi e il disegno successivo (fuori dai test GPUI non ridisegna prima dell'evento).
#[gpui_kit::test]
fn un_clic_prima_del_disegno_agisce_sulla_voce_vista(cx: &mut TestAppContext) {
    use gpui_kit::{MouseDownEvent, PlatformInput};
    let _serial = crate::serial();
    let (mut vcx, _, md) = setup_gruppo(cx);
    let list = |ids: &[&'static str]| ids.iter().map(|i| ListItem::new(*i, *i)).collect::<Vec<_>>();
    let mut click = |now: &[&'static str]| {
        vcx.update(|_, cx| md.update(cx, |m, cx| m.set_items(list(&["a", "b", "c", "d"]), cx)));
        draw(&mut vcx);
        draw(&mut vcx);
        let position = center("d");
        vcx.update(|w, cx| {
            md.update(cx, |m, cx| m.set_items(list(now), cx));
            let down = MouseDownEvent { button: MouseButton::Right, position, modifiers: Modifiers::default(), click_count: 1, first_mouse: false };
            w.dispatch_event(PlatformInput::MouseDown(down), cx);
        });
        md.read_with(&vcx, |m, _| m.selected().map(|i| i.id.to_string()))
    };
    assert_eq!(click(&["n", "a", "b", "c", "d"]).as_deref(), Some("d"), "la voce vista, non quella ora allo stesso indice");
    assert_eq!(click(&["a"]), None, "la voce non c'è più");
    inspect::set_active(false);
}
