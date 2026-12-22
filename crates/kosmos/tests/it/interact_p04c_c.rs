//! P-04c lotto C: legenda dei grafici, intestazioni ordinabili della tabella e nodi del grafo passano dal nucleo.
//! Tab li raggiunge, Invio e Spazio li attivano, l'ispettore dà ruolo, etichetta e stato.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::{DataTable, Donut, GraphEdge, GraphMap, GraphMapEvent, GraphNode, Slice, install, presets};

struct Vista {
    donut: gpui_kit::Entity<Donut>,
    graph: gpui_kit::Entity<GraphMap>,
    table: gpui_kit::Entity<DataTable>,
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().h(px(160.)).child(self.donut.clone()))
            .child(div().h(px(120.)).child(self.table.clone()))
            .child(self.graph.clone())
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

// Un solo test: l'ispettore è globale al processo.
#[gpui_kit::test]
fn legenda_intestazioni_e_nodi_passano_dal_nucleo(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let picked: Rc<RefCell<Vec<String>>> = Rc::default();
    let window = cx.add_window(|window, cx| {
        let donut = cx.new(|_| Donut::new().slices(vec![Slice::new("Alfa", 3.), Slice::new("Beta", 2.)]));
        let graph = cx.new(|_| GraphMap::new().nodes(vec![GraphNode::new("a", "Nodo A").value(0.5), GraphNode::new("b", "Nodo B")]).edges(vec![GraphEdge::new("a", "b")]));
        let log = picked.clone();
        cx.subscribe(&graph, move |_, _, e: &GraphMapEvent, _| {
            let GraphMapEvent::Select(id) = e;
            log.borrow_mut().push(id.to_string());
        })
        .detach();
        let table = cx.new(|cx| DataTable::from_strings(["Nome", "Valore"], vec![vec!["x", "2"], vec!["y", "1"]], window, cx));
        let vista = cx.new(|_| Vista { donut, graph, table });
        gpui_kit::base::Root::new(vista, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(800.), px(700.)));
    vcx.update(|w, _| w.activate_window());
    inspect::set_active(true);
    draw(&mut vcx);
    draw(&mut vcx);

    let nodes = inspect::nodes();
    let by_text = |t: &str| nodes.iter().find(|n| n.probe.text.as_deref() == Some(t)).cloned().unwrap_or_else(|| panic!("manca {t}: {nodes:?}"));
    let alfa = by_text("Alfa");
    assert!(alfa.probe.role == Role::Toggle && alfa.probe.selected && alfa.probe.focusable, "{alfa:?}");
    let head = by_text("Nome");
    assert!(head.probe.role == Role::Button && head.probe.focusable, "{head:?}");
    let a = by_text("Nodo A");
    assert!(a.probe.role == Role::Card && a.probe.focusable && !a.probe.selected, "{a:?}");

    // Tab in ordine di documento: legenda, intestazioni, nodi; Invio e Spazio attivano.
    for _ in 0..2 {
        vcx.simulate_keystrokes("tab");
    }
    draw(&mut vcx);
    key(&mut vcx, "space");
    let beta = inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some("Beta")).expect("beta");
    assert!(!beta.probe.selected, "Beta spenta dalla tastiera: {beta:?}");
    let alfa = inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some("Alfa")).expect("alfa");
    assert!(alfa.probe.selected, "Alfa resta accesa");

    let mut steps = 0;
    while picked.borrow().is_empty() && steps < 6 {
        vcx.simulate_keystrokes("tab");
        draw(&mut vcx);
        key(&mut vcx, "enter");
        steps += 1;
    }
    assert!((3..6).contains(&steps), "il nodo viene dopo le due intestazioni (la tabella di gpui-component aggiunge i suoi tab stop): {steps}");
    assert_eq!(picked.borrow().as_slice(), ["a"], "il nodo si attiva da tastiera");
    let a = inspect::nodes().into_iter().find(|n| n.probe.text.as_deref() == Some("Nodo A")).expect("nodo");
    vcx.simulate_click(a.bounds.center(), gpui_kit::Modifiers::default());
    assert_eq!(picked.borrow().as_slice(), ["a", "a"], "clic sul nodo");
    inspect::set_active(false);
}
