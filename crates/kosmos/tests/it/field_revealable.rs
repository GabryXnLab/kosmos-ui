//! RQ-12: `Field::revealable` — l'occhio in coda mostra il testo, resta un tab stop e il campo si rimaschera da solo.

use gpui_kit::{AppContext, Bounds, Context, Entity, KeyDownEvent, KeyUpEvent, Keystroke, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Field, InputState, inspect, install, presets};

struct Prova {
    pwd: Entity<InputState>,
    other: Entity<InputState>,
}

impl Render for Prova {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(300.)).flex().flex_col().child(Field::new(&self.pwd).revealable()).child(Field::new(&self.other))
    }
}

fn prova(cx: &mut TestAppContext) -> (Entity<Prova>, &mut VisualTestContext) {
    prova_con(cx, presets::athena())
}

fn prova_con(cx: &mut TestAppContext, preset: kosmos::Theme) -> (Entity<Prova>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(preset, true, cx);
    });
    let mut view = None;
    // Tab attraversa i campi solo dentro un `Root`.
    let window = cx.add_window(|window, cx| {
        let (pwd, other) = (cx.new(|cx| InputState::new(window, cx).masked(true).default_value("segreto")), cx.new(|cx| InputState::new(window, cx)));
        let v = cx.new(|_| Prova { pwd, other });
        view = Some(v.clone());
        gpui_kit::base::Root::new(v, window, cx)
    });
    let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
    vcx.simulate_resize(size(px(600.), px(300.)));
    vcx.run_until_parked();
    (view.unwrap(), vcx)
}

fn masked(view: &Entity<Prova>, vcx: &mut VisualTestContext) -> bool {
    let pwd = view.read_with(vcx, |v, _| v.pwd.clone());
    pwd.read_with(vcx, |s, _| s.presentation().is_masked())
}

fn eye(vcx: &mut VisualTestContext) -> (Bounds<Pixels>, String) {
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    inspect::set_active(false);
    let n = nodes.into_iter().find(|n| n.probe.id.as_deref().is_some_and(|i| i.contains("campo-rivela"))).expect("manca l'occhio");
    (n.bounds, n.probe.label.or(n.probe.text).map(|l| l.to_string()).unwrap_or_default())
}

fn key(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    vcx.executor().advance_clock(std::time::Duration::from_millis(600));
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn focus(state: &Entity<InputState>, vcx: &mut VisualTestContext) {
    vcx.update(|w, cx| state.update(cx, |s, cx| s.focus(w, cx)));
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn click_on_the_eye_shows_the_text_and_names_the_action(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    assert!(masked(&view, vcx));
    let (b, name) = eye(vcx);
    assert_eq!(name, "Mostra il testo");
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(!masked(&view, vcx), "il clic non mostra il testo");
    assert_eq!(eye(vcx).1, "Nascondi il testo");
    let (b, _) = eye(vcx);
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(masked(&view, vcx), "il secondo clic non nasconde");
}

#[gpui_kit::test]
fn leaving_the_field_masks_again(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let (pwd, other) = view.read_with(vcx, |v, _| (v.pwd.clone(), v.other.clone()));
    focus(&pwd, vcx);
    let (b, _) = eye(vcx);
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(!masked(&view, vcx));
    // il focus è passato all'occhio: resta in chiaro
    focus(&pwd, vcx);
    assert!(!masked(&view, vcx), "con il focus nel campo non deve rimascherare");
    focus(&other, vcx);
    vcx.run_until_parked();
    assert!(masked(&view, vcx), "uscito il focus, il campo resta in chiaro");
}

#[gpui_kit::test]
fn emptying_the_value_masks_again(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let pwd = view.read_with(vcx, |v, _| v.pwd.clone());
    focus(&pwd, vcx);
    let (b, _) = eye(vcx);
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(!masked(&view, vcx));
    vcx.update(|w, cx| pwd.update(cx, |s, cx| s.set_value("", w, cx)));
    vcx.run_until_parked();
    assert!(masked(&view, vcx), "svuotato, il campo resta in chiaro");
}

#[gpui_kit::test]
fn the_eye_is_reachable_with_tab(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let pwd = view.read_with(vcx, |v, _| v.pwd.clone());
    focus(&pwd, vcx);
    key(vcx, "tab");
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let n = inspect::nodes().into_iter().find(|n| n.probe.id.as_deref().is_some_and(|i| i.contains("campo-rivela"))).unwrap();
    inspect::set_active(false);
    assert!(n.probe.focused, "Tab dal campo non arriva all'occhio");
    key(vcx, "enter");
    assert!(!masked(&view, vcx), "Tab + Invio sull'occhio non mostrano il testo");
}

fn field_node(vcx: &mut VisualTestContext) -> kosmos::inspect::Node {
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    inspect::set_active(false);
    nodes.into_iter().find(|n| n.probe.role == inspect::Role::TextInput).expect("manca il campo")
}

#[gpui_kit::test]
fn the_inspector_never_sees_a_masked_secret(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let text = field_node(vcx).probe.text.map(|t| t.to_string()).unwrap_or_default();
    assert!(!text.contains("segreto"), "il dump contiene il segreto: {text}");
    let (b, _) = eye(vcx);
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(!masked(&view, vcx));
}

#[gpui_kit::test]
fn the_eye_meets_the_minimum_target_in_every_theme(cx: &mut TestAppContext) {
    let _g = crate::serial();
    for theme in [presets::athena(), presets::riftgate_mono()] {
        let min = theme.controls.min_target;
        let (_view, vcx) = prova_con(cx, theme);
        let (b, _) = eye(vcx);
        assert!(b.size.width >= min && b.size.height >= min, "occhio {:?} sotto il bersaglio minimo {min:?}", b.size);
    }
}

#[gpui_kit::test]
fn the_field_stays_active_while_the_eye_has_focus(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let pwd = view.read_with(vcx, |v, _| v.pwd.clone());
    focus(&pwd, vcx);
    key(vcx, "tab");
    assert!(field_node(vcx).probe.focused, "col fuoco sull'occhio il campo non è attivo");
}

#[gpui_kit::test]
fn a_disabled_field_cannot_reveal_its_secret(cx: &mut TestAppContext) {
    let _g = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let mut pwd = None;
    let window = cx.add_window(|window, cx| {
        let p = cx.new(|cx| InputState::new(window, cx).masked(true).default_value("segreto"));
        pwd = Some(p.clone());
        gpui_kit::base::Root::new(cx.new(|_| Disabilitato(p)), window, cx)
    });
    let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
    vcx.simulate_resize(size(px(600.), px(300.)));
    vcx.run_until_parked();
    let (b, _) = eye(vcx);
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(pwd.unwrap().read_with(vcx, |s, _| s.presentation().is_masked()), "l'occhio di un campo disabilitato svela il segreto");
}

struct Disabilitato(Entity<InputState>);

impl Render for Disabilitato {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(300.)).child(Field::new(&self.0).revealable().disabled(true))
    }
}
