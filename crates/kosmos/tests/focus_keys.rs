//! P-05 (CONTRATTI §C4): ordine di Tab nel guscio (rail → contenuto → ispettore), un gruppo una fermata con frecce,
//! Home e Fine, trappola e ritorno del focus negli overlay. Il focus si legge da `Probe.focused`; la pagina sta in un
//! `Root` (senza, Tab non attraversa la trappola). Un solo test: l'ispettore è globale al processo.

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, MouseButton, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::interact::FocusGroup;
use kosmos::overlays::{self, Command, Dialog, DialogAction, Side, Sheet};
use kosmos::{Button, ChipGroup, Dock, DockItem, IconName, ListRow, NavItem, Popover, Rail, Segmented, Tabs, install, menu_button, menu_item, presets};

struct Pagina;

impl Render for Pagina {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rail = Rail::new().children([("n1", "N1"), ("n2", "N2"), ("n3", "N3")].map(|(id, l)| NavItem::new(id, IconName::Plus, l).active(id == "n2")));
        let dock = Dock::new(vec![DockItem::new("d1", IconName::Plus, "D1", true), DockItem::new("d2", IconName::Plus, "D2", false), DockItem::new("d3", IconName::Plus, "D3", false)]);
        let righe = FocusGroup::new("righe").vertical().flex().flex_col().children([
            ListRow::new("l1", "L1").selected(true).on_click(|_, _, _| {}),
            ListRow::new("l2", "L2").disabled("no"),
            ListRow::new("l3", "L3").on_click(|_, _, _| {}),
        ]);
        let contenuto = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(Button::new("b1", "B1"))
            .child(dock)
            .child(Segmented::new("seg", ["S1", "S2", "S3"], 1))
            .child(Tabs::new("tabs", ["T1", "T2", "T3"], 0))
            .child(ChipGroup::new("chip", ["C1", "C2", "C3"]))
            .child(righe)
            .child(Button::new("b2", "B2"))
            .child(Popover::new("pop").trigger(Button::new("p", "P")).content(|_, _| div().flex().flex_col().child(Button::new("pc1", "PC1")).child(Button::new("pc2", "PC2"))))
            .child(menu_button("m", "M", |m, _, _| m.item(menu_item("Voce", None, None, |_, _| {})).item(menu_item("Altra", None, None, |_, _| {}))))
            .child(Button::new("dlg", "DLG").on_click(|_, w, cx| {
                overlays::open_dialog(w, cx, |_, _| Dialog::new("Titolo").actions([DialogAction::new("DA1"), DialogAction::new("DA2").primary()]))
            }))
            .child(Button::new("sht", "SHT").on_click(|_, w, cx| {
                overlays::open_sheet(w, cx, Side::Right, |_, _| Sheet::new("Foglio").body(div().flex().flex_col().child(Button::new("sh1", "SH1")).child(Button::new("sh2", "SH2"))))
            }));
        div().size_full().flex().child(div().w(px(160.)).child(rail)).child(contenuto).child(div().w(px(120.)).child(Button::new("i1", "I1")))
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
    vcx.executor().advance_clock(std::time::Duration::from_millis(600));
    draw(vcx);
}

/// Testi dei nodi a fuoco nell'ultimo fotogramma (un controllo può avere più nodi: senza doppioni).
fn focused(vcx: &mut VisualTestContext) -> Vec<String> {
    draw(vcx);
    let mut v: Vec<String> = inspect::nodes().into_iter().filter(|n| n.probe.focused).filter_map(|n| n.probe.text.map(|t| t.to_string())).collect();
    v.dedup();
    v
}

fn at(vcx: &mut VisualTestContext) -> String {
    let f = focused(vcx);
    assert!(f.len() <= 1, "più controlli a fuoco: {f:?}");
    f.into_iter().next().unwrap_or_default()
}

fn clic(vcx: &mut VisualTestContext, name: &str) {
    draw(vcx);
    let n = inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some(name)).unwrap_or_else(|| panic!("manca «{name}»"));
    let c = n.bounds.center();
    vcx.simulate_mouse_down(c, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(c, MouseButton::Left, Default::default());
    vcx.executor().advance_clock(std::time::Duration::from_millis(600));
    draw(vcx);
}

fn tab_to(vcx: &mut VisualTestContext, name: &str) {
    for _ in 0..30 {
        if at(vcx) == name {
            return;
        }
        key(vcx, "tab");
    }
    panic!("Tab non raggiunge «{name}», fermo su «{}»", at(vcx));
}

#[gpui_kit::test]
fn tab_frecce_e_trappole(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        overlays::bind_keys(cx);
    });
    let window = cx.add_window(|window, cx| {
        let pagina = cx.new(|_| Pagina);
        let host = overlays::root(pagina, window, cx);
        gpui_kit::base::Root::new(host, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(700.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    // Ordine del guscio: rail → contenuto → ispettore; un gruppo una fermata (il selezionato).
    let ordine = ["N2", "B1", "D1", "S2", "T1", "C1", "L1", "B2", "P", "M", "DLG", "SHT", "I1"];
    for nome in ordine {
        key(&mut vcx, "tab");
        assert_eq!(at(&mut vcx), nome, "Tab avanti");
    }
    key(&mut vcx, "tab");
    assert_eq!(at(&mut vcx), "N2", "Tab torna all'inizio");
    key(&mut vcx, "shift-tab");
    assert_eq!(at(&mut vcx), "I1", "Maiusc+Tab dall'inizio va in fondo");
    for nome in ordine.iter().rev().skip(1) {
        key(&mut vcx, "shift-tab");
        assert_eq!(at(&mut vcx), *nome, "Tab indietro");
    }

    // Frecce, Home e Fine: percorrono il gruppo senza uscire, a giro, saltando i disabilitati.
    let gruppi: [(&str, &[&str], &str, &str); 5] = [
        ("N2", &["N1", "N2", "N3"], "down", "up"),
        ("D1", &["D1", "D2", "D3"], "right", "left"),
        ("S2", &["S1", "S2", "S3"], "right", "left"),
        ("T1", &["T1", "T2", "T3"], "right", "left"),
        ("L1", &["L1", "L3"], "down", "up"),
    ];
    for (start, voci, avanti, indietro) in gruppi {
        tab_to(&mut vcx, start);
        key(&mut vcx, "home");
        assert_eq!(at(&mut vcx), voci[0], "{start}: Home");
        for v in &voci[1..] {
            key(&mut vcx, avanti);
            assert_eq!(at(&mut vcx), *v, "{start}: {avanti}");
        }
        key(&mut vcx, avanti);
        assert_eq!(at(&mut vcx), voci[0], "{start}: {avanti} dall'ultimo va al primo");
        key(&mut vcx, indietro);
        assert_eq!(at(&mut vcx), *voci.last().unwrap(), "{start}: {indietro} dal primo va all'ultimo");
        key(&mut vcx, "home");
        key(&mut vcx, "end");
        assert_eq!(at(&mut vcx), *voci.last().unwrap(), "{start}: Fine");
        // una sola fermata: Tab esce dal gruppo
        key(&mut vcx, "tab");
        assert!(!voci.contains(&at(&mut vcx).as_str()), "{start}: Tab esce dal gruppo");
    }
    tab_to(&mut vcx, "C1");
    key(&mut vcx, "right");
    assert_eq!(at(&mut vcx), "C2", "chip: destra");
    key(&mut vcx, "down");
    assert_eq!(at(&mut vcx), "C3", "chip: giù (gruppo che va a capo)");
    key(&mut vcx, "end");
    assert_eq!(at(&mut vcx), "C3", "chip: Fine");

    // Overlay: il focus resta dentro con Tab e torna a chi ha aperto alla chiusura.
    // Popover: contenuto con PC1, PC2.
    tab_to(&mut vcx, "P");
    clic(&mut vcx, "P"); // il Popover si apre solo con il mouse: con Invio sul bottone-innesco non si apre (da riportare)
    for _ in 0..4 {
        key(&mut vcx, "tab");
        let f = at(&mut vcx);
        assert!(["PC1", "PC2"].contains(&f.as_str()), "popover: il focus esce su «{f}»");
    }
    key(&mut vcx, "escape");
    assert_eq!(at(&mut vcx), "P", "popover: il focus torna all'innesco");

    // Menu: nessun controllo della pagina a fuoco con Tab, e alla chiusura torna l'innesco.
    tab_to(&mut vcx, "M");
    key(&mut vcx, "enter");
    for _ in 0..4 {
        key(&mut vcx, "tab");
        assert_eq!(focused(&mut vcx), Vec::<String>::new(), "menu: il focus esce nella pagina");
    }
    key(&mut vcx, "escape");
    assert_eq!(at(&mut vcx), "M", "menu: il focus torna all'innesco");

    // Dialog.
    tab_to(&mut vcx, "DLG");
    key(&mut vcx, "enter");
    let mut visti = Vec::new();
    for _ in 0..5 {
        key(&mut vcx, "tab");
        let f = at(&mut vcx);
        assert!(f.is_empty() || ["DA1", "DA2"].contains(&f.as_str()), "dialog: il focus esce su «{f}»");
        visti.push(f);
    }
    assert!(visti.iter().any(|f| f == "DA1") && visti.iter().any(|f| f == "DA2"), "dialog: Tab percorre i suoi bottoni: {visti:?}");
    key(&mut vcx, "escape");
    assert_eq!(at(&mut vcx), "DLG", "dialog: il focus torna a chi l'ha aperto");

    // Sheet.
    tab_to(&mut vcx, "SHT");
    key(&mut vcx, "enter");
    let mut visti = Vec::new();
    for _ in 0..5 {
        key(&mut vcx, "tab");
        let f = at(&mut vcx);
        assert!(f.is_empty() || ["SH1", "SH2", "Chiudi"].contains(&f.as_str()), "sheet: il focus esce su «{f}»");
        visti.push(f);
    }
    assert!(visti.iter().any(|f| f == "SH1") && visti.iter().any(|f| f == "SH2"), "sheet: Tab percorre i suoi bottoni: {visti:?}");
    key(&mut vcx, "escape");
    assert_eq!(at(&mut vcx), "SHT", "sheet: il focus torna a chi l'ha aperto");

    // Palette: aperta dal controllo a fuoco.
    tab_to(&mut vcx, "B2");
    vcx.update(|w, cx| overlays::open_palette(w, cx, vec![Command::new("a", "Voce", "Gruppo")], |_, _, _| {}));
    vcx.run_until_parked();
    for _ in 0..4 {
        key(&mut vcx, "tab");
        let f = at(&mut vcx);
        assert!(f.is_empty() || f == "Voce", "palette: il focus esce su «{f}»");
    }
    key(&mut vcx, "escape");
    assert_eq!(at(&mut vcx), "B2", "palette: il focus torna a chi l'ha aperta");
    inspect::set_active(false);
}
