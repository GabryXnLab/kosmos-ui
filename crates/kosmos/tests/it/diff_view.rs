//! RQ-06/RQ-07: `DiffView`, blocchi con gronda +/−, selezione per blocco con stato del chiamante.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, Modifiers, Render, SharedString, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{DiffHunk, DiffView, install, presets};

struct Vista(Vec<SharedString>, Rc<RefCell<Vec<String>>>);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let log = self.1.clone();
        let hunks = vec![DiffHunk::new("h1", 4, ["vecchia"], ["nuova", "altra"]).context(["prima"]), DiffHunk::new("h2", 20, ["x"], ["y"])];
        div().w(px(600.)).child(DiffView::new("diff", hunks).chosen(self.0.clone()).on_toggle(move |id, _, _| log.borrow_mut().push(id.to_string())))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn toggle_reports_the_hunk_id_and_chosen_state_comes_from_the_caller(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let l = log.clone();
    let window = cx.add_window(move |window, cx| gpui_kit::base::Root::new(cx.new(|_| Vista(vec!["h2".into()], l)), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(700.), px(500.)));
    vcx.update(|w, _| w.activate_window());
    draw(&mut vcx);
    inspect::set_active(true);
    draw(&mut vcx);

    let boxes: Vec<_> = inspect::nodes().into_iter().filter(|n| n.probe.role == Role::Checkbox).collect();
    assert_eq!(boxes.len(), 2);
    assert_eq!(boxes[0].probe.text.as_deref(), Some("Dalla riga 4"));
    assert!(!boxes[0].probe.checked.unwrap_or(false) && boxes[1].probe.checked.unwrap_or(false), "scelto = h2, dal chiamante");
    assert!(inspect::nodes().iter().any(|n| n.probe.role == Role::List && n.probe.text.as_deref() == Some("Modifiche")));

    vcx.simulate_click(boxes[1].bounds.center(), Modifiers::default());
    draw(&mut vcx);
    vcx.simulate_click(boxes[0].bounds.center(), Modifiers::default());
    draw(&mut vcx);
    assert_eq!(*log.borrow(), ["h2", "h1"]);
    inspect::set_active(false);
}
