//! L'hover finisce col dito: il puntatore resta dove si è toccato e l'elemento non deve restare acceso.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Context, ElementId, InputEvent, IntoElement, Modifiers, Point, Render, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext, Window, div, point, px, size};
use kosmos::{Card, CheckList, CheckRow, Split, hover_level, install, presets};

struct Vista(Rc<Cell<f32>>);

impl Render for Vista {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (livello, su) = hover_level(&ElementId::from("sotto"), window, cx);
        self.0.set(livello);
        div().id("sotto").size_full().on_hover(su)
    }
}

fn ridisegna(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
}

/// La [`Vista`] in una finestra appena disegnata, senza nessun input, e il livello che ha letto.
fn apri(cx: &mut TestAppContext) -> (VisualTestContext, Rc<Cell<f32>>) {
    let mut tema = presets::respiro();
    // Senza durata il livello è subito quello d'arrivo: la prova non guarda l'orologio.
    tema.motion.fast = Duration::ZERO;
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(tema, false, cx);
    });
    let livello = Rc::new(Cell::new(0.));
    let l = livello.clone();
    let finestra = cx.add_window(move |_, _| Vista(l));
    let mut vcx = VisualTestContext::from_window(finestra.into(), cx);
    vcx.simulate_resize(size(px(200.), px(200.)));
    ridisegna(&mut vcx);
    (vcx, livello)
}

#[gpui_kit::test]
fn senza_input_il_puntatore_non_e_nell_angolo(cx: &mut TestAppContext) {
    // GPUI dà il puntatore in (0,0) finché non si muove, e la vista copre quell'angolo.
    let (mut vcx, livello) = apri(cx);
    assert_eq!(livello.get(), 0., "nessun input, nessun hover");
    vcx.simulate_mouse_move(point(px(100.), px(100.)), None, Modifiers::default());
    ridisegna(&mut vcx);
    assert_eq!(livello.get(), 1., "col mouse l'hover c'è");
}

#[gpui_kit::test]
fn col_dito_l_hover_va_a_zero(cx: &mut TestAppContext) {
    let (mut vcx, livello) = apri(cx);
    vcx.simulate_mouse_move(point(px(100.), px(100.)), None, Modifiers::default());
    ridisegna(&mut vcx);
    assert_eq!(livello.get(), 1., "col mouse l'hover c'è");
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        vcx.update(|w, cx| {
            let e = TouchEvent { id: TouchId(1), phase, position: point(px(100.), px(100.)), predicted_position: None, force: None };
            w.dispatch_event(e.to_platform_input(), cx);
        });
        vcx.run_until_parked();
    }
    ridisegna(&mut vcx);
    assert_eq!(livello.get(), 0., "col dito si spegne");
}

struct GruppiHover;

impl Render for GruppiHover {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(Card::new().id("c").footer_swap(div().child("riposo"), div().child("sopra")))
            .child(CheckList::new("cl", "Tutti").row(CheckRow::new("Riga", false).menu(|m, _, _| m)))
            .child(Split::horizontal("sp").first(div().size_full()).second(div().size_full()))
    }
}

#[gpui_kit::test]
fn componenti_con_group_hover_seguono_lo_stato_puntatore(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), false, cx);
    });
    let finestra = cx.add_window(|_, _| GruppiHover);
    let mut vcx = VisualTestContext::from_window(finestra.into(), cx);
    vcx.simulate_resize(size(px(400.), px(300.)));
    ridisegna(&mut vcx);
    vcx.update(|w, _| {
        assert_eq!(w.mouse_position(), Point::default());
        assert!(!w.last_input_was_touch());
    });
    vcx.simulate_mouse_move(point(px(100.), px(100.)), None, Modifiers::default());
    ridisegna(&mut vcx);
    vcx.update(|w, _| {
        assert_ne!(w.mouse_position(), Point::default());
        assert!(!w.last_input_was_touch());
    });
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        vcx.update(|w, cx| {
            let e = TouchEvent { id: TouchId(1), phase, position: point(px(100.), px(100.)), predicted_position: None, force: None };
            w.dispatch_event(e.to_platform_input(), cx);
        });
        vcx.run_until_parked();
    }
    ridisegna(&mut vcx);
    vcx.update(|w, _| assert!(w.last_input_was_touch()));
}

/// Ogni `.group_hover(` in `crates/kosmos/src/` passa da `hover_off`: nessuno accende elementi in `(0,0)` o dopo un tocco.
#[test]
fn tutti_i_group_hover_sono_protetti_da_hover_off() {
    use std::fs;
    use std::path::Path;

    fn cerca(dir: &Path, bad: &mut Vec<String>) {
        for e in fs::read_dir(dir).expect("cartella leggibile") {
            let p = e.expect("voce").path();
            if p.is_dir() {
                cerca(&p, bad);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = fs::read_to_string(&p).expect("sorgente leggibile");
                for (n, line) in text.lines().enumerate() {
                    if line.contains(".group_hover(") && !line.contains("!no_hover") {
                        bad.push(format!("{}:{}", p.display(), n + 1));
                    }
                }
            }
        }
    }

    let mut bad = Vec::new();
    cerca(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bad);
    assert!(bad.is_empty(), "group_hover non protetti da `!no_hover`:\n{}", bad.join("\n"));
}
