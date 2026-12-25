//! Il campo dei tag in una finestra di prova: clic, digitazione, virgola.

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Focusable, IntoElement, Render, Window, div};
use gpui_kit::{point, px};

use super::tag_field::{TagEvent, TagField};

/// Il campo vive dentro un contenitore dimensionato, come nelle pagine.
struct Wrap(Entity<TagField>);

impl Render for Wrap {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(420.)).h(px(40.)).child(self.0.clone())
    }
}

#[gpui_kit::test]
fn click_then_typing_with_a_comma_makes_a_chip_and_keeps_focus(cx: &mut gpui_kit::TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (v, vcx) = cx.add_window_view(|w, cx| Wrap(cx.new(|cx| TagField::new(w, cx))));
    let field = v.read_with(vcx, |v, _| v.0.clone());
    field.update(vcx, |f, cx| f.set_tags(["fisica/cinematica"], cx));
    let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let l = log.clone();
    vcx.update(|_, cx| cx.subscribe(&field, move |_, ev: &TagEvent, _| l.borrow_mut().push(ev.clone())).detach());
    vcx.simulate_click(point(px(300.), px(16.)), Default::default());
    let focus = field.read_with(vcx, |f, cx| f.input_for_test().read(cx).focus_handle(cx).clone());
    assert!(vcx.update(|w, _| focus.is_focused(w)), "focus dopo il clic");
    vcx.simulate_keystrokes("f i s i c a");
    assert_eq!(field.read_with(vcx, |f, cx| f.input_for_test().read(cx).value()), "fisica", "testo visibile");
    vcx.simulate_keystrokes(",");
    assert_eq!(field.read_with(vcx, |f, _| f.tags().to_vec()), ["fisica/cinematica", "fisica"]);
    assert_eq!(*log.borrow(), [TagEvent::Added("fisica".into())]);
}

/// Scrive «a», scende `downs` volte nel menu, cambia i tag noti in `after`, preme Invio e restituisce i tag.
fn enter_after_set_known(cx: &mut gpui_kit::TestAppContext, downs: usize, after: &[&'static str]) -> Vec<gpui_kit::SharedString> {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (v, vcx) = cx.add_window_view(|w, cx| Wrap(cx.new(|cx| TagField::new(w, cx))));
    let field = v.read_with(vcx, |v, _| v.0.clone());
    field.update(vcx, |f, cx| f.set_known(["aa", "ab", "ac"], cx));
    vcx.simulate_click(point(px(300.), px(16.)), Default::default());
    vcx.simulate_keystrokes("a");
    for _ in 0..downs {
        vcx.simulate_keystrokes("down");
    }
    field.update(vcx, |f, cx| f.set_known(after.iter().copied(), cx));
    vcx.simulate_keystrokes("enter");
    field.read_with(vcx, |f, _| f.tags().to_vec())
}

#[gpui_kit::test]
fn enter_takes_the_highlighted_tag_after_the_known_tags_shrink(cx: &mut gpui_kit::TestAppContext) {
    assert_eq!(enter_after_set_known(cx, 2, &["aa", "ac"]), ["ac"]);
}

#[gpui_kit::test]
fn enter_takes_the_first_suggestion_when_the_highlighted_tag_is_gone(cx: &mut gpui_kit::TestAppContext) {
    assert_eq!(enter_after_set_known(cx, 2, &["aa"]), ["aa"]);
}
