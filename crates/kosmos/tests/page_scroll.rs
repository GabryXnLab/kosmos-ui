//! La pagina dentro `AppShell` non supera la finestra e scorre con la rotella.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::modules::{AppShell, Page, Section};
use kosmos::{IconName, Plot, PlotState, install, presets};

struct Corpo(gpui_kit::Entity<PlotState>);
impl Render for Corpo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("P").child(div().h(px(200.)).debug_selector(|| "grafico".into()).child(Plot::new(&self.0))).child(div().h(px(3000.)).w_full().debug_selector(|| "alto".into()))
    }
}

struct Alta(gpui_kit::Entity<Corpo>);
impl Render for Alta {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new("T", "a")
            .sections([Section::new("a", "A", IconName::Sun)])
            .content(self.0.clone())
    }
}

#[gpui_kit::test]
fn la_pagina_scorre_nella_finestra(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, cx| Alta(cx.new(|cx| Corpo(cx.new(|_| PlotState::new())))));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1280.), px(820.)));
    vcx.run_until_parked();
    let prima = vcx.debug_bounds("alto").expect("contenuto disegnato");
    assert!(prima.size.height >= px(2999.));
    let sul_grafico = vcx.debug_bounds("grafico").unwrap().center();
    vcx.simulate_event(gpui_kit::ScrollEvent {
        position: sul_grafico,
        delta: gpui_kit::ScrollDelta::Pixels(point(px(0.), px(-300.))),
        ..Default::default()
    });
    vcx.run_until_parked();
    let dopo = vcx.debug_bounds("alto").unwrap();
    assert!(dopo.origin.y < prima.origin.y - px(100.), "non scorre: {:?} -> {:?}", prima.origin, dopo.origin);
}

struct Piena;
impl Render for Piena {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("P").fill().child(div().flex_1().min_h_0().w_full().debug_selector(|| "colonne".into()))
    }
}

struct AltaPiena(gpui_kit::Entity<Piena>);
impl Render for AltaPiena {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new("T", "a").sections([Section::new("a", "A", IconName::Sun)]).content(self.0.clone())
    }
}

#[gpui_kit::test]
fn la_pagina_fill_riempie_la_finestra_senza_scorrere(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, cx| AltaPiena(cx.new(|_| Piena)));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1280.), px(820.)));
    vcx.run_until_parked();
    let c = vcx.debug_bounds("colonne").expect("corpo disegnato");
    assert!(c.size.height > px(400.), "il corpo deve riempire l'altezza: {:?}", c.size);
    assert!(c.origin.y + c.size.height <= px(820.), "il corpo non esce dalla finestra: {:?}", c);
}

mod scorrimento {
    use gpui_kit::prelude::*;
    use gpui_kit::{Context, IntoElement, Render, ScrollHandle, TestAppContext, VisualTestContext, Window, div, point, px, size};
    use kosmos::{ScrollArea, install, presets, veil_edges};

    struct Area {
        handle: ScrollHandle,
        righe: usize,
    }
    impl Render for Area {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let area = ScrollArea::new("t-area")
                .handle(&self.handle)
                .sticky_header(div().h(px(30.)).w_full().debug_selector(|| "testa".into()))
                .children((0..self.righe).map(|_| div().h(px(40.)).w_full().flex_none()));
            div().w(px(400.)).h(px(300.)).child(area)
        }
    }

    fn apri(cx: &mut TestAppContext, righe: usize) -> (ScrollHandle, VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(presets::athena(), true, cx);
        });
        let handle = ScrollHandle::new();
        let h = handle.clone();
        let window = cx.add_window(move |_, _| Area { handle: h, righe });
        let vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(500.), px(400.)));
        vcx.run_until_parked();
        (handle, vcx)
    }

    #[gpui_kit::test]
    fn il_contenuto_che_eccede_ha_il_velo_e_la_testa_resta_ferma(cx: &mut TestAppContext) {
        let (h, mut vcx) = apri(cx, 30);
        let testa = vcx.debug_bounds("testa").expect("testa disegnata");
        assert!(h.max_offset().y > px(100.), "il contenuto deve eccedere: {:?}", h.max_offset());
        assert_eq!(veil_edges(h.offset().y, h.max_offset().y), (false, true), "in cima: velo solo sotto");
        h.set_offset(point(px(0.), px(-200.)));
        vcx.run_until_parked();
        assert_eq!(veil_edges(h.offset().y, h.max_offset().y), (true, true), "a metà: velo da entrambi i lati");
        assert_eq!(vcx.debug_bounds("testa").unwrap(), testa, "l'intestazione non scorre");
        h.set_offset(point(px(0.), -h.max_offset().y));
        assert_eq!(veil_edges(h.offset().y, h.max_offset().y), (true, false), "in fondo: velo solo sopra");
    }

    #[gpui_kit::test]
    fn il_contenuto_che_entra_non_ha_velo(cx: &mut TestAppContext) {
        let (h, _vcx) = apri(cx, 3);
        assert_eq!(h.max_offset().y, px(0.));
        assert_eq!(veil_edges(h.offset().y, h.max_offset().y), (false, false));
    }

    struct Console2 {
        handle: ScrollHandle,
    }
    impl Render for Console2 {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let area = ScrollArea::new("t-console").handle(&self.handle).p(px(12.)).flex().flex_col().gap(px(2.)).child(div().h(px(20.)).w_full().debug_selector(|| "riga".into()));
            div().w(px(400.)).h(px(300.)).flex().flex_col().child(area).child(div().h(px(40.)).flex_none())
        }
    }

    #[gpui_kit::test]
    fn il_contenuto_che_entra_con_padding_resta_a_offset_zero_anche_dopo_scroll_in_fondo(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(presets::athena(), true, cx);
        });
        let handle = ScrollHandle::new();
        handle.scroll_to_bottom();
        let h = handle.clone();
        let window = cx.add_window(move |_, _| Console2 { handle: h });
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(500.), px(400.)));
        vcx.run_until_parked();
        assert_eq!(handle.max_offset().y, px(0.), "il contenuto entra: nessuno scorrimento");
        assert_eq!(handle.offset().y, px(0.), "offset: {:?}", handle.offset());
        let riga = vcx.debug_bounds("riga").unwrap();
        assert!(riga.origin.y >= px(0.) && riga.origin.y < px(30.), "riga a {:?}", riga.origin);
    }
}
