//! Palette in uso: Invio esegue il comando una volta sola, e ciò che il comando apre riceve la tastiera.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div};
use kosmos::overlays::{self, Command, Fullscreen, open_fullscreen, open_palette};
use kosmos::{install, presets};

struct Vuota;
impl Render for Vuota {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn setup(cx: &mut TestAppContext) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| Vuota);
        let host = overlays::root(v, window, cx);
        gpui_kit::base::Root::new(host, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    vcx
}

fn draw(vcx: &mut VisualTestContext) {
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn invio_esegue_il_comando_una_volta(cx: &mut TestAppContext) {
    let mut vcx = setup(cx);
    let runs = Rc::new(Cell::new(0));
    let r = runs.clone();
    vcx.update(|w, cx| open_palette(w, cx, vec![Command::new("a", "Voce", "Gruppo")], move |_, _, _| r.set(r.get() + 1)));
    draw(&mut vcx);
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx);
    assert_eq!(runs.get(), 1);
}

#[gpui_kit::test]
fn cio_che_il_comando_apre_tiene_il_fuoco(cx: &mut TestAppContext) {
    let mut vcx = setup(cx);
    let closed = Rc::new(Cell::new(false));
    let c = closed.clone();
    vcx.update(|w, cx| {
        open_palette(w, cx, vec![Command::new("a", "Voce", "Gruppo")], move |_, w, cx| {
            let (c, v) = (c.clone(), cx.new(|_| Vuota));
            open_fullscreen(w, cx, Fullscreen::new(v).on_close_request(move |_, _| {
                c.set(true);
                true
            }));
        })
    });
    draw(&mut vcx);
    vcx.simulate_keystrokes("enter");
    draw(&mut vcx);
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);
    assert!(closed.get(), "Esc arriva alla vista aperta dal comando");
}

#[gpui_kit::test]
fn la_rotella_scorre_l_elenco(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, ScrollDelta, point, px, size};
    use kosmos::inspect::{self, Role};
    let _serial = crate::serial();
    let mut vcx = setup(cx);
    vcx.simulate_resize(size(px(900.), px(700.)));
    vcx.update(|w, cx| open_palette(w, cx, (0..50).map(|i| Command::new(format!("{i}"), format!("Voce {i}"), "Gruppo")).collect(), |_, _, _| {}));
    inspect::set_active(true);
    let first = |vcx: &mut VisualTestContext| {
        for _ in 0..2 {
            inspect::clear();
            draw(vcx);
        }
        inspect::nodes().iter().find(|n| n.probe.role == Role::ListItem && n.probe.text.as_deref() == Some("Voce 0")).expect("Voce 0").bounds
    };
    let before = first(&mut vcx);
    vcx.simulate_event(gpui_kit::ScrollEvent { position: before.center(), delta: ScrollDelta::Pixels(point(px(0.), px(-200.))), modifiers: Modifiers::default(), ..Default::default() });
    let after = first(&mut vcx);
    inspect::set_active(false);
    assert!(after.origin.y < before.origin.y - px(100.), "{:?} -> {:?}", before.origin, after.origin);
}

#[gpui_kit::test]
fn un_doppio_clic_esegue_il_comando_una_volta(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, px, size};
    use kosmos::inspect::{self, Role};
    let _serial = crate::serial();
    let mut vcx = setup(cx);
    vcx.simulate_resize(size(px(900.), px(700.)));
    let runs = Rc::new(Cell::new(0));
    let r = runs.clone();
    vcx.update(|w, cx| open_palette(w, cx, vec![Command::new("a", "Voce", "Gruppo")], move |_, _, _| r.set(r.get() + 1)));
    inspect::set_active(true);
    // Palette a regime: solo da lì l'uscita dura qualche fotogramma.
    for _ in 0..2 {
        inspect::clear();
        draw(&mut vcx);
        vcx.executor().advance_clock(std::time::Duration::from_secs(1));
    }
    let at = inspect::nodes().iter().find(|n| n.probe.role == Role::ListItem).expect("voce").bounds.center();
    inspect::set_active(false);
    vcx.simulate_click(at, Modifiers::default());
    vcx.simulate_click(at, Modifiers::default());
    draw(&mut vcx);
    assert_eq!(runs.get(), 1);
}

/// Apre la palette, la chiude con `close` e subito dopo clicca la riga che durante l'uscita si vede ancora.
fn clic_durante_l_uscita(cx: &mut TestAppContext, close: impl Fn(&mut VisualTestContext)) -> usize {
    use gpui_kit::{Modifiers, px, size};
    use kosmos::inspect::{self, Role};
    let _serial = crate::serial();
    let mut vcx = setup(cx);
    vcx.simulate_resize(size(px(900.), px(700.)));
    let runs = Rc::new(Cell::new(0));
    let r = runs.clone();
    vcx.update(|w, cx| open_palette(w, cx, vec![Command::new("a", "Voce", "Gruppo")], move |_, _, _| r.set(r.get() + 1)));
    inspect::set_active(true);
    for _ in 0..2 {
        inspect::clear();
        draw(&mut vcx);
        vcx.executor().advance_clock(std::time::Duration::from_secs(1));
    }
    let at = inspect::nodes().iter().find(|n| n.probe.role == Role::ListItem).expect("voce").bounds.center();
    close(&mut vcx);
    inspect::clear();
    draw(&mut vcx);
    assert!(inspect::nodes().iter().any(|n| n.probe.role == Role::ListItem), "la palette è ancora in uscita");
    inspect::set_active(false);
    vcx.simulate_click(at, Modifiers::default());
    draw(&mut vcx);
    runs.get()
}

#[gpui_kit::test]
fn dopo_esc_un_clic_su_una_riga_in_uscita_non_esegue(cx: &mut TestAppContext) {
    assert_eq!(clic_durante_l_uscita(cx, |vcx| vcx.simulate_keystrokes("escape")), 0);
}

#[gpui_kit::test]
fn dopo_un_clic_fuori_un_clic_su_una_riga_in_uscita_non_esegue(cx: &mut TestAppContext) {
    let fuori = |vcx: &mut VisualTestContext| vcx.simulate_click(gpui_kit::point(gpui_kit::px(10.), gpui_kit::px(690.)), Default::default());
    assert_eq!(clic_durante_l_uscita(cx, fuori), 0);
}
