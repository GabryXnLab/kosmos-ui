//! `AppShell::side_dock`: colonna a destra con la larghezza salvata, trascinabile entro i limiti, assente se chiusa.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::{Styled, Bounds, Context, IntoElement, Modifiers, MouseButton, Pixels, Render, TestAppContext, VisualTestContext, Window, div, point, px, size};
use kosmos::modules::{AppShell, Section, SideDock};
use kosmos::{IconName, install, presets, tour_anchor, tour_anchor_bounds};

struct Guscio {
    open: bool,
    saved: Rc<Cell<f32>>,
}

impl Render for Guscio {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let saved = self.saved.clone();
        AppShell::new("T", "a")
            .sections([Section::new("a", "A", IconName::Sun)])
            .content(div())
            .side_dock(SideDock::new("test-dock").open(self.open).width(344.).on_resize(move |w, _, _| saved.set(w)).content(tour_anchor("dock-content", div().size_full())))
    }
}

fn apri(cx: &mut TestAppContext, open: bool) -> (VisualTestContext, Rc<Cell<f32>>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let saved = Rc::new(Cell::new(0.));
    let s = saved.clone();
    let window = cx.add_window(move |_, _| Guscio { open, saved: s });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1200.), px(700.)));
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    (vcx, saved)
}

fn contenuto(vcx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    vcx.read(|cx| tour_anchor_bounds(cx, "dock-content"))
}

#[gpui_kit::test]
fn il_dock_sta_a_destra_con_la_larghezza_data(cx: &mut TestAppContext) {
    let (mut vcx, _) = apri(cx, true);
    let b = contenuto(&mut vcx).expect("contenuto del dock");
    assert_eq!(b.right(), px(1200.), "{b:?}");
    assert!(b.size.width > px(300.) && b.size.width <= px(344.), "{b:?}");
}

#[gpui_kit::test]
fn chiuso_non_disegna_nulla(cx: &mut TestAppContext) {
    let (mut vcx, _) = apri(cx, false);
    assert!(contenuto(&mut vcx).is_none());
}

#[gpui_kit::test]
fn trascinare_la_maniglia_cambia_la_larghezza_e_la_salva_al_rilascio(cx: &mut TestAppContext) {
    let (mut vcx, saved) = apri(cx, true);
    let prima = contenuto(&mut vcx).expect("contenuto").size.width;
    let x = 1200. - 344. + 3.;
    let y = px(300.);
    vcx.simulate_mouse_down(point(px(x), y), MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_move(point(px(x - 40.), y), MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_move(point(px(x - 100.), y), MouseButton::Left, Modifiers::default());
    vcx.simulate_mouse_up(point(px(x - 100.), y), MouseButton::Left, Modifiers::default());
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    let dopo = contenuto(&mut vcx).expect("contenuto").size.width;
    assert!(dopo > prima + px(80.), "{prima:?} -> {dopo:?}");
    assert!(saved.get() > 430. && saved.get() <= 450., "salvata {}", saved.get());
}
