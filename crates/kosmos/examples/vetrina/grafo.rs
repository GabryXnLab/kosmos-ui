//! Pagina «Grafo» della vetrina: `GraphMap` con un grafo di prerequisiti (come il mockup di Materie) e uno di servizi con
//! un ciclo e un nodo ignoto; il clic seleziona e la selezione la tiene la vista.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct GrafoPage {
    prereq: Entity<GraphMap>,
    services: Entity<GraphMap>,
    empty: Entity<GraphMap>,
    picked: SharedString,
    _subs: Vec<Subscription>,
}

fn prereq_nodes() -> Vec<GraphNode> {
    let n = |id: &str, label: &str, v: f32, t: Tone| GraphNode::new(id.to_string(), label.to_string()).value(v).tone(t);
    vec![
        n("f", "Funzioni", 0.94, Tone::Ok),
        n("s", "Successioni", 0.88, Tone::Ok),
        n("lim", "Limiti", 0.86, Tone::Ok),
        n("con", "Continuità", 0.80, Tone::Ok),
        n("der", "Derivate", 0.82, Tone::Ok),
        n("ser", "Serie numeriche", 0.55, Tone::Accent),
        n("teo", "Weierstrass", 0.71, Tone::Accent),
        n("rol", "Rolle-Lagrange", 0.74, Tone::Accent),
        n("hop", "De L'Hôpital", 0.78, Tone::Ok),
        n("ind", "Primitive", 0.66, Tone::Accent),
        n("stu", "Studio di funzione", 0.66, Tone::Accent),
        n("tay", "Taylor", 0.60, Tone::Accent),
        n("rie", "Riemann", 0.60, Tone::Accent),
        n("tfc", "Teor. fondam.", 0.46, Tone::Warn),
        n("imp", "Impropri", 0.18, Tone::Err),
        GraphNode::new("ode", "Eq. differenziali").subtitle("non iniziato").flag("DA STUDIARE"),
    ]
}

fn prereq_edges() -> Vec<GraphEdge> {
    [("f", "lim"), ("s", "lim"), ("s", "ser"), ("lim", "ser"), ("lim", "con"), ("lim", "der"), ("con", "teo"), ("der", "rol"), ("der", "hop"), ("der", "ind"), ("hop", "tay"), ("rol", "stu"), ("teo", "stu"), ("ind", "rie"), ("rie", "tfc"), ("rie", "imp"), ("rie", "ode")]
        .into_iter()
        .map(|(a, b)| GraphEdge::new(a, b))
        .collect()
}

fn services() -> (Vec<GraphNode>, Vec<GraphEdge>) {
    let n = |id: &str, label: &str, v: f32, t: Tone| GraphNode::new(id.to_string(), label.to_string()).value(v).tone(t);
    let nodes = vec![
        n("gw", "Gateway", 0.99, Tone::Ok),
        n("auth", "Autenticazione", 0.97, Tone::Ok),
        n("api", "API", 0.91, Tone::Ok),
        n("q", "Coda", 0.62, Tone::Warn),
        n("w", "Lavoratore", 0.35, Tone::Err),
        n("db", "Database", 0.88, Tone::Ok),
        n("cache", "Cache", 0.74, Tone::Accent),
        GraphNode::new("mon", "Metriche").subtitle("nessuna sonda"),
    ];
    let edges = [("gw", "auth"), ("gw", "api"), ("auth", "db"), ("api", "db"), ("api", "cache"), ("api", "q"), ("q", "w"), ("w", "api"), ("w", "db"), ("gw", "mon")]
        .into_iter()
        .map(|(a, b)| GraphEdge::new(a, b))
        .collect();
    (nodes, edges)
}

impl GrafoPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let prereq = cx.new(|_| GraphMap::new().min_height(300.).nodes(prereq_nodes()).edges(prereq_edges()).selected("ser"));
        let (nodes, edges) = services();
        let services = cx.new(|_| GraphMap::new().nodes(nodes).edges(edges));
        let empty = cx.new(|_| GraphMap::new());
        let on = |this: &mut Self, graph: &Entity<GraphMap>, ev: &GraphMapEvent, cx: &mut Context<Self>| {
            let GraphMapEvent::Select(id) = ev;
            this.picked = id.clone();
            graph.update(cx, |g, cx| g.set_selected(Some(id.clone()), cx));
            cx.notify();
        };
        let (a, b) = (prereq.clone(), services.clone());
        let subs = vec![
            cx.subscribe(&prereq, move |this, _, ev, cx| on(this, &a, ev, cx)),
            cx.subscribe(&services, move |this, _, ev, cx| on(this, &b, ev, cx)),
        ];
        Self { prereq, services, empty, picked: "ser".into(), _subs: subs }
    }
}

impl Render for GrafoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = |t: &str| div().text_note(cx).child(t.to_string());
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("GraphMap: prerequisiti").action(Pill::new(format!("selezionato: {}", self.picked))))
                    .child(div().mt_3().child(self.prereq.clone()))
                    .child(div().mt_2().child(note("La freccia va dal prerequisito al concetto che lo richiede."))),
            )
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("GraphMap: servizi, con un ciclo e un nodo ignoto"))
                    .child(div().mt_3().child(self.services.clone())),
            )
            .child(Card::new().fill().child(SectionHeader::new("Stato vuoto")).child(div().h(px(160.)).mt_3().child(self.empty.clone())))
    }
}
