use std::cell::RefCell;
use std::rc::Rc;

use core::prelude::v1::test;

use super::*;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::presets;
use gpui_kit::{Context, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

type Log = Rc<RefCell<Vec<usize>>>;

struct View {
    log: Log,
    recents: usize,
}

/// Un elemento come le icone di app: un controllo di Kosmos che entra nel gruppo di chi lo ospita.
#[derive(IntoElement)]
struct Tile(usize, Log);

impl RenderOnce for Tile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Tile(n, log) = self;
        let side = HomeDockMetrics::of(WidthClass::of_window(window)).icon;
        Control::new(("app", n).into(), "App".into(), Role::Button)
            .roving()
            .activate(Some(Box::new(move |_, _, _| log.borrow_mut().push(n))))
            .build(side / 2., window, cx, move |_, d| d.size(side))
    }
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tile = |n: usize| Tile(n, self.log.clone());
        div().size_full().child(HomeDock::new("dock").items((0..4).map(tile)).recents((4..4 + self.recents).map(tile)))
    }
}

fn open(cx: &mut TestAppContext, recents: usize) -> (Log, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(presets::respiro(), true, cx);
    });
    let log = Log::default();
    let view = cx.new(|_| View { log: log.clone(), recents });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(view, window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.update(|w, _| w.activate_window());
    (log, vcx)
}

fn resize(cx: &mut VisualTestContext, width: f32) {
    cx.simulate_resize(size(px(width), px(600.)));
    draw(cx);
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
}

fn bounds(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("manca {id}"))
}

/// Misure del rapporto: icona, margini (più il filo del bordo) e distanze nelle tre classi.
#[gpui_kit::test]
fn geometry_follows_the_width_class(cx: &mut TestAppContext) {
    let (_, mut cx) = open(cx, 2);

    resize(&mut cx, 390.);
    let dock = bounds(&mut cx, "home-dock");
    let (first, last) = (bounds(&mut cx, "home-dock-item-0"), bounds(&mut cx, "home-dock-item-3"));
    assert_eq!(dock.size, size(px(390.), px(74.)), "telefono: largo pieno, 52 + 2 × (10 + 1)");
    assert_eq!(first.size, size(px(52.), px(52.)));
    let (left, right) = (first.left() - dock.left(), dock.right() - last.right());
    assert!((left - right).abs() <= px(1.) && left > px(15.), "spazio distribuito attorno: {left:?} {right:?}");
    assert!(cx.debug_bounds("home-dock-item-4").is_none(), "sul telefono niente recenti");

    // Larghezza, icona, distanza, margine laterale col filo, altezza, larghezza del dock.
    for (window, icon, gap, pad, height, width) in [(800., 64., 20., 27., 94., 559.), (1280., 60., 18., 25., 86., 519.)] {
        resize(&mut cx, window);
        let dock = bounds(&mut cx, "home-dock");
        let (a, b) = (bounds(&mut cx, "home-dock-item-0"), bounds(&mut cx, "home-dock-item-1"));
        assert_eq!(dock.size, size(px(width), px(height)), "finestra {window}");
        assert!((dock.center().x - px(window / 2.)).abs() <= px(1.), "al centro");
        assert_eq!(a.size, size(px(icon), px(icon)));
        assert_eq!(a.left() - dock.left(), px(pad));
        assert_eq!(b.left() - a.right(), px(gap));
        assert_eq!(HomeDockMetrics::of(WidthClass::of(px(window))).icon, px(icon));
    }
}

#[gpui_kit::test]
fn separator_divides_items_from_recents(cx: &mut TestAppContext) {
    let (_, mut cx) = open(cx, 2);
    resize(&mut cx, 800.);
    let line = bounds(&mut cx, "home-dock-separator");
    let (before, after) = (bounds(&mut cx, "home-dock-item-3"), bounds(&mut cx, "home-dock-item-4"));
    assert_eq!(line.size, size(px(1.), px(42.)));
    assert_eq!((line.left() - before.right(), after.left() - line.right()), (px(20.), px(20.)));

    resize(&mut cx, 390.);
    assert!(cx.debug_bounds("home-dock-separator").is_none(), "senza recenti in vista niente filo");
}

#[gpui_kit::test]
fn no_separator_without_recents(cx: &mut TestAppContext) {
    let (_, mut cx) = open(cx, 0);
    resize(&mut cx, 800.);
    bounds(&mut cx, "home-dock-item-3");
    assert!(cx.debug_bounds("home-dock-separator").is_none());
}

/// Pressione e rilascio veri: l'attivazione da tastiera di gpui scatta sul rilascio.
fn key(cx: &mut VisualTestContext, k: &str) {
    let keystroke = cx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    cx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    cx.simulate_event(KeyUpEvent { keystroke });
    draw(cx);
}

/// Una sola fermata di Tab; le frecce percorrono anche le recenti, oltre il filo, e Invio attiva.
#[gpui_kit::test]
fn keyboard_walks_the_dock(cx: &mut TestAppContext) {
    let (log, mut cx) = open(cx, 2);
    resize(&mut cx, 800.);
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    key(&mut cx, "enter");
    cx.simulate_keystrokes("right");
    draw(&mut cx);
    key(&mut cx, "space");
    cx.simulate_keystrokes("end");
    draw(&mut cx);
    key(&mut cx, "enter");
    cx.simulate_keystrokes("tab");
    draw(&mut cx);
    key(&mut cx, "enter");
    assert_eq!(*log.borrow(), [0, 1, 5, 5]);
}
