//! Caccia su `MasterDetail`, settimana del `Calendar` e `ThreePane`: dati che cambiano sotto selezione, fuoco e gesti.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent, PlatformInput, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{CalDate, CalEvent, CalRange, Calendar, CalendarEvent, ListItem, MasterDetail, SidePane, ThreePane, install, presets};

const THU: CalDate = CalDate::new(2026, 11, 12);

struct Vista<V>(Entity<V>);

impl<V: Render> Render for Vista<V> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn avvia<V: Render>(cx: &mut TestAppContext, w: f32, make: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static) -> (Entity<V>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        cx.set_reduce_motion(true);
    });
    let handle: Rc<RefCell<Option<Entity<V>>>> = Rc::default();
    let h = handle.clone();
    let window = cx.add_window(move |window, cx| {
        let view = cx.new(|cx| make(window, cx));
        *h.borrow_mut() = Some(view.clone());
        gpui_kit::base::Root::new(cx.new(|_| Vista(view)), window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(w), px(700.)));
    vcx.update(|w, _| w.activate_window());
    for _ in 0..3 {
        draw(&mut vcx);
    }
    let view = handle.borrow().clone().expect("vista creata");
    (view, vcx)
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn settimana(cx: &mut TestAppContext, events: Vec<CalEvent>) -> (Entity<Calendar>, VisualTestContext, Rc<RefCell<Vec<CalendarEvent>>>) {
    let (cal, mut vcx) = avvia(cx, 1000., Calendar::new);
    let log: Rc<RefCell<Vec<CalendarEvent>>> = Rc::default();
    let l = log.clone();
    vcx.update(|_, cx| {
        cx.subscribe(&cal, move |_, ev: &CalendarEvent, _| l.borrow_mut().push(ev.clone())).detach();
        cal.update(cx, |c, cx| {
            c.set_anchor(events.first().map_or(THU, |e| e.range.start.date), cx);
            c.set_events(events, cx);
        });
    });
    for _ in 0..3 {
        draw(&mut vcx);
    }
    (cal, vcx, log)
}

/// Punto della griglia al giorno `day` (0 = lunedì) e minuto `min`.
fn at(cal: &Entity<Calendar>, vcx: &VisualTestContext, day: usize, min: f32) -> gpui_kit::Point<gpui_kit::Pixels> {
    let (b, hh) = vcx.read(|cx| (cal.read(cx).grid_bounds(), cal.read(cx).hour_height()));
    point(b.origin.x + b.size.width * ((day as f32 + 0.5) / 7.), b.origin.y + px((min - 8. * 60.) / 60. * hh))
}

fn event(id: &str, date: CalDate, from: i32) -> CalEvent {
    CalEvent::new(id.to_string(), id.to_string(), CalRange::on_day(date, from, from + 60))
}

/// Il tasto premuto arriva dopo `set_events` e prima del ridisegno: la scheda porta ancora il vecchio indice.
fn premi_dopo_nuovi_eventi(cx: &mut TestAppContext, nuovi: Vec<CalEvent>) -> (Option<String>, Vec<CalendarEvent>) {
    let (cal, mut vcx, log) = settimana(cx, vec![event("a", THU.add_days(-1), 600), event("b", THU, 600)]);
    let position = at(&cal, &vcx, 3, 630.);
    vcx.update(|w, cx| {
        cal.update(cx, |c, cx| c.set_events(nuovi, cx));
        let down = MouseDownEvent { button: MouseButton::Left, position, modifiers: Modifiers::none(), click_count: 1, first_mouse: false };
        w.dispatch_event(PlatformInput::MouseDown(down), cx);
    });
    vcx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    let sel = vcx.read(|cx| cal.read(cx).selected().map(ToString::to_string));
    let log = log.borrow().clone();
    (sel, log)
}

#[gpui_kit::test]
fn settimana_scheda_premuta_dopo_eventi_tolti(cx: &mut TestAppContext) {
    let (sel, log) = premi_dopo_nuovi_eventi(cx, Vec::new());
    assert_eq!(sel, None);
    assert!(log.is_empty(), "{log:?}");
}

#[gpui_kit::test]
fn settimana_scheda_premuta_dopo_eventi_spostati_di_posto(cx: &mut TestAppContext) {
    // Un evento in più davanti: l'indice 1 ora è di «a», la scheda premuta è di «b».
    let nuovi = vec![event("z", THU.add_days(-2), 600), event("a", THU.add_days(-1), 600), event("b", THU, 600)];
    let (sel, log) = premi_dopo_nuovi_eventi(cx, nuovi);
    assert_eq!(sel.as_deref(), Some("b"));
    assert_eq!(log, vec![CalendarEvent::Select("b".into())]);
}

#[gpui_kit::test]
fn settimana_tutto_il_giorno_su_piu_giorni_ha_un_fuoco_solo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let ferie = CalEvent::new("f", "Ferie", CalRange::new(CalRange::on_day(THU, 0, 0).start, CalRange::on_day(THU.add_days(2), 0, 0).end)).all_day(true);
    let (_cal, mut vcx, _log) = settimana(cx, vec![ferie]);
    inspect::set_active(true);
    draw(&mut vcx);
    let chip = || inspect::nodes().into_iter().filter(|n| n.probe.text.as_deref() == Some("Ferie") && n.probe.role == Role::Button).collect::<Vec<_>>();
    assert_eq!(chip().len(), 3, "una chip per giorno");
    let mut massimo = 0;
    for _ in 0..12 {
        vcx.simulate_keystrokes("tab");
        draw(&mut vcx);
        massimo = massimo.max(chip().iter().filter(|n| n.probe.focused).count());
    }
    inspect::set_active(false);
    assert_eq!(massimo, 1, "le chip dello stesso evento non condividono il fuoco");
}

#[gpui_kit::test]
fn settimana_a_cavallo_d_anno(cx: &mut TestAppContext) {
    // Settimana 28 dic 2026 – 3 gen 2027: da giovedì 31 a venerdì 1.
    let nye = CalDate::new(2026, 12, 31);
    let (cal, mut vcx, log) = settimana(cx, vec![event("a", nye, 600)]);
    let (from, to) = (at(&cal, &vcx, 3, 630.), at(&cal, &vcx, 4, 630.));
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    let range = CalRange::on_day(CalDate::new(2027, 1, 1), 600, 660);
    assert_eq!(*log.borrow(), vec![CalendarEvent::Move { id: "a".into(), range }]);
    assert_eq!(nye.iso_week(), 53);
    assert_eq!(CalDate::new(2027, 1, 1).week_start(), CalDate::new(2026, 12, 28));
}

#[gpui_kit::test]
fn settimana_del_cambio_d_ora(cx: &mut TestAppContext) {
    // Il calendario non ha fusi: domenica 25 ottobre 2026 (ora solare) è un giorno di 1440 minuti come gli altri.
    let sab = CalDate::new(2026, 10, 24);
    let (cal, mut vcx, log) = settimana(cx, vec![event("a", sab, 600)]);
    let (from, to) = (at(&cal, &vcx, 5, 630.), at(&cal, &vcx, 6, 630.));
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    assert_eq!(*log.borrow(), vec![CalendarEvent::Move { id: "a".into(), range: CalRange::on_day(sab.add_days(1), 600, 660) }]);
}

#[gpui_kit::test]
fn settimana_senza_larghezza_non_va_in_errore(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = settimana(cx, vec![event("a", THU, 600)]);
    vcx.simulate_resize(size(px(0.), px(0.)));
    draw(&mut vcx);
    vcx.simulate_mouse_down(point(px(0.), px(0.)), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(point(px(0.), px(0.)), MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    assert!(log.borrow().is_empty());
    assert_eq!(vcx.read(|cx| cal.read(cx).anchor()), THU);
}

fn elenco(cx: &mut TestAppContext, w: f32, items: Vec<ListItem>) -> (Entity<MasterDetail>, VisualTestContext) {
    avvia(cx, w, move |window, cx| MasterDetail::new("md", items, None, |_, _, _| div().into_any_element(), window, cx).multi_select())
}

fn riga(vcx: &mut VisualTestContext, testo: &str) -> Option<gpui_kit::Point<gpui_kit::Pixels>> {
    draw(vcx);
    inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some(testo) && n.probe.role == Role::ListItem).map(|n| n.bounds.center())
}

#[gpui_kit::test]
fn elenco_scelta_dall_app_porta_con_se_il_cursore(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let items = vec![ListItem::folder("F", "Cartella"), ListItem::new("x", "Xi").parent("F"), ListItem::new("a", "Alfa"), ListItem::new("b", "Beta")];
    let (md, mut vcx) = elenco(cx, 900., items);
    inspect::set_active(true);
    let p = riga(&mut vcx, "Cartella").expect("cartella");
    vcx.simulate_click(p, Modifiers::default());
    vcx.update(|_, cx| md.update(cx, |m, cx| m.select("a", cx)));
    draw(&mut vcx);
    vcx.simulate_keystrokes("down");
    inspect::set_active(false);
    assert_eq!(vcx.read(|cx| md.read(cx).selected_ids()), vec!["b"], "↓ parte dalla voce scelta, non dalla cartella di prima");
}

#[gpui_kit::test]
fn elenco_compatto_la_voce_tolta_non_lascia_aperto_il_dettaglio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (md, mut vcx) = elenco(cx, 600., vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta")]);
    inspect::set_active(true);
    let p = riga(&mut vcx, "Alfa").expect("riga");
    vcx.simulate_click(p, Modifiers::default());
    assert!(riga(&mut vcx, "Beta").is_none(), "compatto: il dettaglio al posto dell'elenco");
    vcx.update(|_, cx| md.update(cx, |m, cx| m.set_items(vec![ListItem::new("b", "Beta")], cx)));
    assert!(riga(&mut vcx, "Beta").is_some(), "tolta la voce aperta, torna l'elenco");
    vcx.update(|_, cx| md.update(cx, |m, cx| m.select("b", cx)));
    let elenco = riga(&mut vcx, "Beta");
    inspect::set_active(false);
    assert!(elenco.is_some(), "`select` non apre il dettaglio");
}

#[gpui_kit::test]
fn elenco_compatto_ctrl_clic_che_svuota_non_lascia_aperto_il_dettaglio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (md, mut vcx) = elenco(cx, 600., vec![ListItem::new("a", "Alfa"), ListItem::new("b", "Beta")]);
    inspect::set_active(true);
    // Voce aperta, ritorno all'elenco largo e compatto di nuovo, poi Ctrl+clic che la toglie.
    let p = riga(&mut vcx, "Alfa").expect("riga");
    vcx.simulate_click(p, Modifiers::default());
    vcx.simulate_resize(size(px(900.), px(700.)));
    let p = riga(&mut vcx, "Alfa").expect("riga larga");
    vcx.simulate_click(p, Modifiers::control());
    assert!(vcx.read(|cx| md.read(cx).selected_ids()).is_empty());
    vcx.simulate_resize(size(px(600.), px(700.)));
    vcx.update(|_, cx| md.update(cx, |m, cx| m.select("b", cx)));
    let elenco = riga(&mut vcx, "Beta");
    inspect::set_active(false);
    assert!(elenco.is_some(), "`select` non apre il dettaglio");
}

#[gpui_kit::test]
fn elenco_vuoto_o_svuotato_regge_tasti_e_scelte(cx: &mut TestAppContext) {
    let (md, mut vcx) = elenco(cx, 900., vec![ListItem::folder("F", "Cartella"), ListItem::new("x", "Xi").parent("F")]);
    vcx.update(|_, cx| md.update(cx, |m, cx| m.select("x", cx)));
    vcx.update(|_, cx| md.update(cx, |m, cx| m.set_items(Vec::new(), cx)));
    draw(&mut vcx);
    vcx.simulate_keystrokes("tab up down left right alt-up enter space escape");
    vcx.update(|_, cx| {
        md.update(cx, |m, cx| {
            m.select("x", cx);
            m.open_detail(cx);
            m.set_collapsed(["F"], cx);
        })
    });
    draw(&mut vcx);
    assert!(vcx.read(|cx| md.read(cx).selected().is_none()));
}

struct Pagina {
    fonti: bool,
}

impl Render for Pagina {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let left = self.fonti.then(|| SidePane::left("fonti", "Fonti", div()).toggle_tooltip("Apri fonti"));
        let mut t = ThreePane::new().id("t").compact_below(px(720.)).center("centro");
        if let Some(l) = left {
            t = t.left(l);
        }
        div().w(px(600.)).h(px(500.)).child(t)
    }
}

#[gpui_kit::test]
fn cassetto_di_un_pannello_tolto_non_riappare(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (page, mut vcx) = avvia(cx, 600., |_, _| Pagina { fonti: true });
    let close = vcx.update(|_, cx| kosmos::Labels::get(cx).common.close.to_string());
    inspect::set_active(true);
    let find = |vcx: &mut VisualTestContext, t: &str| {
        draw(vcx);
        inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some(t)).map(|n| n.bounds.center())
    };
    let p = find(&mut vcx, "Apri fonti").expect("striscia");
    vcx.simulate_click(p, Modifiers::default());
    assert!(find(&mut vcx, &close).is_some(), "aperto");
    for fonti in [false, true] {
        vcx.update(|_, cx| page.update(cx, |v, cx| {
            v.fonti = fonti;
            cx.notify();
        }));
        draw(&mut vcx);
    }
    let again = find(&mut vcx, &close);
    inspect::set_active(false);
    assert!(again.is_none(), "il pannello tornato ha il cassetto chiuso");
}

#[gpui_kit::test]
fn settimana_tutto_il_giorno_oltre_il_terzo_dice_quanti_mancano(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let events = (0..5).map(|i| CalEvent::new(format!("g{i}"), format!("G{i}"), CalRange::on_day(THU, 0, 0)).all_day(true)).collect();
    let (_cal, mut vcx, _log) = settimana(cx, events);
    let atteso = vcx.read(|cx| kosmos::Labels::get(cx).calendar.more.replace("{n}", "2"));
    inspect::set_active(true);
    draw(&mut vcx);
    let nodes = inspect::nodes();
    inspect::set_active(false);
    let ha = |t: &str| nodes.iter().any(|n| n.probe.text.as_deref() == Some(t));
    assert!(ha("G2") && !ha("G3"), "tre chip");
    assert!(ha(&atteso), "{atteso}");
}

/// Trascina «a» da giovedì a venerdì chiamando `set_anchor(anchor)` a metà gesto.
fn trascina_con_set_anchor(cx: &mut TestAppContext, anchor: CalDate) -> Vec<CalendarEvent> {
    let (cal, mut vcx, log) = settimana(cx, vec![event("a", THU, 600)]);
    let (from, to) = (at(&cal, &vcx, 3, 630.), at(&cal, &vcx, 4, 630.));
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.set_anchor(anchor, cx)));
    draw(&mut vcx);
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
    log.borrow().clone()
}

#[gpui_kit::test]
fn settimana_cambiata_durante_il_trascinamento_lo_annulla(cx: &mut TestAppContext) {
    let log = trascina_con_set_anchor(cx, THU.add_days(7));
    assert!(log.is_empty(), "{log:?}");
}

#[gpui_kit::test]
fn settimana_stesso_periodo_non_annulla_il_trascinamento(cx: &mut TestAppContext) {
    let log = trascina_con_set_anchor(cx, THU.add_days(1));
    let range = CalRange::on_day(THU.add_days(1), 600, 660);
    assert_eq!(log, vec![CalendarEvent::Move { id: "a".into(), range }]);
}

#[gpui_kit::test]
fn settimana_eventi_brevissimi_o_senza_durata_si_vedono_e_si_scelgono(cx: &mut TestAppContext) {
    let zero = CalEvent::new("z", "Zero", CalRange::on_day(THU, 600, 600));
    let breve = CalEvent::new("b", "Breve", CalRange::on_day(THU.add_days(1), 600, 602));
    let (cal, mut vcx, log) = settimana(cx, vec![zero, breve]);
    for day in [3, 4] {
        // Pochi pixel sotto l'inizio: dentro la scheda minima.
        let p = at(&cal, &vcx, day, 600.) + point(px(0.), px(4.));
        vcx.simulate_mouse_down(p, MouseButton::Left, Modifiers::none());
        vcx.simulate_mouse_up(p, MouseButton::Left, Modifiers::none());
        vcx.run_until_parked();
    }
    assert_eq!(*log.borrow(), vec![CalendarEvent::Select("z".into()), CalendarEvent::Select("b".into())]);
}

struct DuePannelli {
    fonti: bool,
    larghezza: f32,
}

impl Render for DuePannelli {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut t = ThreePane::new().id("t").compact_below(px(720.)).center("centro").right(SidePane::right("uscite", "Uscite", div()).toggle_tooltip("Apri uscite"));
        if self.fonti {
            t = t.left(SidePane::left("fonti", "Fonti", div()).toggle_tooltip("Apri fonti"));
        }
        div().w(px(self.larghezza)).h(px(500.)).child(t)
    }
}

/// Apre il cassetto delle fonti, applica `cambia` e dice quale controllo ha il fuoco.
fn fuoco_dopo(cx: &mut TestAppContext, cambia: impl FnOnce(&mut DuePannelli)) -> Option<String> {
    let _serial = crate::serial();
    let (page, mut vcx) = avvia(cx, 1000., |_, _| DuePannelli { fonti: true, larghezza: 600. });
    inspect::set_active(true);
    draw(&mut vcx);
    let apri = inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some("Apri fonti")).expect("striscia").bounds.center();
    vcx.simulate_click(apri, Modifiers::default());
    draw(&mut vcx);
    vcx.update(|_, cx| page.update(cx, |v, cx| {
        cambia(v);
        cx.notify();
    }));
    // Misura, cassetto tolto e fuoco spostato a disegno finito: tre fotogrammi.
    for _ in 0..3 {
        draw(&mut vcx);
    }
    let fuoco = inspect::nodes().into_iter().find(|n| n.probe.focused).and_then(|n| n.probe.text.map(|t| t.to_string()));
    inspect::set_active(false);
    fuoco
}

#[gpui_kit::test]
fn cassetto_di_un_pannello_tolto_passa_il_fuoco_a_un_controllo(cx: &mut TestAppContext) {
    assert_eq!(fuoco_dopo(cx, |v| v.fonti = false).as_deref(), Some("Apri uscite"));
}

#[gpui_kit::test]
fn cassetto_chiuso_allargando_passa_il_fuoco_a_un_controllo(cx: &mut TestAppContext) {
    let fuoco = fuoco_dopo(cx, |v| v.larghezza = 900.);
    assert!(fuoco.is_some(), "il fuoco non resta sul cassetto sparito");
}
