//! Con mouse e tastiera resta il comportamento di prima del tocco: un trascinamento non scorre la pagina (solo i temi
//! da dito lo fanno) e l'hover c'è al primo movimento del puntatore, senza aspettare un altro ridisegno.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, canvas, div, point, px, size};
use kosmos::{Card, Scroll, Split, Theme, install, presets, tour_anchor, tour_anchor_bounds};

struct Pagina;

impl Render for Pagina {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Scroll::new("pagina").fill().child(tour_anchor("cima", div().h(px(100.)).flex_none())).child(div().h(px(900.)).flex_none()))
    }
}

/// Di quanto si sposta la cima trascinando col tasto sinistro di 100 px verso l'alto.
fn trascina(cx: &mut TestAppContext, tema: Theme) -> f32 {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(tema, true, cx);
    });
    let finestra = cx.add_window(|_, _| Pagina);
    let mut vcx = VisualTestContext::from_window(finestra.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.run_until_parked();
    let cima = |vcx: &mut VisualTestContext| f32::from(vcx.read(|cx| tour_anchor_bounds(cx, "cima")).expect("cima").top());
    let prima = cima(&mut vcx);
    vcx.simulate_mouse_down(point(px(200.), px(250.)), MouseButton::Left, Modifiers::default());
    for y in [230., 200., 150.] {
        vcx.simulate_mouse_move(point(px(200.), px(y)), MouseButton::Left, Modifiers::default());
    }
    vcx.simulate_mouse_up(point(px(200.), px(150.)), MouseButton::Left, Modifiers::default());
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    cima(&mut vcx) - prima
}

#[gpui_kit::test]
fn col_mouse_il_trascinamento_non_scorre(cx: &mut TestAppContext) {
    assert_eq!(trascina(cx, presets::athena()), 0.);
}

#[gpui_kit::test]
fn nei_temi_da_dito_il_trascinamento_scorre(cx: &mut TestAppContext) {
    assert!(trascina(cx, presets::respiro()) < -50.);
}

struct Scheda(Rc<Cell<bool>>);

impl Render for Scheda {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let visto = self.0.clone();
        let sopra = canvas(|_, _, _| {}, move |_, _, _, _| visto.set(true)).size_full();
        div().size_full().p(px(50.)).child(Card::new().id("c").footer_swap(div().h(px(40.)).child("riposo"), sopra))
    }
}

/// GPUI ridisegna al passaggio solo se qualcuno ascolta l'hover: la scheda, fuori dall'angolo (0,0), non ne ha altri oltre al gruppo.
#[gpui_kit::test]
fn al_primo_movimento_del_mouse_il_gruppo_si_accende(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let visto = Rc::new(Cell::new(false));
    let v = visto.clone();
    let finestra = cx.add_window(move |_, _| Scheda(v));
    let mut vcx = VisualTestContext::from_window(finestra.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.run_until_parked();
    assert!(!visto.get(), "a puntatore mai mosso il contenuto di sopra non si disegna");
    vcx.simulate_mouse_move(point(px(100.), px(75.)), None, Modifiers::default());
    vcx.run_until_parked();
    assert!(visto.get(), "il passaggio lo scopre");
}

struct Divisa(Rc<Cell<u32>>);

impl Render for Divisa {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.set(self.0.get() + 1);
        div().size_full().child(Split::horizontal("sp").first(div().size_full()).second(div().size_full()))
    }
}

/// La maniglia cambia solo per `group_hover`: senza ridisegno al primo ingresso resterebbe spenta.
#[gpui_kit::test]
fn al_primo_ingresso_del_mouse_la_maniglia_ridisegna(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let disegni = Rc::new(Cell::new(0));
    let d = disegni.clone();
    let finestra = cx.add_window(move |_, _| Divisa(d));
    let mut vcx = VisualTestContext::from_window(finestra.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    vcx.run_until_parked();
    let prima = disegni.get();
    vcx.simulate_mouse_move(point(px(200.), px(150.)), None, Modifiers::default());
    vcx.run_until_parked();
    assert!(disegni.get() > prima, "il passaggio ridisegna");
}
