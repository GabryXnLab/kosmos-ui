use super::*;
// Il glob di `super` porta anche la macro `test` di gpui, che si espanderebbe in se stessa.
use core::prelude::v1::test;
use crate::presets;
use gpui_kit::{Context, TestAppContext, VisualTestContext};

struct Home(Wallpaper);

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let card = crate::GlassSurface::new("card").w(Pixels::from(120.)).h(Pixels::from(60.));
        div().size_full().child(Backdrop::new("sfondo", &self.0).child(card))
    }
}

fn made(w: &Wallpaper) -> Option<(usize, usize)> {
    w.0.made.lock().unwrap().as_ref().map(|s| s.key.size)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

/// Il fotogramma si chiude con la scena ancora da calcolare: al primo disegno e dopo una rotazione resta l'ultima valida,
/// e la nuova arriva solo quando gira il lavoro in sottofondo.
#[gpui_kit::test]
fn drawing_never_waits_for_the_blur(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(presets::respiro(), true, cx);
    });
    let window = cx.add_window(|_, _| Home(Wallpaper::gradient([crate::tokens::hex(0x203040), crate::tokens::hex(0x804020)])));
    let wall = window.update(cx, |h, _, _| h.0.clone()).unwrap();
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.simulate_resize(size(Pixels::from(400.), Pixels::from(300.)));
    draw(&mut cx);
    cx.run_until_parked();
    let first = made(&wall).expect("scena pronta a riposo");

    // Rotazione: il fotogramma nella misura nuova si chiude con la scena di prima.
    cx.update(|window, cx| {
        window.resize(size(Pixels::from(300.), Pixels::from(400.)));
        window.refresh();
        window.draw(cx).clear(cx);
        assert_eq!(made(&wall), Some(first), "resta l'ultima valida");
    });
    cx.simulate_resize(size(Pixels::from(300.), Pixels::from(400.)));
    draw(&mut cx);
    cx.run_until_parked();
    let turned = made(&wall).expect("scena della misura nuova");
    assert_eq!(turned, (first.1, first.0));

    let other = Wallpaper::gradient([crate::tokens::hex(0x112233)]);
    let next = other.clone();
    window.update(&mut cx.cx, |h, w, cx| {
        h.0 = next;
        w.refresh();
        cx.notify();
    }).unwrap();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
        assert_eq!(made(&other), None, "il disegno è finito e la sfocatura non è ancora partita");
    });
    cx.run_until_parked();
    assert_eq!(made(&other), Some(turned));
}

#[test]
fn an_old_scene_covers_the_rotated_window() {
    let b = Bounds::new(point(Pixels::from(10.), Pixels::from(0.)), size(Pixels::from(300.), Pixels::from(400.)));
    let c = covering(size(400., 300.), b);
    assert_eq!(c.center(), b.center());
    assert_eq!(c.size.height, b.size.height);
    assert!(c.size.width > b.size.width);
}
