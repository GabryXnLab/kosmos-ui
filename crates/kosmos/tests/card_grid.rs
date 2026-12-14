//! `CardGrid` calcola le colonne dalla larghezza del suo contenitore, non da quella della finestra.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::modules::CardGrid;
use kosmos::{install, presets};

const NOMI: [&str; 5] = ["cella-0", "cella-1", "cella-2", "cella-3", "cella-4"];

struct Stretta;
impl Render for Stretta {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let lungo = "parola_lunghissima_senza_spazi_che_non_va_a_capo_".repeat(6);
        div().w(px(600.)).debug_selector(|| "contenitore".into()).child(
            CardGrid::new().items((0..5).map(|i| {
                let testo = if i == 0 { lungo.clone() } else { "x".to_string() };
                div().debug_selector(move || NOMI[i].into()).child(testo)
            })),
        )
    }
}

#[gpui_kit::test]
fn le_colonne_seguono_il_contenitore_e_le_celle_hanno_larghezza_uguale(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Stretta);
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1600.), px(900.)));
    for _ in 0..3 {
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
    }
    let cont = vcx.debug_bounds("contenitore").expect("contenitore");
    let celle: Vec<_> = NOMI.iter().map(|n| vcx.debug_bounds(n).expect("cella")).collect();
    for c in &celle {
        assert!(c.right() <= cont.right() + px(0.5), "cella fuori dal contenitore: {c:?} / {cont:?}");
    }
    let in_prima_riga = celle.iter().filter(|c| c.origin.y == celle[0].origin.y).count();
    assert!(in_prima_riga <= 2, "troppe colonne per 600 px: {in_prima_riga}");
    let (a, b) = (celle[1], celle[2]);
    // Il passo `s4` segue il body del tema (14,5 px): le celle cadono su coordinate frazionarie e i bordi arrotondano di 0,5 px.
    let uguali = |x: gpui_kit::Pixels, y: gpui_kit::Pixels| (f32::from(x) - f32::from(y)).abs() <= 0.5;
    assert!(uguali(a.size.width, b.size.width), "larghezze diverse: {a:?} {b:?}");
    assert!(uguali(celle[0].size.width, b.size.width), "il testo lungo allarga la cella");
    let ultima = celle[4];
    assert_ne!(ultima.origin.y, celle[0].origin.y, "serve una ultima riga incompleta");
    assert!(uguali(ultima.size.width, celle[0].size.width), "ultima riga incompleta con larghezza diversa: {ultima:?} {:?}", celle[0]);
}
