//! `AppShell::tour_anchors`: ricerca, cronologia e voci di navigazione registrano i limiti veri (rail e dock).
use gpui_kit::{Bounds, Context, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::modules::{AppShell, Section};
use kosmos::{IconName, install, presets, tour_anchor_bounds};

struct Guscio(bool);
impl Render for Guscio {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let shell = AppShell::new("T", "a")
            .sections([Section::new("a", "A", IconName::Sun), Section::new("b", "B", IconName::Sun).separated()])
            .navigation(false, false)
            .content(div());
        if self.0 { shell.tour_anchors() } else { shell }
    }
}

fn apri(cx: &mut TestAppContext, ancore: bool, larghezza: f32) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(move |_, _| Guscio(ancore));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(larghezza), px(700.)));
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    vcx
}

fn ancora(vcx: &mut VisualTestContext, key: &str) -> Option<Bounds<Pixels>> {
    vcx.read(|cx| tour_anchor_bounds(cx, key))
}

#[gpui_kit::test]
fn la_rail_registra_ricerca_cronologia_e_una_voce_per_sezione(cx: &mut TestAppContext) {
    let mut vcx = apri(cx, true, 1200.);
    let cerca = ancora(&mut vcx, AppShell::ANCHOR_SEARCH).expect("ricerca");
    let storia = ancora(&mut vcx, AppShell::ANCHOR_HISTORY).expect("cronologia");
    let a = ancora(&mut vcx, &AppShell::section_anchor("a")).expect("voce a");
    let b = ancora(&mut vcx, &AppShell::section_anchor("b")).expect("voce b");
    // Title bar: cronologia a sinistra della ricerca, sulla stessa fascia; rail: voci in colonna a sinistra, sotto.
    assert!(storia.right() <= cerca.left(), "{storia:?} {cerca:?}");
    assert!(a.top() >= cerca.bottom() && b.top() >= a.bottom(), "{a:?} {b:?}");
    assert!(a.left() == b.left() && a.right() < px(400.), "{a:?}");
    assert!(a.size.width > px(40.) && a.size.height > px(20.) && cerca.size.width > px(100.));
}

#[gpui_kit::test]
fn il_dock_registra_le_voci_in_riga(cx: &mut TestAppContext) {
    let mut vcx = apri(cx, true, 600.);
    let a = ancora(&mut vcx, &AppShell::section_anchor("a")).expect("voce a");
    let b = ancora(&mut vcx, &AppShell::section_anchor("b")).expect("voce b");
    assert!(a.top() == b.top() && a.right() <= b.left() && a.top() > px(500.), "{a:?} {b:?}");
    // Finestra stretta: i bottoni di cronologia restano visibili, a sinistra della ricerca, e tutto sta nella finestra.
    let cerca = ancora(&mut vcx, AppShell::ANCHOR_SEARCH).expect("ricerca");
    let storia = ancora(&mut vcx, AppShell::ANCHOR_HISTORY).expect("cronologia");
    assert!(storia.left() > px(0.) && storia.right() <= cerca.left() && cerca.right() <= px(600.), "{storia:?} {cerca:?}");
    assert!(cerca.size.width >= px(100.), "{cerca:?}");
}

#[gpui_kit::test]
fn senza_tour_anchors_il_guscio_non_registra_niente(cx: &mut TestAppContext) {
    let mut vcx = apri(cx, false, 1200.);
    assert!(ancora(&mut vcx, AppShell::ANCHOR_SEARCH).is_none());
    assert!(ancora(&mut vcx, &AppShell::section_anchor("a")).is_none());
}
