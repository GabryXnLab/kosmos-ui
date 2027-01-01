//! Contenitori da tocco con gli eventi veri di GPUI: dito (`TouchEvent`, riconosciuto dalla finestra) e mouse. Con il
//! movimento ridotto ogni rilascio è subito arrivato, quindi gli esiti non dipendono dal tempo.
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Bounds, Context, InputEvent, IntoElement, Modifiers, MouseButton, Pixels, Render, TestAppContext, TouchEvent, TouchId, TouchPhase,
    VisualTestContext, Window, div, point, px, size,
};
use kosmos::touch::TouchSlider;
use kosmos::{BottomSheet, Button, IconName, PageView, PullToRefresh, Scroll, SliderState, SwipeAction, SwipeRow, install, presets, tour_anchor, tour_anchor_bounds};

type Build = Rc<dyn Fn(&mut Window, &mut Context<Vista>) -> AnyElement>;

struct Vista(Build);

impl Render for Vista {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let build = self.0.clone();
        div().relative().size_full().child(build(window, cx))
    }
}

fn apri(cx: &mut TestAppContext, reduce: bool, build: impl Fn(&mut Window, &mut Context<Vista>) -> AnyElement + 'static) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let build: Build = Rc::new(build);
    let window = cx.add_window(move |_, _| Vista(build));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(800.)));
    ridisegna(&mut vcx);
    vcx
}

fn ridisegna(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
}

fn dito(vcx: &mut VisualTestContext, phase: TouchPhase, x: f32, y: f32) {
    vcx.update(|w, cx| {
        let e = TouchEvent { id: TouchId(1), phase, position: point(px(x), px(y)), predicted_position: None, force: None };
        w.dispatch_event(e.to_platform_input(), cx);
    });
    vcx.run_until_parked();
}

/// Un tocco dopo lo scorrimento di un contenitore, anche fuori da lui, arriva anche se GPUI sta ancora smorzando il lancio.
#[gpui_kit::test]
fn dopo_un_lancio_il_primo_tocco_non_si_perde(cx: &mut TestAppContext) {
    let (index, log) = (Rc::new(Cell::new(0)), Rc::new(RefCell::new(Vec::new())));
    let (i, l) = (index.clone(), log.clone());
    let mut vcx = apri(cx, true, move |_, _| {
        let (set, tap) = (i.clone(), l.clone());
        let pages = PageView::new("pagine", 3, i.get(), |_, _, _| div().size_full()).on_change(move |i, _, _| set.set(i));
        let button = Button::new("fuori", "Fuori").on_click(move |_, _, _| tap.borrow_mut().push("fuori"));
        div().size_full().flex().flex_col().child(div().h(px(100.)).child(button)).child(div().w_full().h(px(700.)).child(pages)).into_any_element()
    });
    striscia(&mut vcx, (300., 400.), (60., 402.));
    assert_eq!(index.get(), 1);
    tocca(&mut vcx, 20., 16.);
    assert_eq!(*log.borrow(), ["fuori"]);
    tocca(&mut vcx, 20., 16.);
    assert_eq!(*log.borrow(), ["fuori", "fuori"], "un tocco, un clic");
}

/// Il dito tocca `a`, passa per i punti intermedi e si alza in `b`.
fn striscia(vcx: &mut VisualTestContext, a: (f32, f32), b: (f32, f32)) {
    dito(vcx, TouchPhase::Started, a.0, a.1);
    for i in 1..=4 {
        let t = i as f32 / 4.;
        dito(vcx, TouchPhase::Moved, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    }
    dito(vcx, TouchPhase::Ended, b.0, b.1);
    ridisegna(vcx);
}

fn segno(vcx: &mut VisualTestContext, name: &'static str) -> Option<Bounds<Pixels>> {
    vcx.read(|cx| tour_anchor_bounds(cx, name))
}

fn pagine(index: &Rc<Cell<usize>>) -> impl Fn(&mut Window, &mut Context<Vista>) -> AnyElement + 'static + use<> {
    let index = index.clone();
    move |_, _| {
        let set = index.clone();
        PageView::new("pagine", 3, index.get(), |i, _, _| tour_anchor(["p0", "p1", "p2"][i], div().size_full())).on_change(move |i, _, _| set.set(i)).into_any_element()
    }
}

#[gpui_kit::test]
fn le_pagine_seguono_il_dito_uno_a_uno_e_cambiano(cx: &mut TestAppContext) {
    let index = Rc::new(Cell::new(0));
    let mut vcx = apri(cx, true, pagine(&index));
    dito(&mut vcx, TouchPhase::Started, 300., 300.);
    dito(&mut vcx, TouchPhase::Moved, 250., 304.);
    dito(&mut vcx, TouchPhase::Moved, 80., 310.);
    let x = segno(&mut vcx, "p0").expect("pagina 0").left();
    assert!((f32::from(x) + 220.).abs() < 1., "segue il dito: {x:?}");
    dito(&mut vcx, TouchPhase::Ended, 80., 310.);
    ridisegna(&mut vcx);
    assert_eq!(index.get(), 1);
    assert_eq!(segno(&mut vcx, "p1").expect("pagina 1").left(), px(0.));
}

#[gpui_kit::test]
fn un_gesto_verticale_non_sfoglia(cx: &mut TestAppContext) {
    let index = Rc::new(Cell::new(0));
    let mut vcx = apri(cx, true, pagine(&index));
    // L'asse si sceglie una volta: la deviazione orizzontale successiva non conta.
    dito(&mut vcx, TouchPhase::Started, 300., 300.);
    dito(&mut vcx, TouchPhase::Moved, 298., 340.);
    dito(&mut vcx, TouchPhase::Moved, 40., 345.);
    dito(&mut vcx, TouchPhase::Ended, 40., 345.);
    ridisegna(&mut vcx);
    assert_eq!(index.get(), 0);
}

#[gpui_kit::test]
fn le_pagine_si_sfogliano_col_mouse(cx: &mut TestAppContext) {
    let index = Rc::new(Cell::new(1));
    let mut vcx = apri(cx, true, pagine(&index));
    let y = px(300.);
    vcx.simulate_mouse_down(point(px(50.), y), MouseButton::Left, Modifiers::default());
    for x in [80., 200., 350.] {
        vcx.simulate_mouse_move(point(px(x), y), MouseButton::Left, Modifiers::default());
    }
    vcx.simulate_mouse_up(point(px(350.), y), MouseButton::Left, Modifiers::default());
    ridisegna(&mut vcx);
    assert_eq!(index.get(), 0);
}

#[gpui_kit::test]
fn toccare_a_meta_corsa_ferma_la_pagina(cx: &mut TestAppContext) {
    let index = Rc::new(Cell::new(0));
    let mut vcx = apri(cx, false, pagine(&index));
    index.set(1);
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    // La corsa è cominciata adesso: il dito la prende e la porta indietro.
    dito(&mut vcx, TouchPhase::Started, 100., 300.);
    let ferma = segno(&mut vcx, "p0").expect("pagina 0 ancora in vista").left();
    dito(&mut vcx, TouchPhase::Moved, 97., 300.);
    let mossa = segno(&mut vcx, "p0").expect("pagina 0").left();
    assert!((f32::from(ferma - mossa) - 3.).abs() < 0.6, "3 px senza soglia: {ferma:?} -> {mossa:?}");
}

fn riga(log: &Rc<RefCell<Vec<&'static str>>>) -> impl Fn(&mut Window, &mut Context<Vista>) -> AnyElement + 'static + use<> {
    let log = log.clone();
    move |_, _| {
        let (tap, del) = (log.clone(), log.clone());
        let row = Button::new("apri", "Apri").on_click(move |_, _, _| tap.borrow_mut().push("apri"));
        SwipeRow::new("riga", tour_anchor("contenuto", row)).trailing([SwipeAction::new("Elimina", IconName::Archive).danger().on_click(move |_, _| del.borrow_mut().push("elimina"))]).into_any_element()
    }
}

fn tocca(vcx: &mut VisualTestContext, x: f32, y: f32) {
    dito(vcx, TouchPhase::Started, x, y);
    dito(vcx, TouchPhase::Ended, x, y);
    ridisegna(vcx);
}

#[gpui_kit::test]
fn la_riga_scopre_le_azioni_e_un_tocco_le_esegue(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut vcx = apri(cx, true, riga(&log));
    tocca(&mut vcx, 20., 24.);
    assert_eq!(*log.borrow(), ["apri"], "da ferma il contenuto resta toccabile");
    striscia(&mut vcx, (200., 24.), (120., 26.));
    let x = segno(&mut vcx, "contenuto").expect("contenuto").left();
    assert!(x < px(-60.), "aperta: {x:?}");
    tocca(&mut vcx, 380., 24.);
    assert_eq!(*log.borrow(), ["apri", "elimina"]);
    assert_eq!(segno(&mut vcx, "contenuto").expect("contenuto").left(), px(0.), "richiusa");
}

#[gpui_kit::test]
fn trascinare_la_riga_col_mouse_non_e_un_clic(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut vcx = apri(cx, true, riga(&log));
    let y = px(24.);
    vcx.simulate_mouse_down(point(px(40.), y), MouseButton::Left, Modifiers::default());
    for x in [28., 20., 10.] {
        vcx.simulate_mouse_move(point(px(x), y), MouseButton::Left, Modifiers::default());
    }
    vcx.simulate_mouse_up(point(px(10.), y), MouseButton::Left, Modifiers::default());
    ridisegna(&mut vcx);
    assert!(log.borrow().is_empty(), "{:?}", log.borrow());
}

#[gpui_kit::test]
fn le_azioni_si_raggiungono_senza_gesto(cx: &mut TestAppContext) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut vcx = apri(cx, true, riga(&log));
    // Il bottone «…» in fondo alla riga.
    tocca(&mut vcx, 376., 24.);
    assert!(segno(&mut vcx, "contenuto").expect("contenuto").left() < px(-60.));
}

fn foglio(open: &Rc<Cell<bool>>, progress: &Rc<Cell<Option<f32>>>) -> impl Fn(&mut Window, &mut Context<Vista>) -> AnyElement + 'static + use<> {
    let (open, progress) = (open.clone(), progress.clone());
    move |_, _| {
        let set = open.clone();
        BottomSheet::new("foglio", "Titolo").stops([0.5, 1.]).open(open.get()).progress(progress.get()).on_open_change(move |o, _, _| set.set(o)).body(tour_anchor("corpo", div().h(px(40.)))).into_any_element()
    }
}

#[gpui_kit::test]
fn il_foglio_sale_all_arresto_e_si_chiude_tirandolo_giu(cx: &mut TestAppContext) {
    let (open, progress) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(None)));
    let mut vcx = apri(cx, true, foglio(&open, &progress));
    let meta = segno(&mut vcx, "corpo").expect("aperto").top();
    assert!(meta > px(400.), "a metà: {meta:?}");
    striscia(&mut vcx, (100., 440.), (100., 60.));
    let alto = segno(&mut vcx, "corpo").expect("aperto").top();
    assert!(open.get() && alto < px(150.), "in alto: {alto:?}");
    striscia(&mut vcx, (100., 70.), (100., 790.));
    assert!(!open.get(), "chiuso dal gesto");
}

#[gpui_kit::test]
fn un_numero_esterno_guida_il_foglio(cx: &mut TestAppContext) {
    let (open, progress) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(None)));
    let mut vcx = apri(cx, true, foglio(&open, &progress));
    progress.set(Some(0.25));
    ridisegna(&mut vcx);
    let basso = segno(&mut vcx, "corpo").expect("si vede anche se non è aperto").top();
    progress.set(Some(0.5));
    ridisegna(&mut vcx);
    let meta = segno(&mut vcx, "corpo").expect("in vista").top();
    assert!(basso - meta > px(150.), "{basso:?} -> {meta:?}");
    progress.set(None);
    ridisegna(&mut vcx);
    assert!(open.get(), "il rilascio lo apre");
    assert_eq!(segno(&mut vcx, "corpo").expect("aperto").top(), meta);
}

#[gpui_kit::test]
fn tirare_aggiorna_solo_oltre_la_soglia(cx: &mut TestAppContext) {
    let n = Rc::new(Cell::new(0));
    let c = n.clone();
    let mut vcx = apri(cx, true, move |_, _| {
        let c = c.clone();
        PullToRefresh::new("tira", false).on_refresh(move |_, _| c.set(c.get() + 1)).child(div().h(px(2000.))).into_any_element()
    });
    striscia(&mut vcx, (100., 200.), (100., 240.));
    assert_eq!(n.get(), 0, "40 px non bastano");
    striscia(&mut vcx, (100., 200.), (100., 400.));
    assert_eq!(n.get(), 1);
    // Verso l'alto è scorrimento; con la lista non più in cima, tirare la riporta su e basta.
    striscia(&mut vcx, (100., 600.), (100., 300.));
    striscia(&mut vcx, (100., 300.), (100., 450.));
    assert_eq!(n.get(), 1);
}

/// Una striscia partita da un cursore: verticale scorre la pagina e lascia il valore, orizzontale muove il valore e non la pagina.
#[gpui_kit::test]
fn il_cursore_lascia_lo_scorrimento_verticale(cx: &mut TestAppContext) {
    let slider = cx.new(|_| SliderState::new());
    let s = slider.clone();
    let mut vcx = apri(cx, true, move |_, _| {
        let colonna = Scroll::new("pagina").fill().child(tour_anchor("cima", div().h(px(400.)).flex_none())).child(TouchSlider::new(&s).id("tinta").label("Tinta"));
        div().w_full().h(px(600.)).child(colonna.child(div().h(px(900.)).flex_none())).into_any_element()
    });
    let valore = |vcx: &mut VisualTestContext| vcx.read(|cx| slider.read(cx).value().end());
    let cima = |vcx: &mut VisualTestContext| segno(vcx, "cima").expect("cima").top();
    let y = f32::from(segno(&mut vcx, "cima").expect("cima").bottom()) + 28.;
    striscia(&mut vcx, (200., y), (202., y - 100.));
    assert_eq!(valore(&mut vcx), 0., "verticale: il valore non cambia");
    assert!(cima(&mut vcx) <= px(-90.), "verticale: la pagina scorre, {:?}", cima(&mut vcx));

    let (prima, y) = (cima(&mut vcx), f32::from(segno(&mut vcx, "cima").expect("cima").bottom()) + 28.);
    striscia(&mut vcx, (100., y), (250., y + 3.));
    let v = valore(&mut vcx);
    assert!((50. ..80.).contains(&v), "orizzontale: il valore segue il dito, {v}");
    assert_eq!(cima(&mut vcx), prima, "orizzontale: la pagina resta");
    tocca(&mut vcx, 100., y);
    assert!(valore(&mut vcx) < 40., "un tocco porta il valore lì: {}", valore(&mut vcx));
}
