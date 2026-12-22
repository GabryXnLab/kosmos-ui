//! Componenti portati da Riftgate desktop-native: select, guida a passi, campo svuotabile.
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Field, IconName, InputState, SearchableVec, SelectState, TourCard, install, presets, select, select_state};

struct Vista {
    avanti: usize,
    indietro: usize,
    campo: Entity<InputState>,
    scelta: Entity<SelectState<SearchableVec<gpui_kit::SharedString>>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "guida".into()).child(
                TourCard::new("t", "Guida", "Titolo", "Testo").step(2, 3).highlight(IconName::Search, "Cerca").on_back(cx.listener(|t, _, _, _| t.indietro += 1)).on_next(cx.listener(|t, _, _, _| t.avanti += 1)),
            ))
            .child(div().debug_selector(|| "fine".into()).child(TourCard::new("t2", "Guida", "Ultimo", "x").step(3, 3)))
            .child(div().debug_selector(|| "campo".into()).child(Field::new(&self.campo).clearable(true)))
            .child(div().w(px(200.)).debug_selector(|| "select".into()).child(select(&self.scelta, "Scegli", true)))
    }
}

fn finestra(cx: &mut TestAppContext) -> (Entity<Vista>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::riftgate_mono(), true, cx);
    });
    let window = cx.add_window(|window, cx| Vista {
        avanti: 0,
        indietro: 0,
        campo: cx.new(|cx| InputState::new(window, cx).default_value("testo")),
        scelta: select_state(["Tutti", "Immagini"], Some(1), window, cx),
    });
    let view = window.root(cx).unwrap();
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(900.), px(900.)));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui_kit::test]
fn guida_ha_indietro_avanti_e_fine_all_ultimo_passo(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    let g = vcx.debug_bounds("guida").unwrap();
    // Avanti è il bottone in basso a destra, Indietro il primo in basso a sinistra.
    vcx.simulate_click(gpui_kit::point(g.right() - px(40.), g.bottom() - px(30.)), Modifiers::none());
    vcx.simulate_click(gpui_kit::point(g.left() + px(40.), g.bottom() - px(30.)), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!((v.avanti, v.indietro), (1, 1)));
    assert!(vcx.debug_bounds("fine").is_some());
}

#[gpui_kit::test]
fn campo_svuotabile_si_svuota_con_la_x(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    let c = vcx.debug_bounds("campo").unwrap();
    vcx.simulate_click(gpui_kit::point(c.right() - px(24.), c.center().y), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, cx| assert!(v.campo.read(cx).value().is_empty(), "la x svuota il campo"));
}

#[gpui_kit::test]
fn select_parte_dalla_voce_scelta(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    assert!(vcx.debug_bounds("select").is_some());
    view.read_with(&vcx, |v, cx| assert_eq!(v.scelta.read(cx).selected_value().map(|s| s.as_ref()), Some("Immagini")));
}
