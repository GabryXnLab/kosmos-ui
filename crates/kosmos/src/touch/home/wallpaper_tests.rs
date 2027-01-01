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

/// Il ritaglio arrotondato come fa `Window::paint_image`: il primo e l'ultimo texel restano fuori su ogni lato.
#[test]
fn a_stretched_source_never_samples_its_border() {
    let inside = |from: f32, start: Pixels, len: Pixels, whole_start: Pixels, whole: Pixels| {
        let first = ((start - whole_start) / whole * from).round();
        let texels = (len / whole * from).round();
        first >= 1. && first + texels <= from - 1.
    };
    for side in [GRADIENT_SIDE, WAVES_SIDE] {
        let from = side as f32;
        for (w, h) in (300..1400).flat_map(|v| [(800., v as f32), (v as f32, 800.), (v as f32, v as f32)]) {
            let b = Bounds::new(point(Pixels::from(0.), Pixels::from(0.)), size(Pixels::from(w), Pixels::from(h)));
            let at = spread(size(from, from), b);
            assert!(inside(from, b.origin.x, b.size.width, at.origin.x, at.size.width), "larghezza, {side} su {w}x{h}");
            assert!(inside(from, b.origin.y, b.size.height, at.origin.y, at.size.height), "altezza, {side} su {w}x{h}");
        }
    }
}

/// Il ritaglio di una sotto-regione di `blurred_image` (un vetro sul bordo dello schermo) non campiona mai il primo
/// né l'ultimo texel, nemmeno quando inizio e lunghezza cadono entrambi su `.5` (es. `[960, 1280]` su 320 texel).
#[test]
fn a_clipped_blur_never_samples_its_border() {
    let inside = |from: f32, start: f32, len: f32, whole_start: f32, whole: f32| {
        let first = ((start - whole_start) / whole * from).round();
        let texels = (len / whole * from).round();
        first >= 1. && first + texels <= from - 1.
    };
    for (from, span) in [(200., 800.), (320., 1280.), (134., 800.), (214., 1280.), (50., 800.)] {
        let whole = Bounds::new(point(Pixels::ZERO, Pixels::ZERO), size(Pixels::from(span), Pixels::from(span)));
        let at = inset_for_clip(whole, size(from, from));
        let (ws, wl) = (f32::from(at.origin.x), f32::from(at.size.width));
        for (x0, x1) in [(0., span), (0., span * 0.25), (span * 0.25, span), (span * 0.75, span), (225., span)] {
            assert!(inside(from, x0, x1 - x0, ws, wl), "from={from} span={span} x={x0}..{x1}");
        }
    }
}

#[test]
fn one_theme_has_one_wallpaper() {
    let p = *presets::respiro().palette(true);
    let a = Wallpaper::waves(&p);
    assert!(Arc::ptr_eq(&a.0, &Wallpaper::waves(&p).0));
    assert!(Arc::ptr_eq(&a.frosted().0, &a.frosted().0));
    assert!(!Arc::ptr_eq(&a.0, &Wallpaper::waves(presets::respiro().palette(false)).0));
}

/// La vista che nasce uguale a una già vista (il blocco, a ogni blocco) trova scena e superfici pronte: nessun calcolo.
/// E quella che se ne va non toglie alla GPU ciò che l'altra mostra.
#[gpui_kit::test]
fn a_reborn_view_computes_nothing(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(presets::respiro(), true, cx);
    });
    let wall = Wallpaper::gradient([crate::tokens::hex(0x203040), crate::tokens::hex(0x804020)]);
    let show = |cx: &mut TestAppContext| {
        let wall = wall.clone();
        let window = cx.open_window(size(Pixels::from(400.), Pixels::from(300.)), |_, _| Home(wall));
        let mut v = VisualTestContext::from_window(window.into(), cx);
        for _ in 0..3 {
            draw(&mut v);
            v.run_until_parked();
        }
        window
    };
    let scene = || wall.0.made.lock().unwrap().clone().expect("scena pronta");
    let first = show(cx);
    let (before, faces) = (scene(), scene().glasses.len());
    assert!(faces > 0, "la superficie è tenuta con la scena");
    let second = show(cx);
    assert!(Arc::ptr_eq(&before, &scene()));
    assert_eq!(scene().glasses.len(), faces, "nessuna superficie calcolata di nuovo");
    assert!(Arc::strong_count(&before.blurred_image) >= 3, "la mostrano in due");
    second.update(cx, |_, w, _| w.remove_window()).unwrap();
    cx.run_until_parked();
    assert_eq!(Arc::strong_count(&before.blurred_image), 2, "resta quella della prima vista");
    first.update(cx, |_, w, _| w.remove_window()).unwrap();
}

struct Page {
    wall: Wallpaper,
    cards: usize,
    drawn: usize,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn += 1;
        let cards = (0..self.cards).map(|i| crate::GlassSurface::new(("card", i)).w(Pixels::from(80. + 20. * i as f32)).h(Pixels::from(40.)));
        div().size_full().child(Backdrop::new("sfondo", &self.wall).children(cards))
    }
}

/// Quante volte si disegna una pagina con `cards` superfici, da aperta a ferma.
fn draws(wall: &Wallpaper, cards: usize, cx: &mut TestAppContext) -> usize {
    let wall = wall.clone();
    let window = cx.open_window(size(Pixels::from(400.), Pixels::from(640.)), |_, _| Page { wall, cards, drawn: 0 });
    let v = VisualTestContext::from_window(window.into(), cx);
    v.run_until_parked();
    window.update(cx, |p, _, _| p.drawn).unwrap()
}

/// Un ridisegno in più è un fotogramma pieno in più: su una GPU piccola si vede.
#[gpui_kit::test]
fn a_page_is_redrawn_once_for_all_its_glass(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(presets::respiro(), true, cx);
    });
    let wall = Wallpaper::waves(presets::respiro().palette(true)).frosted();
    assert_eq!(draws(&wall, 0, cx), 1, "la sorgente è già lo sfondo definitivo");
    let other = Wallpaper::gradient([crate::tokens::hex(0x203040), crate::tokens::hex(0x102030)]);
    assert_eq!(draws(&other, 4, cx), 2, "scena e superfici arrivano insieme");
    let glasses = other.0.made.lock().unwrap().as_ref().map(|s| s.glasses.len());
    assert_eq!(glasses, Some(4), "tutte calcolate senza aspettare un altro fotogramma");
    assert_eq!(draws(&other, 4, cx), 1, "la seconda apertura ha già tutto");
    // Una finestra Wayland nasce a 1×1: quella misura non scaccia la scena buona.
    let good = made(&other);
    cx.open_window(size(Pixels::from(1.), Pixels::from(1.)), |_, _| Page { wall: other.clone(), cards: 4, drawn: 0 });
    cx.run_until_parked();
    assert_eq!(made(&other), good);
}
