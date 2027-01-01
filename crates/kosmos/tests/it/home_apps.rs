//! Icona di app: misure per le tre classi di larghezza, distintivo, nome accessibile, clic e tastiera.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Node, Role};
use kosmos::touch::AppIcon;
use kosmos::{install, presets};

/// Un percorso che non esiste: la geometria non dipende dal disegno.
const ART: &str = "tests/fixtures/nessuna-icona.png";

pub(crate) fn art() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(ART)
}

/// La colonna della griglia che contiene le icone: l'icona la riempie in larghezza.
const COLUMN: f32 = 110.;

struct Icons(Rc<Cell<usize>>);

impl Render for Icons {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.0.clone();
        div()
            .w(px(COLUMN))
            .h_full()
            .flex()
            .flex_col()
            .items_start()
            .child(AppIcon::new("posta", "A", art()).badge(3).on_click(move |_, _, _| clicks.set(clicks.get() + 1)))
            .child(AppIcon::new("note", "B", art()))
            .child(AppIcon::new("chat", "C", art()).badge(250).spoken("C, molte non lette"))
            .child(AppIcon::new("dock", "D", art()).docked())
    }
}

fn open(cx: &mut TestAppContext, width: f32, clicks: Rc<Cell<usize>>) -> (VisualTestContext, Vec<Node>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|_| Icons(clicks)), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(width), px(800.)));
    inspect::set_active(true);
    // Il disegno dell'icona arriva dopo il primo fotogramma e ne chiede un altro: si registra solo l'ultimo.
    for _ in 0..2 {
        inspect::clear();
        vcx.update(|w, _| w.refresh());
        vcx.run_until_parked();
    }
    let nodes = inspect::nodes();
    inspect::set_active(false);
    (vcx, nodes)
}

fn named<'a>(nodes: &'a [Node], text: &str) -> &'a Node {
    nodes.iter().find(|n| n.probe.text.as_deref() == Some(text)).unwrap_or_else(|| panic!("manca «{text}»: {nodes:?}"))
}

fn check(cx: &mut TestAppContext, width: f32, icon: f32, gap: f32, line: f32, dock: f32) {
    let _serial = crate::serial();
    let (_, nodes) = open(cx, width, Rc::default());
    let close = |a: gpui_kit::Pixels, b: f32| (f32::from(a) - b).abs() <= 1.;
    let cell = &named(&nodes, "B").bounds.size;
    assert!(close(cell.width, COLUMN) && close(cell.height, 4. + icon + gap + line), "{width}: {cell:?}");
    let docked = &named(&nodes, "D").bounds.size;
    assert!(close(docked.width, dock) && close(docked.height, dock), "{width}: {docked:?}");
}

#[gpui_kit::test]
fn narrow_measures(cx: &mut TestAppContext) {
    check(cx, 390., 56., 6., 17., 52.);
}

#[gpui_kit::test]
fn medium_measures(cx: &mut TestAppContext) {
    check(cx, 800., 84., 9., 20., 64.);
}

#[gpui_kit::test]
fn wide_measures(cx: &mut TestAppContext) {
    check(cx, 1280., 74., 6., 20., 60.);
}

#[gpui_kit::test]
fn badge_name_focus_and_click(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let clicks = Rc::new(Cell::new(0));
    let (mut vcx, nodes) = open(cx, 390., clicks.clone());

    let buttons: Vec<_> = nodes.iter().filter(|n| n.probe.role == Role::Button).map(|n| n.probe.text.clone().unwrap_or_default()).collect();
    assert_eq!(buttons, ["A, 3", "B", "C, molte non lette", "D"]);
    let badges: Vec<_> = nodes.iter().filter(|n| n.probe.role == Role::Pill).collect();
    assert_eq!(badges.iter().map(|n| n.probe.text.as_deref().unwrap_or_default()).collect::<Vec<_>>(), ["3", "99+"]);
    for b in &badges {
        assert_eq!(b.bounds.size.height, px(22.));
        assert!(b.bounds.size.width >= px(22.));
    }
    let first = named(&nodes, "A, 3");
    assert!(first.probe.focusable);
    assert!(badges[0].bounds.right() > first.bounds.center().x, "distintivo in alto a destra");

    vcx.simulate_click(first.bounds.center(), Default::default());
    assert_eq!(clicks.get(), 1);
    for _ in 0..8 {
        if focused(&mut vcx) == "A, 3" {
            break;
        }
        key(&mut vcx, "tab");
    }
    assert_eq!(focused(&mut vcx), "A, 3", "raggiungibile con Tab");
    let before = clicks.get();
    key(&mut vcx, "enter");
    assert_eq!(clicks.get(), before + 1, "attivabile da tastiera");
}

pub(crate) fn redraw(vcx: &mut VisualTestContext) -> Vec<Node> {
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    inspect::set_active(false);
    nodes
}

/// Testo del controllo a fuoco, o vuoto.
pub(crate) fn focused(vcx: &mut VisualTestContext) -> String {
    redraw(vcx).into_iter().find(|n| n.probe.focused).and_then(|n| n.probe.text).map(|t| t.to_string()).unwrap_or_default()
}

pub(crate) fn key(vcx: &mut VisualTestContext, k: &str) {
    let keystroke = vcx.update(|_, cx| Keystroke::parse_with_os(k, cx.platform_info().os)).expect("tasto valido");
    vcx.simulate_event(KeyDownEvent { keystroke: keystroke.clone(), is_held: false, prefer_character_input: false });
    vcx.simulate_event(KeyUpEvent { keystroke });
    vcx.run_until_parked();
}
