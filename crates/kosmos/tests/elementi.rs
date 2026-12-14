//! Componenti nati dalle lacune delle schermate di Athena: clic, margini, selezione.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Modifiers, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Card, Pill, install, presets};

struct Vista {
    card: usize,
    pill: usize,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "card".into()).child(Card::new().id("c").mt_4().on_click(cx.listener(|t, _, _, _| t.card += 1)).child(div().debug_selector(|| "dentro".into()).child("x"))))
            .child(div().debug_selector(|| "pill".into()).child(Pill::new("p").id("p").on_click(cx.listener(|t, _, _, _| t.pill += 1))))
    }
}

fn finestra(cx: &mut TestAppContext) -> (gpui_kit::Entity<Vista>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista { card: 0, pill: 0 });
    let view = window.root(cx).unwrap();
    let vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    (view, vcx)
}

#[gpui_kit::test]
fn card_e_pill_con_id_rispondono_al_clic(cx: &mut TestAppContext) {
    let (view, mut vcx) = finestra(cx);
    let c = vcx.debug_bounds("card").unwrap();
    let dentro = vcx.debug_bounds("dentro").unwrap();
    assert!(dentro.origin.y >= px(16.), "il margine .mt_4() non è applicato: {:?}", dentro.origin);
    vcx.simulate_click(c.center(), Modifiers::none());
    let p = vcx.debug_bounds("pill").unwrap();
    vcx.simulate_click(p.center(), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, _| assert_eq!((v.card, v.pill), (1, 1)));
}

struct Moduli {
    riga: usize,
    spunta: bool,
    area: gpui_kit::Entity<kosmos::TextareaState>,
}

impl Render for Moduli {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().debug_selector(|| "riga".into()).child(
                kosmos::ListRow::new("r", "Analisi 1").detail("Limiti").selected(true).trailing(Pill::new("82%")).on_click(cx.listener(|t, _, _, _| t.riga += 1)),
            ))
            .child(div().debug_selector(|| "spunta".into()).child(
                kosmos::Checkbox::new("k", self.spunta, "Ricordamelo").on_click(cx.listener(|t, _, _, _| t.spunta = !t.spunta)),
            ))
            .child(div().debug_selector(|| "area".into()).child(kosmos::TextArea::new(&self.area).height(px(120.))))
    }
}

#[gpui_kit::test]
fn riga_casella_e_area_di_testo(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| Moduli {
        riga: 0,
        spunta: false,
        area: cx.new(|cx| kosmos::TextareaState::new(window, cx).default_value("uno\ndue")),
    });
    let view = window.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    let r = vcx.debug_bounds("riga").unwrap();
    assert!(r.size.width >= px(590.), "la riga riempie la larghezza: {:?}", r.size);
    vcx.simulate_click(r.center(), Modifiers::none());
    let c = vcx.debug_bounds("spunta").unwrap();
    vcx.simulate_click(c.origin + gpui_kit::point(px(5.), px(5.)), Modifiers::none());
    vcx.run_until_parked();
    view.read_with(&vcx, |v, cx| {
        assert_eq!((v.riga, v.spunta), (1, true));
        assert_eq!(v.area.read(cx).value().as_ref(), "uno\ndue");
    });
    assert_eq!(vcx.debug_bounds("area").unwrap().size.height, px(120.));
}
