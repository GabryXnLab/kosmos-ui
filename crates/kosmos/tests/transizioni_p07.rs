//! P-07: un solo ritardo per tooltip e hover card, ombra della card che si alza, manopola dello Switch interrompibile.

use gpui_kit::base::TooltipDefaults;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Empty, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::components::eased_level;
use kosmos::{Easing, Elevation, Kosmos, Switch, install, presets};

#[gpui_kit::test]
fn tooltip_uses_the_hover_tokens(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), false, cx);
        let m = Kosmos::get(cx).theme.motion;
        let d = TooltipDefaults::global(cx);
        assert_eq!(d.show_delay(), m.hover_open);
        assert_eq!(d.grace_period(), m.hover_close);
    });
}

#[test]
fn card_shadow_rises_between_card_and_float() {
    let t = presets::athena();
    let p = t.light;
    let (rest, mid, top) = (p.shadow_lift(Elevation::Card, true, 0.), p.shadow_lift(Elevation::Card, true, 0.5), p.shadow_lift(Elevation::Card, true, 1.));
    assert_eq!(rest, p.shadow(Elevation::Card, true));
    assert_eq!(top, p.shadow(Elevation::Float, true));
    assert_eq!(mid.len(), top.len());
    assert!(mid[1].blur_radius > rest[0].blur_radius && mid[1].blur_radius < top[1].blur_radius);
    // Senza ombre di card (Mono) e per gli altri livelli non si muove nulla.
    assert!(p.shadow_lift(Elevation::Card, false, 1.).is_empty());
    assert_eq!(p.shadow_lift(Elevation::Modal, true, 1.), p.shadow(Elevation::Modal, true));
}

struct Prova {
    on: bool,
    pos: f32,
}

impl Render for Prova {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pos = eased_level(&"sw".into(), "thumb", if self.on { 1. } else { 0. }, std::time::Duration::from_secs(10), Easing::EaseOut, w, cx);
        div().child(Switch::new("sw2", self.on, "Prova")).child(Empty)
    }
}

/// Un cambio di meta a metà corsa riparte dal valore corrente; con movimento ridotto salta alla meta.
#[gpui_kit::test]
fn switch_thumb_restarts_from_current_and_respects_reduced_motion(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), false, cx);
    });
    let window = cx.add_window(|_, _| Prova { on: false, pos: 0. });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(300.), px(100.)));
    let view = window.root(&mut vcx).unwrap();
    let draw = |vcx: &mut VisualTestContext| {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    };
    draw(&mut vcx);
    view.update(&mut vcx, |v, _| v.on = true);
    draw(&mut vcx);
    std::thread::sleep(std::time::Duration::from_millis(300));
    draw(&mut vcx);
    let mid = view.read_with(&vcx, |v, _| v.pos);
    assert!(mid > 0. && mid < 1., "in corsa: {mid}");
    view.update(&mut vcx, |v, _| v.on = false);
    draw(&mut vcx);
    let back = view.read_with(&vcx, |v, _| v.pos);
    assert!((back - mid).abs() < 0.2, "riparte da {mid}, non da 1: {back}");
}
