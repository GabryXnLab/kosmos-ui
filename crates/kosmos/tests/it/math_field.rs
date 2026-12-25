//! T-13: il campo formula GPUI. Spike d'ingresso (un carattere digitato arriva al `Doc` e il fuoco resta), eventi
//! (`Changed`, `Submit`, `Cancel`), tastiera fisica e a schermo, sagome non ammesse dalla sintassi, appunti.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::math_edit::{AutoCommand, Doc, Insert, MathField, MathFieldEvent, MathFieldState, MathSyntax, Node, Row, ShapeKind, Wrap};
use kosmos::{KeyAction, ObjectRow, apply_to_keyboard_target, install, is_keyboard_target_math, presets};

struct Syntax {
    auto: Vec<AutoCommand>,
    frac: bool,
}

impl MathSyntax for Syntax {
    fn to_text(&self, row: &Row) -> String {
        Doc::from_row(row.clone()).debug_string().replace('▮', "")
    }
    fn from_text(&self, text: &str) -> Row {
        Row(text.chars().map(Node::Char).collect())
    }
    fn auto_commands(&self) -> &[AutoCommand] {
        &self.auto
    }
    fn allows(&self, kind: &ShapeKind) -> bool {
        self.frac || !matches!(kind, ShapeKind::Frac)
    }
}

fn syntax(frac: bool) -> Rc<dyn MathSyntax> {
    Rc::new(Syntax { auto: vec![AutoCommand { word: "pi", insert: Insert::Text("π".into()) }], frac })
}

struct Prova {
    field: Entity<MathFieldState>,
    other: Entity<MathFieldState>,
}

impl Render for Prova {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(600.))
            .h(px(300.))
            .flex()
            .flex_col()
            .child(MathField::new(&self.field).math_keyboard(true))
            .child(MathField::new(&self.other).math_keyboard(true))
            .child(ObjectRow::new("riga").content(MathField::new(&self.other)))
    }
}

fn prova(frac: bool, cx: &mut TestAppContext) -> (Entity<Prova>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|window, cx| Prova {
        field: cx.new(|cx| MathFieldState::new(syntax(frac), window, cx)),
        other: cx.new(|cx| MathFieldState::new(syntax(true), window, cx)),
    });
    vcx.simulate_resize(size(px(600.), px(300.)));
    vcx.run_until_parked();
    (view, vcx)
}

fn focus(state: &Entity<MathFieldState>, vcx: &mut VisualTestContext) {
    vcx.update(|window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
    vcx.run_until_parked();
}

fn events(state: &Entity<MathFieldState>, vcx: &mut VisualTestContext) -> Rc<RefCell<Vec<MathFieldEvent>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let sub = vcx.update(|_, cx| cx.subscribe(state, move |_, ev: &MathFieldEvent, _| l.borrow_mut().push(*ev)));
    std::mem::forget(sub);
    log
}

fn shape(s: &Entity<MathFieldState>, vcx: &mut VisualTestContext) -> String {
    s.read_with(vcx, |s, _| s.doc().debug_string())
}

#[gpui_kit::test]
fn typed_character_reaches_the_doc_and_focus_stays(cx: &mut TestAppContext) {
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    focus(&f, vcx);
    vcx.simulate_input("x");
    assert_eq!(shape(&f, vcx), "x▮");
    assert!(vcx.update(|w, cx| f.read(cx).is_focused(w)), "il fuoco resta dopo la digitazione");
    vcx.simulate_input("+2");
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "x+2");
    assert!(vcx.update(|w, cx| f.read(cx).is_focused(w)));
}

#[gpui_kit::test]
fn structure_rules_run_on_typing(cx: &mut TestAppContext) {
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    focus(&f, vcx);
    vcx.simulate_input("x/2");
    assert_eq!(shape(&f, vcx), "frac(x|2▮)");
    vcx.simulate_keystrokes("tab");
    assert_eq!(shape(&f, vcx), "frac(x|2)▮", "Tab esce dalla sagoma");
    vcx.simulate_keystrokes("shift-tab");
    assert_eq!(shape(&f, vcx), "frac(x|2▮)");
    vcx.simulate_input("pi");
    assert!(f.read_with(vcx, |s, _| s.text()).contains('π'), "parola automatica della sintassi");
}

#[gpui_kit::test]
fn change_submit_and_cancel_events(cx: &mut TestAppContext) {
    let (view, vcx) = prova(true, cx);
    let (f, other) = view.read_with(vcx, |p, _| (p.field.clone(), p.other.clone()));
    let log = events(&f, vcx);
    focus(&f, vcx);
    vcx.simulate_input("a");
    vcx.simulate_keystrokes("left");
    assert_eq!(*log.borrow(), vec![MathFieldEvent::Changed], "muovere il cursore non cambia il contenuto");
    vcx.simulate_keystrokes("enter");
    vcx.simulate_keystrokes("escape");
    assert_eq!(*log.borrow(), vec![MathFieldEvent::Changed, MathFieldEvent::Submit, MathFieldEvent::Cancel]);
    focus(&other, vcx);
    assert!(vcx.update(|w, cx| other.read(cx).is_focused(w) && !f.read(cx).is_focused(w)));
}

#[gpui_kit::test]
fn undo_redo_backspace_and_set_text(cx: &mut TestAppContext) {
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    let log = events(&f, vcx);
    focus(&f, vcx);
    vcx.simulate_input("ab");
    vcx.simulate_keystrokes("backspace");
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "a");
    vcx.simulate_keystrokes("ctrl-z");
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "ab");
    vcx.simulate_keystrokes("ctrl-y");
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "a");
    let n = log.borrow().len();
    vcx.update(|_, cx| f.update(cx, |s, cx| s.set_text("xy", cx)));
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "xy");
    assert_eq!(log.borrow().len(), n, "set_text non emette Changed");
}

#[gpui_kit::test]
fn on_screen_keyboard_inserts_structure_or_falls_back_to_text(cx: &mut TestAppContext) {
    let (view, vcx) = prova(false, cx);
    let (f, other) = view.read_with(vcx, |p, _| (p.field.clone(), p.other.clone()));
    let frac = KeyAction::Insert { text: "()/()".into(), cursor: 1, structured: Insert::Shape { kind: ShapeKind::Frac, wrap: Wrap::LeftTerm } };
    focus(&f, vcx);
    assert!(vcx.update(|w, cx| is_keyboard_target_math(&f, w, cx)));
    vcx.simulate_input("x");
    assert!(vcx.update(|w, cx| apply_to_keyboard_target(&frac, w, cx)));
    let fallback = shape(&f, vcx);
    assert!(!fallback.contains("frac"), "la sintassi non ammette la frazione: testo, non sagoma ({fallback})");
    focus(&other, vcx);
    vcx.simulate_input("x");
    assert!(vcx.update(|w, cx| apply_to_keyboard_target(&frac, w, cx)));
    assert_eq!(shape(&other, vcx), "frac(x|▮)");
    assert!(vcx.update(|w, cx| is_keyboard_target_math(&other, w, cx) && !is_keyboard_target_math(&f, w, cx)));
    assert!(vcx.update(|w, cx| apply_to_keyboard_target(&KeyAction::Backspace, w, cx)));
    assert!(!vcx.update(|w, cx| apply_to_keyboard_target(&KeyAction::Submit, w, cx)));
}

#[gpui_kit::test]
fn select_all_copy_paste(cx: &mut TestAppContext) {
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    focus(&f, vcx);
    vcx.simulate_input("abc");
    vcx.simulate_keystrokes("ctrl-a ctrl-c ctrl-v");
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "abc", "incollare sulla selezione la sostituisce");
    vcx.simulate_keystrokes("right ctrl-v");
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "abcabc");
    vcx.simulate_keystrokes("ctrl-a ctrl-x");
    assert_eq!(cx_clip(vcx), Some("abcabc".to_string()));
    assert!(f.read_with(vcx, |s, _| s.is_empty()));
}

fn cx_clip(vcx: &mut VisualTestContext) -> Option<String> {
    vcx.update(|_, cx| cx.read_from_clipboard().and_then(|i| i.text()))
}

#[gpui_kit::test]
fn blur_event_when_focus_leaves(cx: &mut TestAppContext) {
    let (view, vcx) = prova(true, cx);
    let (f, other) = view.read_with(vcx, |p, _| (p.field.clone(), p.other.clone()));
    let log = events(&f, vcx);
    vcx.update(|window, _| window.activate_window());
    focus(&f, vcx);
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert!(log.borrow().is_empty(), "il fuoco in arrivo non è un Blur");
    focus(&other, vcx);
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    assert_eq!(*log.borrow(), vec![MathFieldEvent::Blur]);
}

#[gpui_kit::test]
fn placeholder_shows_while_empty_even_focused(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|window, cx| Prova {
        field: cx.new(|cx| MathFieldState::new(syntax(true), window, cx).placeholder("Scrivi un oggetto…")),
        other: cx.new(|cx| MathFieldState::new(syntax(true), window, cx)),
    });
    vcx.simulate_resize(size(px(600.), px(300.)));
    vcx.run_until_parked();
    let (f, other) = view.read_with(vcx, |p, _| (p.field.clone(), p.other.clone()));
    let shown = |s: &Entity<MathFieldState>, vcx: &mut VisualTestContext| s.read_with(vcx, |s, _| s.placeholder_shown().map(|t| t.to_string()));
    assert_eq!(shown(&f, vcx).as_deref(), Some("Scrivi un oggetto…"));
    assert_eq!(shown(&other, vcx), None, "senza segnaposto impostato non c'è nulla");
    focus(&f, vcx);
    assert_eq!(shown(&f, vcx).as_deref(), Some("Scrivi un oggetto…"), "col fuoco resta");
    vcx.simulate_input("x");
    assert_eq!(shown(&f, vcx), None, "con contenuto sparisce");
    f.update(vcx, |s, cx| s.set_text("", cx));
    assert!(shown(&f, vcx).is_some(), "svuotato torna");
}

#[gpui_kit::test]
fn testo_sostituito_durante_il_trascinamento(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, point};
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    f.update(vcx, |s, cx| s.set_text("123456789", cx));
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let m = Modifiers::default();
    vcx.simulate_mouse_down(point(px(400.), px(16.)), MouseButton::Left, m);
    f.update(vcx, |s, cx| s.set_text("1", cx));
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_mouse_move(point(px(1.), px(16.)), Some(MouseButton::Left), m);
    vcx.simulate_mouse_up(point(px(1.), px(16.)), MouseButton::Left, m);
    vcx.simulate_input("7");
    assert!(f.read_with(vcx, |s, _| s.text()).contains('7'));
    // Lo stesso accorciando il testo da tastiera con il bottone del mouse premuto.
    f.update(vcx, |s, cx| s.set_text("123456789", cx));
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_mouse_down(point(px(400.), px(16.)), MouseButton::Left, m);
    vcx.simulate_keystrokes("backspace backspace backspace");
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    vcx.simulate_mouse_move(point(px(1.), px(16.)), Some(MouseButton::Left), m);
    vcx.simulate_input("8");
    assert!(f.read_with(vcx, |s, _| s.text()).contains('8'));
}

#[gpui_kit::test]
fn la_composizione_non_cancella_testo_di_una_parola_automatica(cx: &mut TestAppContext) {
    use gpui_kit::EntityInputHandler;
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    f.update(vcx, |s, cx| s.set_text("x+", cx));
    vcx.update(|w, cx| {
        f.update(cx, |s, cx| {
            s.replace_and_mark_text_in_range(None, "pi", None, w, cx);
            s.replace_text_in_range(None, "a", w, cx);
        })
    });
    assert_eq!(f.read_with(vcx, |s, _| s.text()), "x+a");
}

#[gpui_kit::test]
fn il_rilascio_fuori_dal_campo_chiude_la_selezione(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, point};
    let (view, vcx) = prova(true, cx);
    let f = view.read_with(vcx, |p, _| p.field.clone());
    f.update(vcx, |s, cx| s.set_text("123456789", cx));
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let (m, left) = (Modifiers::default(), MouseButton::Left);
    vcx.simulate_mouse_down(point(px(400.), px(16.)), left, m);
    vcx.simulate_mouse_up(point(px(400.), px(290.)), left, m);
    // Un altro trascinamento, partito altrove, passa sul campo.
    vcx.simulate_mouse_down(point(px(400.), px(290.)), left, m);
    vcx.simulate_mouse_move(point(px(1.), px(16.)), Some(left), m);
    assert!(f.read_with(vcx, |s, _| s.doc().selection()).is_none());
}

#[gpui_kit::test]
fn un_clic_subito_dopo_set_text_non_va_in_panico(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, MouseDownEvent, PlatformInput, point};
    let (view, vcx) = prova(true, cx);
    let field = view.read_with(vcx, |v, _| v.field.clone());
    vcx.update(|w, cx| field.update(cx, |f, cx| {
        f.focus(w, cx);
        f.set_text("abcdefgh", cx);
    }));
    vcx.run_until_parked();
    // Il testo cambia e il clic arriva prima del disegno: la posizione è quella del layout di prima.
    vcx.update(|w, cx| {
        field.update(cx, |f, cx| f.set_text("a", cx));
        let down = MouseDownEvent { button: MouseButton::Left, position: point(px(300.), px(15.)), modifiers: Modifiers::default(), click_count: 1, first_mouse: false };
        w.dispatch_event(PlatformInput::MouseDown(down), cx);
    });
    field.update(vcx, |f, cx| f.type_text("z", cx));
    assert_eq!(field.read_with(vcx, |f, _| f.text()), "az");
}

/// Un tasto morto in attesa e intanto un altro gesto cambia il documento: la composizione successiva non toglie altro.
#[gpui_kit::test]
fn la_composizione_non_toglie_cio_che_e_arrivato_da_un_altro_ingresso(cx: &mut TestAppContext) {
    use gpui_kit::EntityInputHandler;
    let (view, vcx) = prova(true, cx);
    let field = view.read_with(vcx, |v, _| v.field.clone());
    let mut with = |f: &dyn Fn(&mut MathFieldState, &mut Window, &mut Context<MathFieldState>)| {
        vcx.update(|w, cx| field.update(cx, |s, cx| {
            s.set_text("ab", cx);
            s.press(&KeyAction::Right, cx);
            s.press(&KeyAction::Right, cx);
            s.replace_and_mark_text_in_range(None, "´", None, w, cx);
            f(s, w, cx);
            s.replace_text_in_range(None, "x", w, cx);
            s.text()
        }))
    };
    assert_eq!(with(&|_, _, _| {}), "abx");
    assert_eq!(with(&|s, _, cx| { s.press(&KeyAction::Backspace, cx); }), "abx", "Backspace a schermo");
    assert_eq!(with(&|s, _, cx| { s.insert(Insert::Text("√".into()), cx); }), "ab´√x", "tasto a schermo");
}

/// La composizione che ha aperto o chiuso una sagoma si toglie per intero, senza toccare ciò che c'era prima.
#[gpui_kit::test]
fn la_composizione_con_sagome_si_toglie_per_intero(cx: &mut TestAppContext) {
    use gpui_kit::EntityInputHandler;
    let (view, vcx) = prova(true, cx);
    let field = view.read_with(vcx, |v, _| v.field.clone());
    for composed in ["(a)", "x/", "a^2"] {
        let text = vcx.update(|w, cx| {
            field.update(cx, |s, cx| {
                s.set_text("y+", cx);
                s.replace_and_mark_text_in_range(None, composed, None, w, cx);
                s.replace_text_in_range(None, "z", w, cx);
                s.text()
            })
        });
        assert_eq!(text, "y+z", "{composed}");
    }
}

/// Il clic sul layout di prima non lascia il cursore oltre la fine del testo.
#[gpui_kit::test]
fn un_clic_sul_layout_vecchio_resta_dentro_il_testo(cx: &mut TestAppContext) {
    use gpui_kit::{Modifiers, MouseButton, MouseDownEvent, PlatformInput, point};
    let (view, vcx) = prova(true, cx);
    let field = view.read_with(vcx, |v, _| v.field.clone());
    field.update(vcx, |f, cx| f.set_text("abcdefgh", cx));
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let index = vcx.update(|w, cx| {
        field.update(cx, |f, cx| f.set_text("a", cx));
        let down = MouseDownEvent { button: MouseButton::Left, position: point(px(300.), px(15.)), modifiers: Modifiers::default(), click_count: 1, first_mouse: false };
        w.dispatch_event(PlatformInput::MouseDown(down), cx);
        field.read(cx).doc().cursor().index
    });
    assert!(index <= 1, "{index}");
}
