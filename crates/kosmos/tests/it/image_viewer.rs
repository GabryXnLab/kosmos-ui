//! Il visore di immagini: doppio tocco, pinch grezzo, tastiera, sfoglio di lato e nodo accessibile.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{Entity, Pixels, Point, RenderImage, TestAppContext, KeyUpEvent, Keystroke, TouchId, TouchPhase, VisualTestContext, Modifiers, MouseButton, point, px, size};
use image::{Frame, RgbaImage};
use kosmos::inspect::{self, Role};
use kosmos::{ImageViewer, ImageViewerEvent, install, presets};

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn zoom(view: &Entity<ImageViewer>, vcx: &mut VisualTestContext) -> f32 {
    view.update(vcx, |v, _| v.zoom())
}

fn finger(view: &Entity<ImageViewer>, vcx: &mut VisualTestContext, id: u64, phase: TouchPhase, at: Point<Pixels>) {
    vcx.update(|w, cx| view.update(cx, |v, cx| v.touch(TouchId(id), phase, at, w, cx)));
}

#[gpui_kit::test]
fn gesti_tastiera_e_sfoglio(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
        cx.set_reduce_motion(true);
    });
    let picture = || Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::new(40, 30))]));
    let window = cx.add_window(|_, cx| ImageViewer::new(picture(), "Foto", cx));
    let view = window.root(cx).unwrap();
    let events: Rc<RefCell<Vec<ImageViewerEvent>>> = Rc::default();
    let seen = events.clone();
    cx.update(|cx| cx.subscribe(&view, move |_, e: &ImageViewerEvent, _| seen.borrow_mut().push(*e)).detach());
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(400.), px(800.)));
    inspect::set_active(true);
    draw(&mut vcx);
    let node = inspect::nodes().into_iter().find(|n| n.probe.role == Role::Image).expect("nodo immagine");
    assert_eq!((node.probe.label.as_deref(), node.probe.text.as_deref()), (Some("Foto"), Some("100%")));
    inspect::set_active(false);

    let middle = point(px(200.), px(400.));
    let start = point(px(350.), px(400.));
    let drag = |vcx: &mut VisualTestContext, to: Point<Pixels>| {
        vcx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
        vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    };

    // Adattata: trascinata a sinistra chiede la successiva.
    drag(&mut vcx, point(px(20.), px(400.)));
    assert_eq!(events.take(), [ImageViewerEvent::Next]);

    // Doppio tocco: ingrandisce; ingrandita, lo stesso trascinamento non sfoglia.
    vcx.simulate_click(middle, Modifiers::default());
    vcx.simulate_click(middle, Modifiers::default());
    assert_eq!(zoom(&view, &mut vcx), 2.5);
    drag(&mut vcx, point(px(20.), px(400.)));
    assert_eq!(events.take(), []);

    // Tastiera: `0` adatta, le frecce sfogliano, `+` ingrandisce. Il fuoco arriva col Tab.
    vcx.update(|w, cx| w.focus_next(cx));
    draw(&mut vcx);
    vcx.simulate_keystrokes("0 left right +");
    assert_eq!(events.take(), [ImageViewerEvent::Previous, ImageViewerEvent::Next]);
    assert_eq!(zoom(&view, &mut vcx), 1.5);
    vcx.simulate_keystrokes("0 enter");
    vcx.simulate_event(KeyUpEvent { keystroke: Keystroke::parse("enter").expect("tasto") });
    vcx.run_until_parked();
    assert_eq!(zoom(&view, &mut vcx), 2.5, "Invio ingrandisce");
    vcx.simulate_keystrokes("0");

    // Due dita che si allontanano del doppio.
    finger(&view, &mut vcx, 1, TouchPhase::Started, point(px(150.), px(400.)));
    finger(&view, &mut vcx, 2, TouchPhase::Started, point(px(250.), px(400.)));
    finger(&view, &mut vcx, 1, TouchPhase::Moved, point(px(100.), px(400.)));
    finger(&view, &mut vcx, 2, TouchPhase::Moved, point(px(300.), px(400.)));
    finger(&view, &mut vcx, 1, TouchPhase::Ended, point(px(100.), px(400.)));
    finger(&view, &mut vcx, 2, TouchPhase::Ended, point(px(300.), px(400.)));
    assert_eq!(zoom(&view, &mut vcx), 2.);
    assert_eq!(events.take(), []);
}
