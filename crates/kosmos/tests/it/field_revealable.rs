//! RQ-12: `Field::revealable` — l'occhio in coda mostra il testo, resta un tab stop e il campo si rimaschera da solo.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{AppContext, Bounds, Context, Element, Entity, KeyDownEvent, KeyUpEvent, Keystroke, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext, VisualTestContext, Window, canvas, div, px, size};
use kosmos::{Field, InputState, TextPurpose, inspect, install, presets};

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
fn the_inspector_never_sees_a_secret_masked_or_revealed(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let pwd = view.read_with(vcx, |v, _| v.pwd.clone());
    focus(&pwd, vcx);
    // Né il valore né la sua lunghezza.
    assert_eq!(field_node(vcx).probe.text, None, "mascherato, il dump dice qualcosa del segreto");
    let (b, _) = eye(vcx);
    vcx.simulate_click(b.center(), Default::default());
    vcx.run_until_parked();
    assert!(!masked(&view, vcx));
    let node = field_node(vcx);
    assert!(!masked(&view, vcx), "il campo si è rimascherato: la prova non vede il caso mostrato");
    assert_eq!(node.probe.text, None, "mostrato, il dump contiene il segreto");
    assert!(node.probe.focused && node.probe.interactive, "ruolo e stato restano");
}

#[gpui_kit::test]
fn a_declared_password_shown_by_the_app_stays_out_of_the_inspector(cx: &mut TestAppContext) {
    let _g = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    for (purpose, expected) in [(TextPurpose::Password, None), (TextPurpose::Pin, None), (TextPurpose::Text, Some("segreto"))] {
        let window = cx.add_window(|window, cx| {
            let state = cx.new(|cx| InputState::new(window, cx).default_value("segreto"));
            gpui_kit::base::Root::new(cx.new(|_| Dichiarato(state, purpose)), window, cx)
        });
        let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
        vcx.simulate_resize(size(px(600.), px(300.)));
        vcx.run_until_parked();
        assert_eq!(field_node(vcx).probe.text.as_deref(), expected, "{purpose:?}");
    }
}

struct Dichiarato(Entity<InputState>, TextPurpose);

impl Render for Dichiarato {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).h(px(300.)).child(Field::new(&self.0).purpose(self.1))
    }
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

type Nodo = Option<(Option<gpui_kit::Role>, Option<String>)>;

/// Un campo e ciò che ne arriva ad AccessKit: `(ruolo, valore)` del nodo di testo, letti dopo che `Field` si è disegnato.
struct Annunciato {
    state: Entity<InputState>,
    revealable: bool,
    seen: Rc<RefCell<Nodo>>,
}

impl Render for Annunciato {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (state, seen) = (self.state.clone(), self.seen.clone());
        let field = Field::new(&self.state);
        div().w(px(600.)).h(px(300.)).child(if self.revealable { field.revealable() } else { field }).child(canvas(
            move |_, window, cx| {
                state.update(cx, |s, cx| {
                    let text = s.render(window, cx).into_element();
                    let mut node = gpui_kit::accesskit::Node::new(gpui_kit::Role::Unknown);
                    text.write_a11y_info(&mut node);
                    *seen.borrow_mut() = Some((text.a11y_role(), node.value().map(str::to_owned)));
                });
            },
            |_, _, _, _| {},
        ))
    }
}

#[gpui_kit::test]
fn a_screen_reader_never_gets_the_value_of_a_secret(cx: &mut TestAppContext) {
    let _g = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    // Smascherati entrambi. Il campo comune è il controllo: se il suo valore non arriva, la prova non vede nulla.
    for (revealable, role, value) in [(false, gpui_kit::Role::TextInput, Some("segreto")), (true, gpui_kit::Role::PasswordInput, None)] {
        let seen = Rc::new(RefCell::new(None));
        let mut field = None;
        let window = cx.add_window(|window, cx| {
            let state = cx.new(|cx| InputState::new(window, cx).default_value("segreto"));
            field = Some(state.clone());
            gpui_kit::base::Root::new(cx.new(|_| Annunciato { state, revealable, seen: seen.clone() }), window, cx)
        });
        let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
        vcx.simulate_resize(size(px(600.), px(300.)));
        let state = field.unwrap();
        focus(&state, vcx);
        vcx.update(|w, cx| state.update(cx, |s, cx| s.set_masked(false, w, cx)));
        vcx.run_until_parked();
        assert!(!state.read_with(vcx, |s, _| s.presentation().is_masked()), "il campo si è rimascherato: la prova non vede il caso mostrato");
        assert_eq!(*seen.borrow(), Some((Some(role), value.map(str::to_owned))));
    }
}

#[gpui_kit::test]
fn wiping_a_field_leaves_nothing_to_undo(cx: &mut TestAppContext) {
    let _g = crate::serial();
    let (view, vcx) = prova(cx);
    let pwd = view.read_with(vcx, |v, _| v.pwd.clone());
    vcx.update(|w, cx| pwd.update(cx, |s, cx| s.replace_all("segreto nuovo", w, cx)));
    vcx.update(|w, cx| kosmos::wipe_input(&pwd, w, cx));
    assert_eq!(pwd.read_with(vcx, |s, _| s.value()), "");
    focus(&pwd, vcx);
    let undo = if cfg!(target_os = "macos") { "cmd-z" } else { "ctrl-z" };
    key(vcx, undo);
    assert_eq!(pwd.read_with(vcx, |s, _| s.value()), "", "annullando torna il segreto");
}
