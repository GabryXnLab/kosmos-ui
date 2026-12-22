//! P-20: lo slider è nel nucleo (Tab lo raggiunge, le frecce lo muovono, l'ispettore lo vede a fuoco col nome e il
//! valore); ogni suggerimento prende il ritardo dai token. Che la pressione cambi i pixel lo prova `scripts/pressione.py`
//! sulle catture della pagina «Stati» (qui non si disegna). Un solo test gpui: l'ispettore è globale al processo.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{Button, ControlledSlider, install, presets};

struct Vista {
    valore: Rc<Cell<f32>>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let v = self.valore.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.))
            .gap(px(8.))
            .child(Button::new("prima", "Prima"))
            .child(ControlledSlider::new("vol", self.valore.get()).step(0.1).label("Volume").on_change(move |x, _, _| v.set(x)))
    }
}

fn draw(vcx: &mut VisualTestContext) {
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
}

fn key(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    draw(vcx);
}

#[gpui_kit::test]
fn lo_slider_e_una_fermata_di_tab_e_si_muove_con_le_frecce(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let valore = Rc::new(Cell::new(0.5));
    let v = valore.clone();
    let window = cx.add_window(move |window, cx| {
        let vista = cx.new(|_| Vista { valore: v });
        gpui_kit::base::Root::new(vista, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(500.), px(300.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    let slider = |vcx: &mut VisualTestContext| {
        draw(vcx);
        inspect::nodes().into_iter().find(|n| n.probe.role == Role::Slider).expect("nodo dello slider")
    };
    let n = slider(&mut vcx);
    assert_eq!(n.probe.label.as_deref(), Some("Volume"));
    assert_eq!(n.probe.text.as_deref(), Some("0.50"));
    assert!(n.probe.interactive && n.probe.focusable);
    for _ in 0..4 {
        if slider(&mut vcx).probe.focused {
            break;
        }
        key(&mut vcx, "tab");
    }
    assert!(slider(&mut vcx).probe.focused, "Tab non raggiunge lo slider");
    key(&mut vcx, "right");
    assert!((valore.get() - 0.6).abs() < 1e-4, "la freccia sposta di un passo: {}", valore.get());
    inspect::set_active(false);
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("src leggibile") {
        let p = e.expect("voce di cartella").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// File in cui P-12 riscrive il codice in parallelo: il ritardo vi si porta alla chiusura di P-12.
const DELAY_PENDING: [&str; 2] = ["components/tree/render.rs", "components/object_list/row.rs"];

/// Il `.tooltip(..)` di GPUI ha 500 ms fissi: ogni suggerimento della libreria li sostituisce con `Motion::hover_open`,
/// lo stesso ritardo della `HoverCard` (`TooltipDefaults` vale solo per i suggerimenti di gpui-base).
#[test]
fn ogni_suggerimento_ha_il_ritardo_dei_token() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut bad = Vec::new();
    for f in files {
        let rel = f.strip_prefix(&src).expect("sotto src").to_string_lossy().replace('\\', "/");
        if DELAY_PENDING.contains(&rel.as_str()) {
            continue;
        }
        let text = fs::read_to_string(&f).expect("sorgente leggibile");
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            if line.contains("// componente") {
                continue;
            }
            if code.contains(".tooltip(") && !code.contains("self.tooltip(") && !code.contains("tooltip_show_delay(") {
                bad.push(format!("{rel}:{}", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "`.tooltip(..)` senza `.tooltip_show_delay(motion.hover_open)`:\n{}", bad.join("\n"));
}
