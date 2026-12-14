//! P-12: l'espansione dell'albero corre con le righe che escono ancora disegnate; con il movimento ridotto è immediata.

use gpui_kit::prelude::*;
use gpui_kit::{point, px, size};

use super::tests_view::events;
use super::TreeEvent;

#[gpui_kit::test]
fn expansion_runs_with_the_leaving_rows_and_is_immediate_with_reduced_motion(cx: &mut gpui_kit::TestAppContext) {
    let (view, vcx, log) = events(cx);
    // Un solo disegno prima dei tasti: ogni `vcx.draw` aggiunge i gestori della vista e i tasti arriverebbero due volte.
    vcx.draw(point(px(0.), px(0.)), size(px(240.), px(400.)), |_, _| gpui_kit::div().size(px(400.)).child(view.clone()));
    vcx.update(|w, cx| {
        let f = view.update(cx, |t, cx| t.focus_handle(cx));
        w.focus(&f, cx);
    });
    // Chiusura di A: le sue due righe escono ma restano disegnate per la corsa, sotto la linea di A.
    vcx.simulate_keystrokes("down left");
    let u = vcx.update(|_, cx| view.read(cx).unfold.clone()).expect("corsa in chiusura");
    assert_eq!((u.open, u.n, u.ghosts.len(), u.line), (false, 2, 2, 1));
    vcx.simulate_keystrokes("right");
    let u = vcx.update(|_, cx| view.read(cx).unfold.clone()).expect("corsa in apertura");
    assert_eq!((u.open, u.n, u.ghosts.len()), (true, 2, 0));
    vcx.update(|_, cx| cx.set_reduce_motion(true));
    vcx.simulate_keystrokes("left");
    assert!(matches!(log.borrow().last(), Some(TreeEvent::Toggle { id, open: false }) if id.as_ref() == "A"));
    assert!(vcx.update(|_, cx| view.read(cx).unfold.is_none()), "movimento ridotto: nessuna corsa");
    // La resa a metà chiusura disegna le righe che escono senza cadere.
    vcx.update(|_, cx| cx.set_reduce_motion(false));
    vcx.simulate_keystrokes("right left");
    assert!(vcx.update(|_, cx| view.read(cx).unfold.as_ref().is_some_and(|u| !u.open)));
    vcx.draw(point(px(0.), px(0.)), size(px(240.), px(400.)), |_, _| gpui_kit::div().size(px(400.)).child(view.clone()));
}
