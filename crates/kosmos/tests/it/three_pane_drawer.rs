//! P-13f: sotto `compact_below` i pannelli laterali di `ThreePane` sono cassetti: il bottone della striscia li apre, Esc li
//! chiude e il focus torna a chi li ha aperti; larghi, il pannello resta in linea. Un `Toast` si clona.

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Labels, inspect};
use kosmos::overlays::Toast;
use kosmos::{SidePane, Tone, ThreePane, install, presets};

struct Pagina(f32);

impl Render for Pagina {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let left = SidePane::left("fonti", "Fonti", div().child("corpo-fonti")).toggle_tooltip("Apri fonti").mini(div().child("m"));
        div().w(px(self.0)).h(px(500.)).child(ThreePane::new().id("t").compact_below(px(720.)).left(left).center("centro"))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn nodo(vcx: &mut VisualTestContext, testo: &str) -> Option<gpui_kit::Point<gpui_kit::Pixels>> {
    draw(vcx);
    inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some(testo)).map(|n| n.bounds.center())
}

fn avvia(cx: &mut TestAppContext, larghezza: f32) -> VisualTestContext {
    avvia_con(cx, larghezza, true)
}

fn avvia_con(cx: &mut TestAppContext, larghezza: f32, reduce: bool) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        cx.set_reduce_motion(reduce);
    });
    let window = cx.add_window(|window, cx| {
        let pagina = cx.new(|_| Pagina(larghezza));
        gpui_kit::base::Root::new(pagina, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(larghezza), px(500.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);
    vcx
}

fn focalizzato(vcx: &mut VisualTestContext) -> Vec<String> {
    draw(vcx);
    inspect::nodes().into_iter().filter(|n| n.probe.focused).filter_map(|n| n.probe.text.map(|t| t.to_string())).collect()
}

// Un solo test con la finestra stretta: l'ispettore è globale al processo.
#[gpui_kit::test]
fn il_cassetto_si_apre_dal_bottone_e_esc_rende_il_focus(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let mut vcx = avvia(cx, 600.);
    let chiudi = vcx.update(|_, cx| Labels::get(cx).common.close.to_string());
    let c = nodo(&mut vcx, "Apri fonti").expect("compatto: la striscia ha il bottone");
    assert!(nodo(&mut vcx, &chiudi).is_none(), "chiuso all'inizio");
    vcx.simulate_mouse_down(c, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(c, MouseButton::Left, Default::default());
    vcx.run_until_parked();
    assert!(nodo(&mut vcx, &chiudi).is_some(), "aperto dopo il clic");
    assert!(!focalizzato(&mut vcx).contains(&"Apri fonti".to_string()), "il focus è nel cassetto");
    let k = vcx.update(|_, cx| Keystroke::parse_with_os("escape", cx.platform_info().os)).unwrap();
    vcx.simulate_event(KeyDownEvent { keystroke: k.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke: k });
    vcx.run_until_parked();
    assert!(nodo(&mut vcx, &chiudi).is_none(), "chiuso con Esc (movimento ridotto)");
    assert_eq!(focalizzato(&mut vcx), vec!["Apri fonti".to_string()], "il focus torna al bottone che l'ha aperto");
    inspect::set_active(false);
}

/// Il cassetto chiuso con movimento pieno resta montato per l'uscita, poi sparisce.
#[gpui_kit::test]
fn il_cassetto_chiuso_resta_montato_per_l_uscita(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let mut vcx = avvia_con(cx, 600., false);
    let m = vcx.update(|_, cx| kosmos::Kosmos::get(cx).theme.motion);
    let chiudi = vcx.update(|_, cx| Labels::get(cx).common.close.to_string());
    let c = nodo(&mut vcx, "Apri fonti").expect("striscia");
    vcx.simulate_mouse_down(c, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(c, MouseButton::Left, Default::default());
    vcx.run_until_parked();
    vcx.executor().advance_clock(m.slow * 2);
    assert!(nodo(&mut vcx, &chiudi).is_some(), "aperto: montato");
    let k = vcx.update(|_, cx| Keystroke::parse_with_os("escape", cx.platform_info().os)).unwrap();
    vcx.simulate_event(KeyDownEvent { keystroke: k.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke: k });
    vcx.run_until_parked();
    assert!(nodo(&mut vcx, &chiudi).is_some(), "subito dopo la chiusura è ancora montato");
    vcx.executor().advance_clock(m.slow * 2);
    vcx.run_until_parked();
    assert!(nodo(&mut vcx, &chiudi).is_none(), "dopo la durata d'uscita non c'è più");
    inspect::set_active(false);
}

#[test]
fn un_toast_si_clona() {
    let t = Toast::new("Salvato").detail("ok").tone(Tone::Ok).action("Annulla", |_, _| {});
    let _c = t.clone();
}
