//! T-05: il registro del bersaglio della tastiera (opt-in, ultimo vince, riferimento morto) e l'applicazione di un tasto
//! al campo, con testo, cursore, focus ed eventi `Change` come per la digitazione.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::input::InputEvent;
use gpui_kit::{AppContext, Context, Entity, Focusable, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Field, InputState, KeyAction, TextArea, TextareaState, apply_to_keyboard_target, has_keyboard_target, install, is_keyboard_target, presets, set_keyboard_target};

/// Due campi con opt-in, uno senza e un'area di testo con opt-in.
struct Prova {
    a: Entity<InputState>,
    b: Entity<InputState>,
    plain: Entity<InputState>,
    area: Entity<TextareaState>,
}

impl Render for Prova {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(600.))
            .h(px(400.))
            .flex()
            .flex_col()
            .child(Field::new(&self.a).math_keyboard(true))
            .child(Field::new(&self.b).math_keyboard(true))
            .child(Field::new(&self.plain))
            .child(TextArea::new(&self.area).math_keyboard(true))
    }
}

fn prova(cx: &mut TestAppContext) -> (Entity<Prova>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|window, cx| Prova {
        a: cx.new(|cx| InputState::new(window, cx)),
        b: cx.new(|cx| InputState::new(window, cx)),
        plain: cx.new(|cx| InputState::new(window, cx)),
        area: cx.new(|cx| TextareaState::new(window, cx)),
    });
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    (view, vcx)
}

fn insert(text: &str, cursor: usize) -> KeyAction {
    KeyAction::Insert { text: text.to_string().into(), cursor, structured: kosmos::math_edit::Insert::Text(text.to_string().into()) }
}

fn press(action: &KeyAction, vcx: &mut VisualTestContext) -> bool {
    let done = vcx.update(|window, cx| apply_to_keyboard_target(action, window, cx));
    vcx.run_until_parked();
    done
}

fn focus_line(state: &Entity<InputState>, vcx: &mut VisualTestContext) {
    vcx.update(|window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
    vcx.run_until_parked();
}

fn text(state: &Entity<InputState>, vcx: &mut VisualTestContext) -> (String, usize) {
    state.read_with(vcx, |s, _| (s.value().to_string(), s.selected_range().end))
}

#[gpui_kit::test]
fn no_target_until_an_opted_in_field_is_focused(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx);
    assert!(!vcx.update(|w, cx| has_keyboard_target(w, cx)));
    assert!(!press(&insert("x", 1), vcx), "senza bersaglio nessun effetto");
    let plain = view.read_with(vcx, |p, _| p.plain.clone());
    focus_line(&plain, vcx);
    assert!(!vcx.update(|w, cx| has_keyboard_target(w, cx)), "un campo senza opt-in non diventa bersaglio");
    assert!(!press(&insert("x", 1), vcx));
    assert_eq!(text(&plain, vcx).0, "");
}

#[gpui_kit::test]
fn last_opted_in_field_wins_and_plain_field_does_not_steal(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx);
    let (a, b, plain) = view.read_with(vcx, |p, _| (p.a.clone(), p.b.clone(), p.plain.clone()));
    focus_line(&a, vcx);
    assert!(press(&insert("sqrt()", 5), vcx));
    assert_eq!(text(&a, vcx), ("sqrt()".to_string(), 5));
    assert!(vcx.update(|w, cx| is_keyboard_target(&a, w, cx) && !is_keyboard_target(&b, w, cx)));
    focus_line(&b, vcx);
    assert!(vcx.update(|w, cx| is_keyboard_target(&b, w, cx) && !is_keyboard_target(&a, w, cx)));
    assert!(press(&insert("x", 1), vcx));
    assert_eq!(text(&b, vcx), ("x".to_string(), 1));
    assert_eq!(text(&a, vcx).0, "sqrt()", "il primo campo non è toccato");
    // il focus passa a un campo senza opt-in: il bersaglio resta b, e il tasto rende il focus a b
    focus_line(&plain, vcx);
    assert!(press(&insert("y", 1), vcx));
    assert_eq!(text(&b, vcx).0, "xy");
    assert_eq!(text(&plain, vcx).0, "");
    assert!(vcx.update(|w, cx| b.read(cx).focus_handle(cx).is_focused(w)), "il tasto rende il focus al bersaglio");
}

#[gpui_kit::test]
fn keys_edit_text_and_cursor_and_emit_change(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx);
    let a = view.read_with(vcx, |p, _| p.a.clone());
    let changes = Rc::new(Cell::new(0));
    let c = changes.clone();
    let _sub = vcx.update(|_, cx| cx.subscribe(&a, move |_, ev: &InputEvent, _| c.set(c.get() + matches!(ev, InputEvent::Change) as u32)));
    focus_line(&a, vcx);
    press(&insert("()/()", 1), vcx);
    assert_eq!(text(&a, vcx), ("()/()".to_string(), 1));
    press(&KeyAction::NextField, vcx);
    assert_eq!(text(&a, vcx), ("()/()".to_string(), 4));
    press(&insert("2", 1), vcx);
    press(&KeyAction::Left, vcx);
    assert_eq!(text(&a, vcx), ("()/(2)".to_string(), 4));
    press(&KeyAction::Right, vcx);
    press(&KeyAction::Backspace, vcx);
    assert_eq!(text(&a, vcx), ("()/()".to_string(), 4));
    assert!(changes.get() >= 3, "inserimenti e cancellazione passano da `Change`, come la digitazione");
    assert!(!press(&KeyAction::Close, vcx) && !press(&KeyAction::Submit, vcx), "Chiudi e Invio non toccano il testo");
}

#[gpui_kit::test]
fn dead_target_is_ignored(cx: &mut TestAppContext) {
    let (_view, vcx) = prova(cx);
    let gone = vcx.update(|window, cx| {
        let s = cx.new(|cx| InputState::new(window, cx));
        set_keyboard_target(&s, window, cx);
        s
    });
    assert!(vcx.update(|w, cx| has_keyboard_target(w, cx)));
    drop(gone);
    vcx.run_until_parked();
    assert!(!press(&insert("x", 1), vcx), "bersaglio morto: nessun effetto, nessun panic");
    assert!(!vcx.update(|w, cx| has_keyboard_target(w, cx)));
}

#[gpui_kit::test]
fn textarea_with_opt_in_is_a_target(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx);
    let area = view.read_with(vcx, |p, _| p.area.clone());
    vcx.update(|window, cx| area.update(cx, |s, cx| s.focus(window, cx)));
    vcx.run_until_parked();
    assert!(press(&insert("π", 2), vcx));
    area.read_with(vcx, |s, _| assert_eq!(s.value().to_string(), "π"));
}

#[gpui_kit::test]
fn param_inspector_text_row_with_opt_in_is_a_target(cx: &mut TestAppContext) {
    use kosmos::{ParamInspector, ParamSpec};
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| ParamInspector::new());
    let view = window.root(cx).unwrap();
    let vcx = VisualTestContext::from_window(window.into(), cx).into_mut();
    vcx.simulate_resize(size(px(400.), px(600.)));
    vcx.update(|w, cx| {
        view.update(cx, |i, cx| {
            i.math_keyboard(true, cx);
            i.add_group("G", vec![ParamSpec::text("f", "Funzione")], w, cx);
        })
    });
    vcx.run_until_parked();
    // il campo sta sotto l'intestazione del gruppo: si cerca scendendo con il clic
    for y in (10..120).step_by(6) {
        vcx.simulate_click(gpui_kit::point(px(120.), px(y as f32)), Default::default());
        vcx.run_until_parked();
        if vcx.update(|w, cx| has_keyboard_target(w, cx)) {
            break;
        }
    }
    assert!(vcx.update(|w, cx| has_keyboard_target(w, cx)), "il campo di testo del parametro con opt-in diventa bersaglio");
    assert!(press(&insert("sin()", 4), vcx));
    vcx.update(|_, cx| assert_eq!(view.read(cx).get("f", cx).map(|v| format!("{v:?}")), Some("Text(\"sin()\")".to_string())));
}
