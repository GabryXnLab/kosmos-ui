//! Griglia di app: celle uguali nelle tre classi di larghezza, divisione in pagine, frecce fra le celle.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{Node, Role};
use kosmos::touch::{AppGrid, AppIcon};
use kosmos::{install, presets};

use crate::home_apps::{art, focused, key, redraw};

struct Grid {
    apps: usize,
    page: Rc<Cell<usize>>,
}

impl Render for Grid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (page, view) = (self.page.clone(), cx.entity());
        let apps = (0..self.apps).map(|i| AppIcon::new(("app", i), format!("a{i:02}"), art()));
        div().size_full().child(AppGrid::new("griglia", apps).page(self.page.get()).on_page(move |i, _, cx| {
            page.set(i);
            view.update(cx, |_, cx| cx.notify());
        }))
    }
}

fn open(cx: &mut TestAppContext, width: f32, height: f32, apps: usize, page: Rc<Cell<usize>>) -> (VisualTestContext, Vec<Node>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
        cx.set_reduce_motion(true);
    });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| Grid { apps, page }), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(width), px(height)));
    let nodes = settled(&mut vcx);
    (vcx, nodes)
}

/// La griglia si misura al primo disegno e si riempie al successivo.
fn settled(vcx: &mut VisualTestContext) -> Vec<Node> {
    redraw(vcx);
    redraw(vcx)
}

fn of_role(nodes: &[Node], role: Role) -> Vec<&Node> {
    nodes.iter().filter(|n| n.probe.role == role).collect()
}

fn names(nodes: &[Node]) -> Vec<String> {
    of_role(nodes, Role::Button).iter().map(|n| n.probe.text.clone().unwrap_or_default().to_string()).collect()
}

struct Expected {
    size: (f32, f32),
    cell: (f32, f32),
    /// Passo fra colonne e fra righe.
    step: (f32, f32),
    per_page: usize,
}

fn check(cx: &mut TestAppContext, e: Expected) {
    let _serial = crate::serial();
    let page = Rc::new(Cell::new(0));
    let (mut vcx, nodes) = open(cx, e.size.0, e.size.1, 40, page.clone());
    let close = |a: gpui_kit::Pixels, b: f32| (f32::from(a) - b).abs() <= 1.;

    let cells = of_role(&nodes, Role::Button);
    assert_eq!(cells.len(), e.per_page, "solo la pagina in vista");
    let first = cells[0].bounds;
    for (i, c) in cells.iter().enumerate() {
        let b = c.bounds;
        assert!(close(b.size.width, e.cell.0) && close(b.size.height, e.cell.1), "{i}: {b:?}");
        assert!(close(b.origin.x - first.origin.x, (i % 4) as f32 * e.step.0), "{i}: {b:?}");
        assert!(close(b.origin.y - first.origin.y, (i / 4) as f32 * e.step.1), "{i}: {b:?}");
    }

    let dots = of_role(&nodes, Role::Tab);
    assert_eq!(dots.len(), 2);
    vcx.simulate_click(dots[1].bounds.center(), Default::default());
    assert_eq!(page.get(), 1);
    let nodes = settled(&mut vcx);
    let rest: Vec<String> = (e.per_page..40).map(|i| format!("a{i:02}")).collect();
    assert_eq!(names(&nodes), rest);
    let second = of_role(&nodes, Role::Button)[0].bounds;
    assert!(close(second.origin.x, f32::from(first.origin.x)) && close(second.origin.y, f32::from(first.origin.y)), "stesso posto: {second:?}");
    assert!(close(second.size.width, e.cell.0), "celle uguali anche nella pagina non piena");
}

#[gpui_kit::test]
fn narrow_grid(cx: &mut TestAppContext) {
    check(cx, Expected { size: (390., 800.), cell: (93., 83.), step: (99., 91.), per_page: 32 });
}

#[gpui_kit::test]
fn medium_grid(cx: &mut TestAppContext) {
    check(cx, Expected { size: (800., 1280.), cell: (183.5, 117.), step: (201.5, 145.), per_page: 32 });
}

#[gpui_kit::test]
fn wide_grid(cx: &mut TestAppContext) {
    check(cx, Expected { size: (1280., 800.), cell: (302.5, 104.), step: (320.5, 126.), per_page: 24 });
}

#[gpui_kit::test]
fn one_page_is_centred_without_dots(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (_, nodes) = open(cx, 390., 800., 6, Rc::default());
    assert!(of_role(&nodes, Role::Tab).is_empty());
    let cells = of_role(&nodes, Role::Button);
    assert_eq!(cells.len(), 6);
    // Due righe: 83 + 8 + 83.
    assert!((f32::from(cells[0].bounds.origin.y) - 313.).abs() <= 1., "{:?}", cells[0].bounds);
}

#[gpui_kit::test]
fn arrows_walk_the_cells(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let (mut vcx, _) = open(cx, 390., 800., 40, Rc::default());
    for _ in 0..8 {
        if focused(&mut vcx) == "a00" {
            break;
        }
        key(&mut vcx, "tab");
    }
    assert_eq!(focused(&mut vcx), "a00", "raggiungibile con Tab");
    for (k, at) in [("right", "a01"), ("down", "a02"), ("up", "a01"), ("left", "a00"), ("left", "a31"), ("right", "a00"), ("end", "a31"), ("home", "a00")] {
        key(&mut vcx, k);
        assert_eq!(focused(&mut vcx), at, "dopo {k}");
    }
    key(&mut vcx, "tab");
    assert!(!focused(&mut vcx).starts_with('a'), "una sola fermata di Tab per la pagina");
}
