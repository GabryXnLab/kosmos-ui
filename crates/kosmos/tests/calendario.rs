//! `Calendar`: un trascinamento simulato produce le notifiche attese (spostamento, creazione, ridimensionamento).
use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext, point, px, size};
use kosmos::{CalCategory, CalDate, CalEvent, CalRange, CalView, Calendar, CalendarEvent, install, presets};

const THU: CalDate = CalDate::new(2026, 11, 12);

fn setup(cx: &mut TestAppContext, view: CalView) -> (Entity<Calendar>, VisualTestContext, Rc<RefCell<Vec<CalendarEvent>>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(Calendar::new);
    let cal = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    vcx.update(|_, cx| {
        cx.subscribe(&cal, move |_, ev: &CalendarEvent, _| l.borrow_mut().push(ev.clone())).detach();
    });
    vcx.update(|_, cx| {
        cal.update(cx, |c, cx| {
            c.set_anchor(THU, cx);
            c.set_view(view, cx);
            c.set_today(THU, 9 * 60 + 30, cx);
            c.set_events(
                vec![
                    CalEvent::new("a", "Analisi 1", CalRange::on_day(THU, 600, 660)).tint(0),
                    CalEvent::new("f", "Esame", CalRange::on_day(THU.add_days(-1), 840, 900)).tint(2).movable(false),
                ],
                cx,
            );
        })
    });
    vcx.simulate_resize(size(px(1000.), px(700.)));
    // La prima misura del corpo ridisegna: serve un fotogramma in più prima di leggere le coordinate.
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    (cal, vcx, log)
}

/// Punto della finestra al giorno `day` (0 = lunedì) e minuto `min`.
fn at(cal: &Entity<Calendar>, vcx: &VisualTestContext, day: usize, min: f32) -> gpui_kit::Point<gpui_kit::Pixels> {
    let (b, hh) = vcx.read(|cx| (cal.read(cx).grid_bounds(), cal.read(cx).hour_height()));
    assert!(f32::from(b.size.width) > 100., "griglia misurata: {b:?}");
    point(b.origin.x + b.size.width * ((day as f32 + 0.5) / 7.), b.origin.y + px((min - 8. * 60.) / 60. * hh))
}

fn drag(vcx: &mut VisualTestContext, from: gpui_kit::Point<gpui_kit::Pixels>, to: gpui_kit::Point<gpui_kit::Pixels>) {
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(point((from.x + to.x) / 2., (from.y + to.y) / 2.), MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    vcx.run_until_parked();
}

/// Doppio clic: il simulatore dei clic dà sempre `click_count` 1, qui il secondo giù ha 2.
fn double_click(vcx: &mut VisualTestContext, p: gpui_kit::Point<gpui_kit::Pixels>) {
    for (down, count) in [(true, 1), (false, 1), (true, 2), (false, 2)] {
        if down {
            vcx.simulate_event(MouseDownEvent { button: MouseButton::Left, position: p, modifiers: Modifiers::none(), click_count: count, first_mouse: false });
        } else {
            vcx.simulate_event(MouseUpEvent { button: MouseButton::Left, position: p, modifiers: Modifiers::none(), click_count: count });
        }
    }
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn trascinare_un_evento_su_un_altro_giorno_emette_move(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    let from = at(&cal, &vcx, 3, 630.);
    let to = at(&cal, &vcx, 5, 630. + 50.);
    drag(&mut vcx, from, to);
    let range = CalRange::on_day(THU.add_days(2), 645, 705);
    assert_eq!(*log.borrow(), vec![CalendarEvent::Move { id: "a".into(), range }]);
}

#[gpui_kit::test]
fn solo_il_trascinamento_sul_vuoto_crea_e_il_clic_semplice_no(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    let (a, b) = (at(&cal, &vcx, 1, 12. * 60. + 2.), at(&cal, &vcx, 1, 13. * 60.));
    drag(&mut vcx, a, b);
    let tue = THU.add_days(-2);
    assert_eq!(*log.borrow(), vec![CalendarEvent::Create(CalRange::on_day(tue, 720, 780))]);
    let p = at(&cal, &vcx, 4, 16. * 60. + 1.);
    drag(&mut vcx, p, p);
    assert_eq!(log.borrow().len(), 1, "un clic sul vuoto non crea: {:?}", log.borrow());
}

#[gpui_kit::test]
fn doppio_clic_sul_vuoto_crea_un_intervallo_di_serie_e_su_un_evento_lo_apre(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    let p = at(&cal, &vcx, 4, 16. * 60. + 1.);
    double_click(&mut vcx, p);
    assert_eq!(*log.borrow(), vec![CalendarEvent::Create(CalRange::on_day(THU.add_days(1), 960, 1020))]);
    let ev = at(&cal, &vcx, 3, 630.);
    double_click(&mut vcx, ev);
    assert_eq!(log.borrow()[1..], [CalendarEvent::Select("a".into()), CalendarEvent::Open("a".into())]);
    // Un evento bloccato (lezione) non si apre.
    let fixed = at(&cal, &vcx, 2, 870.);
    double_click(&mut vcx, fixed);
    assert!(!log.borrow().contains(&CalendarEvent::Open("f".into())));
}

#[gpui_kit::test]
fn maniglia_ridimensiona_e_evento_bloccato_si_seleziona_soltanto(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    // La maniglia sta negli ultimi pixel dell'evento (fine 11:00).
    let end = at(&cal, &vcx, 3, 660.);
    let handle = point(end.x, end.y - px(4.));
    drag(&mut vcx, handle, point(handle.x, handle.y + px(60.)));
    let CalendarEvent::Resize { id, range } = log.borrow()[0].clone() else { panic!("atteso Resize: {:?}", log.borrow()) };
    assert_eq!((id.as_ref(), range.start.minute), ("a", 600));
    assert!(range.end.minute > 660 && range.end.minute % 15 == 0);
    let fixed = at(&cal, &vcx, 2, 870.);
    drag(&mut vcx, fixed, point(fixed.x + px(200.), fixed.y));
    assert_eq!(log.borrow()[1], CalendarEvent::Select("f".into()));
    assert_eq!(log.borrow().len(), 2);
}

#[gpui_kit::test]
fn mese_e_agenda_si_disegnano_con_navigazione(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Month);
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.set_view(CalView::Agenda, cx)));
    vcx.run_until_parked();
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.set_anchor(THU.add_months(1), cx)));
    vcx.run_until_parked();
    assert!(log.borrow().is_empty());
    assert_eq!(vcx.read(|cx| cal.read(cx).anchor()), CalDate::new(2026, 12, 12));
}

#[gpui_kit::test]
fn una_categoria_spenta_nasconde_i_suoi_eventi(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.set_categories(vec![CalCategory::new("Analisi", 0), CalCategory { active: false, ..CalCategory::new("Altro", 0) }], cx)));
    vcx.run_until_parked();
    // Due categorie con la stessa tinta: la spenta vince, l'evento "a" (tinta 0) sparisce e il trascinamento crea.
    let from = at(&cal, &vcx, 3, 630.);
    drag(&mut vcx, from, point(from.x, from.y + px(30.)));
    assert!(matches!(log.borrow()[0], CalendarEvent::Create(_)), "{:?}", log.borrow());
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.set_categories(vec![CalCategory::new("Analisi", 0)], cx)));
    vcx.run_until_parked();
    drag(&mut vcx, from, point(from.x, from.y + px(30.)));
    assert!(matches!(log.borrow()[1], CalendarEvent::Move { .. }), "{:?}", log.borrow());
}

#[gpui_kit::test]
fn canc_ed_esc_agiscono_solo_con_una_selezione(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    // Senza selezione i tasti non fanno nulla.
    vcx.simulate_keystrokes("delete escape");
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
    // Un clic sull'evento lo seleziona e dà il fuoco al calendario.
    let p = at(&cal, &vcx, 3, 630.);
    drag(&mut vcx, p, p);
    assert_eq!(*log.borrow(), vec![CalendarEvent::Select("a".into())]);
    vcx.simulate_keystrokes("delete");
    assert_eq!(log.borrow()[1], CalendarEvent::Delete("a".into()));
    assert_eq!(vcx.read(|cx| cal.read(cx).selected().cloned()), Some("a".into()));
    vcx.simulate_keystrokes("escape");
    assert_eq!(log.borrow()[2], CalendarEvent::Deselect);
    assert_eq!(vcx.read(|cx| cal.read(cx).selected().cloned()), None);
}

#[gpui_kit::test]
fn eliminare_l_evento_selezionato_toglie_la_selezione(cx: &mut TestAppContext) {
    let (cal, mut vcx, _log) = setup(cx, CalView::Week);
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.select(Some("a".into()), cx)));
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.set_events(Vec::new(), cx)));
    assert_eq!(vcx.read(|cx| cal.read(cx).selected().cloned()), None);
}

#[gpui_kit::test]
fn select_view_emette_view_changed_solo_se_la_vista_cambia(cx: &mut TestAppContext) {
    let (cal, mut vcx, log) = setup(cx, CalView::Week);
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.select_view(CalView::Week, cx)));
    assert!(log.borrow().is_empty());
    vcx.update(|_, cx| cal.update(cx, |c, cx| c.select_view(CalView::Month, cx)));
    assert_eq!(*log.borrow(), [CalendarEvent::ViewChanged(CalView::Month)]);
}
