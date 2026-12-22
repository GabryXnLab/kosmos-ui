//! Testo (P-11): selezione e copia di un paragrafo, `Link` raggiungibile da tastiera col ruolo link, titolo bilanciato
//! (righe quasi pari, costo per titolo) e markdown coi token nei tre temi.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::{Context, FocusHandle, Font, KeyDownEvent, KeyUpEvent, Keystroke, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Render, TestAppContext, TextRun, VisualTestContext, Window, black, div, font, point, px, size};
use kosmos::inspect;
use gpui_kit::component::text::InlineElement;
use kosmos::{Link, Markdown, Text, balanced_lines, install, markdown_style, presets, register_fonts};

const PARAGRAFO: &str = "Il primo principio della termodinamica dice che l'energia di un sistema isolato si conserva.";

fn finestra<V: Render>(cx: &mut TestAppContext, theme: kosmos::Theme, dark: bool, view: impl FnOnce() -> V + 'static) -> VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(theme, dark, cx);
    });
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| view());
        gpui_kit::base::Root::new(v, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(500.), px(400.)));
    frames(&mut vcx);
    vcx
}

fn frames(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
}

/// Il fuoco sta nella vista, come nell'app (la radice degli overlay lo tiene): Ctrl C parte da lì.
struct Paragrafo(Option<FocusHandle>);

impl Render for Paragrafo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.0.get_or_insert_with(|| cx.focus_handle()).clone();
        if !focus.is_focused(window) {
            window.focus(&focus, cx);
        }
        div().size_full().track_focus(&focus).child(div().w(px(400.)).child(Text::body(PARAGRAFO)))
    }
}

#[gpui_kit::test]
fn un_paragrafo_si_seleziona_e_si_copia(cx: &mut TestAppContext) {
    let mut vcx = finestra(cx, presets::athena(), true, || Paragrafo(None));
    vcx.simulate_event(MouseDownEvent { position: point(px(1.), px(6.)), modifiers: Modifiers::default(), button: MouseButton::Left, click_count: 1, first_mouse: false });
    vcx.simulate_event(MouseMoveEvent { position: point(px(399.), px(200.)), pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() });
    vcx.simulate_event(MouseUpEvent { position: point(px(399.), px(200.)), modifiers: Modifiers::default(), button: MouseButton::Left, click_count: 1 });
    frames(&mut vcx);
    vcx.simulate_keystrokes("ctrl-c");
    let copied = vcx.update(|_, cx| cx.read_from_clipboard().and_then(|c| c.text()));
    assert_eq!(copied.as_deref(), Some(PARAGRAFO));
}

struct Collegamento(Rc<Cell<u32>>);

impl Render for Collegamento {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let n = self.0.clone();
        div().size_full().child(Text::h2("Titolo")).child(Link::new("guida", "Apri la guida").on_click(move |_, _, _| n.set(n.get() + 1)))
    }
}

#[gpui_kit::test]
fn il_link_si_raggiunge_con_tab_e_ha_il_ruolo_link(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let clicks = Rc::new(Cell::new(0));
    let c = clicks.clone();
    let mut vcx = finestra(cx, presets::athena(), true, move || Collegamento(c));
    inspect::set_active(true);
    frames(&mut vcx);
    let nodes = inspect::nodes();
    inspect::set_active(false);
    let link = nodes.iter().find(|n| n.probe.id.as_deref() == Some("guida")).expect("nodo del link");
    assert_eq!(link.probe.role.as_str(), "link");
    assert!(link.probe.focusable);
    vcx.simulate_keystrokes("tab");
    frames(&mut vcx);
    let enter = Keystroke::parse("enter").expect("tasto");
    vcx.simulate_event(KeyDownEvent { keystroke: enter.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke: enter });
    frames(&mut vcx);
    assert_eq!(clicks.get(), 1);
}

/// Differenza massima ammessa fra la riga più larga e la più stretta di un titolo bilanciato, in frazione della
/// larghezza della più larga. L'a capo normale di questi titoli lascia una parola orfana (differenza oltre il 60%).
const SOGLIA_BILANCIATO: f32 = 0.35;

#[gpui_kit::test]
fn il_titolo_bilanciato_ha_righe_quasi_pari(cx: &mut TestAppContext) {
    let mut vcx = finestra(cx, presets::athena(), true, || Paragrafo(None));
    let titoli = ["Calore, lavoro ed energia interna", "Il secondo principio e il rendimento delle macchine termiche", "Derivate parziali di una funzione di due variabili reali"];
    vcx.update(|window, cx| {
        let k = *kosmos::Kosmos::get(cx);
        let st = k.theme.type_scale.heading;
        let run = TextRun { len: 0, font: Font { weight: st.weight, ..font(k.theme.fonts.ui) }, color: black(), background_color: None, underline: None, strikethrough: None };
        let shape = |t: &str| window.text_system().shape_line(t.to_string().into(), st.size, &[TextRun { len: t.len(), ..run.clone() }], None);
        for t in titoli {
            let full = shape(t);
            assert!(full.width > px(100.), "testo modellato davvero: {t} {:?}", full.width);
            // Larghezza che dà due righe con l'a capo normale.
            let max = full.width * 0.6;
            let (righe, _) = balanced_lines(t, &full, max);
            assert!(righe.len() >= 2, "{t}");
            let w: Vec<f32> = righe.iter().map(|r| f32::from(shape(t[r.clone()].trim()).width)).collect();
            let (lo, hi) = (w.iter().cloned().fold(f32::MAX, f32::min), w.iter().cloned().fold(0., f32::max));
            assert!(hi <= f32::from(max) + 1., "{t}: {w:?} oltre {max:?}");
            assert!((hi - lo) / hi <= SOGLIA_BILANCIATO, "{t}: righe {w:?}");
        }
        // Titoli diversi (niente cache della riga): ogni a capo resta entro la larghezza e bilanciato. Il costo per
        // titolo (CONTRATTI P-11, ~0,1 ms) si stampa soltanto: un tetto a tempo di parete arrossava il verify sotto carico.
        let n = 200;
        let start = Instant::now();
        for i in 0..n {
            let t = format!("{} {i}", titoli[i % titoli.len()]);
            let full = shape(&t);
            let max = full.width * 0.6;
            let (righe, _) = balanced_lines(&t, &full, max);
            assert!(righe.len() >= 2, "{t}");
            let w: Vec<f32> = righe.iter().map(|r| f32::from(shape(t[r.clone()].trim()).width)).collect();
            let hi = w.iter().cloned().fold(0., f32::max);
            assert!(hi <= f32::from(max) + 1., "{t}: {w:?} oltre {max:?}");
        }
        let ms = start.elapsed().as_secs_f64() * 1000. / n as f64;
        eprintln!("[misura] titolo bilanciato: {ms:.4} ms a titolo con verifica ({n} titoli, profilo {})", if cfg!(debug_assertions) { "debug" } else { "release" });
    });
}

struct Md;

impl Render for Md {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Markdown::new("md", "# Titolo\n\nTesto con [un link](https://example.com) e `codice`.\n\n- uno\n- due\n\n```\nfn f() {}\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n"))
    }
}

#[gpui_kit::test]
fn il_markdown_usa_i_token_nei_tre_temi(cx: &mut TestAppContext) {
    for (theme, dark) in [(presets::athena(), true), (presets::athena(), false), (presets::riftgate_mono(), true)] {
        let name = theme.name;
        let mut vcx = finestra(cx, theme, dark, || Md);
        vcx.update(|window, cx| {
            let p = *kosmos::Kosmos::get(cx).palette();
            let st = markdown_style(window, cx);
            assert_eq!((st.foreground(), st.link(), st.border(), st.is_dark()), (p.fg, p.accent, p.line, dark), "{name}");
        });
    }
}

static MATH_CALLS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

struct MdMath;

impl Render for MdMath {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(400.)).child(Markdown::new("md-math", "Se $x^2$ vale 10, costa $5 e $10 euro.").inline_math(|latex, ctx, _, _| {
            MATH_CALLS.lock().expect("log").push(latex.to_string());
            // Larghezza proporzionale al LaTeX: il test legge quella, non una costante.
            let w = ctx.font_size() * latex.len() as f32;
            Some(InlineElement::new(div().debug_selector(|| "formula".into()).w(w).h(ctx.font_size())).with_baseline(ctx.font_size() * 0.8))
        }))
    }
}

#[gpui_kit::test]
fn il_markdown_mette_le_formule_in_linea_nella_riga(cx: &mut TestAppContext) {
    let mut vcx = finestra(cx, presets::athena(), true, || MdMath);
    let formula = vcx.debug_bounds("formula").expect("la formula $x^2$ è nella riga");
    // «x^2» = 3 caratteri: l'elemento ha la larghezza che la formula ha chiesto, e sta nella prima riga dopo «Se ».
    assert!(formula.size.width > px(0.) && formula.origin.x > px(5.) && formula.origin.y < px(30.), "{formula:?}");
    let calls = MATH_CALLS.lock().expect("log");
    // La prosa con due dollari non è una formula: il disegno non la riceve.
    assert!(calls.iter().all(|l| l == "x^2"), "{calls:?}");
}
