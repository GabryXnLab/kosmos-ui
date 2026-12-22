//! Le cache dei grafici seguono l'ambiente (lingua, scala del testo), non solo i dati e le dimensioni.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Modifiers, MouseButton, Window, div, point, Render, TestAppContext, VisualTestContext, px, size};

use super::{LineChart, Series};
use crate::{Labels, Plot, PlotState, install, presets, set_accessibility, set_labels};

/// Finestra 600×400 con `view` come radice, già disegnata.
pub(super) fn open<V: Render>(cx: &mut TestAppContext, view: V) -> (Entity<V>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        set_labels(Labels::italian(), cx);
    });
    let window = cx.add_window(move |_, _| view);
    let root = window.root(cx).expect("radice");
    let mut v = VisualTestContext::from_window(window.into(), cx);
    v.simulate_resize(size(px(600.), px(400.)));
    redraw(&mut v);
    (root, v)
}

pub(super) fn redraw(v: &mut VisualTestContext) {
    v.update(|w, _| w.refresh());
    v.run_until_parked();
}

pub(super) fn english(v: &mut VisualTestContext) {
    v.update(|_, cx| set_labels(Labels::english(), cx));
    redraw(v);
}

#[gpui_kit::test]
fn end_labels_follow_language_and_text_scale(cx: &mut TestAppContext) {
    let (c, mut v) = open(cx, LineChart::new().series(vec![Series::new("a", vec![0., 1.], vec![1., 38.5])]).end_labels());
    let ends = |v: &VisualTestContext| c.read_with(v, |c, _| c.ends.as_ref().map(|e| (e.labels[0].1.to_string(), e.margin_r)).expect("fine"));
    let before = ends(&v);
    assert!(before.0.contains(','), "{before:?}");
    english(&mut v);
    assert_eq!(ends(&v).0, before.0.replace(',', "."));
    v.update(|_, cx| set_accessibility(false, 3., cx));
    redraw(&mut v);
    assert!(ends(&v).1 > before.1, "{:?} {before:?}", ends(&v));
}

/// `Plot` in una vista che conta i suoi disegni.
struct Counted(Entity<PlotState>, Rc<Cell<usize>>);

impl Render for Counted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.1.set(self.1.get() + 1);
        div().size_full().child(Plot::new(&self.0))
    }
}

#[gpui_kit::test]
fn plot_redraws_only_when_the_pointer_changes_something(cx: &mut TestAppContext) {
    let n = Rc::new(Cell::new(0));
    let st = cx.new(|_| {
        let mut s = PlotState::default();
        s.set_series(vec![Series::new("a", vec![0., 1.], vec![0., 0.])]);
        s
    });
    let (_, mut v) = open(cx, Counted(st.clone(), n.clone()));
    let mut moves = |to: [(f32, f32); 3], button: Option<MouseButton>| {
        n.set(0);
        for (x, y) in to {
            v.simulate_mouse_move(point(px(x), px(y)), button, Modifiers::default());
            v.run_until_parked();
        }
        n.get()
    };
    let far = [(300., 40.), (310., 40.), (320., 40.)];
    moves(far, None);
    assert_eq!(moves(far, None), 0, "lontano dai punti non cambia nulla");
    let area = st.read_with(cx, |s, _| s.plot_bounds.expect("disegnato"));
    let mut v = moves;
    let near = (f32::from(area.right()) - 2., f32::from(area.center().y));
    assert_eq!(v([near, near, near], None), 1, "sullo stesso punto un disegno solo");
}
