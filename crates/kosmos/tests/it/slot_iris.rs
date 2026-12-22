//! Slot di Iris: `AppShell::rail_header` sopra le sezioni, `Button::badge` che non cambia il nome accessibile.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::modules::{AppShell, Section};
use kosmos::{Button, IconName, IconTile, Tone, install, presets, tour_anchor, tour_anchor_bounds};

struct Guscio(bool);
impl Render for Guscio {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        AppShell::new("T", "a")
            .sections([Section::new("a", "A", IconName::Sun)])
            .tour_anchors()
            .rail_compact(self.0)
            .rail_header(tour_anchor("testa", div().child(IconTile::letter("host"))))
            .rail_footer(tour_anchor("piede", div().child(IconTile::letter("x").tone(Tone::Ok))))
            .content(div().child(Button::new("applica", "Applica piano").primary().badge("14")))
    }
}

fn apri(cx: &mut TestAppContext, compatta: bool) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(move |_, _| Guscio(compatta));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(1200.), px(700.)));
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    vcx
}

#[gpui_kit::test]
fn la_testa_della_rail_sta_sopra_le_sezioni_e_sotto_la_title_bar(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    for compatta in [false, true] {
        let mut vcx = apri(cx, compatta);
        let get = |vcx: &mut VisualTestContext, k: &str| -> gpui_kit::Bounds<Pixels> { vcx.read(|cx| tour_anchor_bounds(cx, k)).unwrap_or_else(|| panic!("{k}")) };
        let (cerca, testa, voce, piede) = (get(&mut vcx, AppShell::ANCHOR_SEARCH), get(&mut vcx, "testa"), get(&mut vcx, &AppShell::section_anchor("a")), get(&mut vcx, "piede"));
        assert!(testa.top() >= cerca.bottom() && testa.bottom() <= voce.top() && voce.bottom() <= piede.top(), "compatta={compatta} {testa:?} {voce:?} {piede:?}");
        assert!(testa.right() < px(400.), "{testa:?}");
    }
}

#[gpui_kit::test]
fn il_badge_non_cambia_il_nome_del_bottone(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let mut vcx = apri(cx, false);
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    let b = nodes.iter().find(|n| n.probe.id.as_deref() == Some("applica")).expect("bottone con badge");
    assert_eq!(b.probe.text.as_deref().or(b.probe.label.as_deref()), Some("Applica piano"), "{:?}", b.probe);
    assert!(b.bounds.size.width > px(100.), "{:?}", b.bounds);
    inspect::set_active(false);
}
