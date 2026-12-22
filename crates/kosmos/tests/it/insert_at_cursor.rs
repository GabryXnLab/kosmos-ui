//! Spike T-01: una tastiera a schermo può inserire testo in un campo di gpui-component senza patch alla libreria?
//! Prova `insert`, template con buco, focus dopo il clic su un tasto e selezione programmatica.

use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point, Render, Styled, TestAppContext, VisualTestContext,
    Window, div, point, px, size,
};
use gpui_kit::prelude::FluentBuilder;
use kosmos::{input_insert, install, presets};

/// Un campo a una riga, uno multilinea e un «tasto» che inserisce `sqrt()` con il cursore nelle parentesi.
struct Prova {
    line: Entity<InputState>,
    multi: Entity<TextareaState>,
    /// `true`: il tasto chiede di non spostare il focus (`window.prevent_default()`).
    prevent: bool,
    /// `true`: il tasto rende il focus al campo dopo l'inserimento.
    refocus: bool,
    /// `Some`: il tasto è focalizzabile (come un `Button`), altrimenti è un div semplice.
    key_focus: Option<FocusHandle>,
}

const KEY_POS: Point<Pixels> = point(px(20.), px(20.));

impl Render for Prova {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (line, prevent, refocus) = (self.line.clone(), self.prevent, self.refocus);
        div()
            .w(px(600.))
            .h(px(400.))
            .child(
                div().id("tasto").when_some(self.key_focus.as_ref(), |d, h| d.track_focus(h)).absolute().top(px(0.)).left(px(0.)).w(px(100.)).h(px(40.)).on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if prevent {
                        window.prevent_default();
                    }
                    line.update(cx, |s, cx| {
                        input_insert(s, "sqrt()", 5, window, cx);
                    });
                })
                .on_mouse_up(MouseButton::Left, {
                    let line = self.line.clone();
                    // nel mouse down il focus del tasto arriva dopo il listener e annulla `focus()`: si rende al mouse up
                    move |_, window, cx| {
                        if refocus {
                            line.update(cx, |s, cx| s.focus(window, cx));
                        }
                    }
                }),
            )
            .child(div().absolute().top(px(100.)).left(px(0.)).w(px(300.)).child(Input::new(&self.line)))
            .child(div().absolute().top(px(200.)).left(px(0.)).w(px(300.)).h(px(100.)).child(Textarea::new(&self.multi)))
    }
}

fn prova(cx: &mut TestAppContext, prevent: bool, refocus: bool, focusable: bool) -> (Entity<Prova>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let (view, vcx) = cx.add_window_view(|window, cx| {
        let line = cx.new(|cx| InputState::new(window, cx));
        let multi = cx.new(|cx| TextareaState::new(window, cx));
        let key_focus = focusable.then(|| cx.focus_handle());
        Prova { line, multi, prevent, refocus, key_focus }
    });
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    (view, vcx)
}

fn line_text(view: &Entity<Prova>, vcx: &mut VisualTestContext) -> (String, usize) {
    let line = view.read_with(vcx, |p, _| p.line.clone());
    line.read_with(vcx, |s, _| (s.value().to_string(), s.selected_range().end))
}

#[gpui_kit::test]
fn insert_at_cursor_single_line_preserves_text_around_cursor(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, false);
    let line = view.read_with(vcx, |p, _| p.line.clone());
    vcx.update(|window, cx| {
        line.update(cx, |s, cx| {
            s.set_value("ab", window, cx);
            s.set_selected_range(1..1, cx);
            s.insert("XY", window, cx);
        });
    });
    // prima/dopo il cursore preservati, cursore alla fine dell'inserito (offset byte 3)
    assert_eq!(line_text(&view, vcx), ("aXYb".to_string(), 3));
}

#[gpui_kit::test]
fn insert_at_cursor_multiline_keeps_lines_and_cursor_after_insert(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, false);
    let multi = view.read_with(vcx, |p, _| p.multi.clone());
    vcx.update(|window, cx| {
        multi.update(cx, |s, cx| {
            s.set_value("uno\ndue", window, cx);
            s.set_cursor_position(gpui_kit::component::input::Position::new(1, 1), window, cx);
            s.insert("π", window, cx);
        });
    });
    multi.read_with(vcx, |s, _| {
        assert_eq!(s.value().to_string(), "uno\ndπue");
        let p = s.cursor_position();
        // la colonna di lsp_types::Position è in UTF-16: 'd' + 'π' = 2
        assert_eq!((p.line, p.character), (1, 2));
    });
}

#[gpui_kit::test]
fn insert_at_cursor_template_puts_cursor_in_the_hole(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, false);
    let line = view.read_with(vcx, |p, _| p.line.clone());
    vcx.update(|window, cx| {
        line.update(cx, |s, cx| {
            s.set_value("2*", window, cx);
            s.set_selected_range(2..2, cx);
            input_insert(s, "sqrt()", 5, window, cx);
        });
    });
    assert_eq!(line_text(&view, vcx), ("2*sqrt()".to_string(), 7));
    // frazione: cursore nel primo buco, poi «campo successivo» sul secondo
    vcx.update(|window, cx| {
        line.update(cx, |s, cx| {
            s.set_value("", window, cx);
            input_insert(s, "()/()", 1, window, cx);
        });
    });
    assert_eq!(line_text(&view, vcx), ("()/()".to_string(), 1));
    vcx.update(|window, cx| {
        line.update(cx, |s, cx| {
            let v = s.value().to_string();
            let from = s.selected_range().end;
            let next = v[from..].find("()").map(|i| from + i + 1).expect("un buco successivo");
            s.set_selected_range(next..next, cx);
            let _ = window;
        });
    });
    assert_eq!(line_text(&view, vcx), ("()/()".to_string(), 4));
}

#[gpui_kit::test]
fn insert_at_cursor_programmatic_selection_of_placeholder(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, false);
    let line = view.read_with(vcx, |p, _| p.line.clone());
    vcx.update(|window, cx| {
        line.update(cx, |s, cx| {
            s.set_value("", window, cx);
            input_insert(s, "sqrt(x)", 5, window, cx);
            s.set_selected_range(5..6, cx);
        });
    });
    line.read_with(vcx, |s, _| {
        assert_eq!(s.selected_range(), 5..6);
        assert_eq!(s.selected_value().to_string(), "x");
    });
    // digitare sul segnaposto selezionato lo sostituisce
    // `insert` non sostituisce la selezione, `replace` sì
    vcx.update(|window, cx| line.update(cx, |s, cx| s.replace("2", window, cx)));
    assert_eq!(line_text(&view, vcx), ("sqrt(2)".to_string(), 6));
}

fn click_key(vcx: &mut VisualTestContext) {
    vcx.simulate_mouse_down(KEY_POS, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(KEY_POS, MouseButton::Left, Default::default());
    vcx.run_until_parked();
}

fn line_focused(view: &Entity<Prova>, vcx: &mut VisualTestContext) -> bool {
    let line = view.read_with(vcx, |p, _| p.line.clone());
    vcx.update(|window, cx| {
        use gpui_kit::Focusable;
        line.read(cx).focus_handle(cx).is_focused(window)
    })
}

fn focus_line(view: &Entity<Prova>, vcx: &mut VisualTestContext) {
    let line = view.read_with(vcx, |p, _| p.line.clone());
    vcx.update(|window, cx| line.update(cx, |s, cx| s.focus(window, cx)));
    vcx.run_until_parked();
    assert!(line_focused(view, vcx), "precondizione: campo a fuoco");
}

#[gpui_kit::test]
fn insert_at_cursor_plain_div_key_never_takes_focus(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, false);
    focus_line(&view, vcx);
    click_key(vcx);
    assert_eq!(line_text(&view, vcx), ("sqrt()".to_string(), 5));
    assert!(line_focused(&view, vcx), "un div senza track_focus non sposta il focus: basta per un tasto fatto di div");
}

#[gpui_kit::test]
fn insert_at_cursor_focusable_key_steals_focus_by_default(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, true);
    focus_line(&view, vcx);
    click_key(vcx);
    assert_eq!(line_text(&view, vcx).0, "sqrt()", "l'inserimento avviene comunque");
    assert!(!line_focused(&view, vcx), "un tasto focalizzabile (es. Button) prende il focus al mouse down");
}

#[gpui_kit::test]
fn insert_at_cursor_focusable_key_prevent_default_keeps_focus(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, true, false, true);
    focus_line(&view, vcx);
    click_key(vcx);
    assert_eq!(line_text(&view, vcx), ("sqrt()".to_string(), 5));
    assert!(line_focused(&view, vcx), "window.prevent_default() nel mouse down lascia il focus al campo");
}

#[gpui_kit::test]
fn insert_at_cursor_focusable_key_refocus_restores_focus(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, true, true);
    focus_line(&view, vcx);
    click_key(vcx);
    assert_eq!(line_text(&view, vcx), ("sqrt()".to_string(), 5));
    assert!(line_focused(&view, vcx), "focus() al mouse up rende il focus (non nel mouse down)");
}

#[gpui_kit::test]
fn un_campo_che_rifiuta_il_testo_resta_com_era(cx: &mut TestAppContext) {
    let (view, vcx) = prova(cx, false, false, false);
    let line = vcx.update(|window, cx| cx.new(|cx| InputState::new(window, cx).validate(|t, _| t.len() <= 2)));
    vcx.update(|window, cx| {
        line.update(cx, |s, cx| {
            input_insert(s, "sqrt()", 5, window, cx);
            assert_eq!((s.value().as_ref(), s.selected_range().end), ("", 0));
        })
    });
    let _ = view;
}
