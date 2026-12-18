//! Sezione «mappa» della pagina Grafo di rete: `NetMode::Fixed` con coordinate date dall'app, archi con flusso animato
//! (`NetEdge::flow`, `NetEdge::rate` da byte/s, `NetEdge::down`) e distintivi sui nodi (`NetNode::badge`). «Aggiungi» mette un nodo nuovo senza spostare gli altri.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct Mappa {
    net: Entity<NetGraph>,
    extra: usize,
}

const PROGETTI: [(&str, [f32; 2], Tone); 8] = [
    ("Atlante", [0., 0.], Tone::Accent),
    ("Banco", [220., -90.], Tone::Ok),
    ("Cronaca", [220., 90.], Tone::Ok),
    ("Dispaccio", [440., -150.], Tone::Info),
    ("Emporio", [440., 0.], Tone::Warn),
    ("Faro", [440., 150.], Tone::Info),
    ("Giardino", [660., -60.], Tone::Neutral),
    ("Officina", [660., 90.], Tone::Err),
];
const ARCHI: [(usize, usize, Option<f32>); 9] =
    [(0, 1, Some(1.)), (0, 2, Some(0.4)), (1, 3, None), (1, 4, Some(0.6)), (2, 4, None), (2, 5, Some(0.2)), (4, 6, None), (4, 7, Some(1.)), (5, 7, None)];

fn data(extra: usize) -> (Vec<NetNode>, Vec<NetEdge>) {
    let mut nodes: Vec<NetNode> = PROGETTI
        .iter()
        .enumerate()
        .map(|(i, (name, at, tone))| {
            let n = NetNode::new(format!("p{i}"), *name).pos(*at).tone(*tone).size(11.);
            match i {
                0 => n.badge(NetBadge::new("3").tone(Tone::Accent)),
                4 => n.badge(NetBadge::new("12").tone(Tone::Warn)),
                7 => n.badge(NetBadge::dot(Tone::Err)),
                3 | 5 => n.badge(NetBadge::dot(Tone::Ok)),
                _ => n,
            }
        })
        .collect();
    let mut edges: Vec<NetEdge> = ARCHI.iter().map(|(a, b, f)| NetEdge::new(format!("p{a}"), format!("p{b}")).directed(true).flow(*f)).collect();
    // Misura vera: un arco giù (tratteggiato), uno lento e uno veloce (particelle più fitte e rapide), uno ignoto (fermo).
    edges[2] = edges[2].clone().down(true);
    edges[4] = edges[4].clone().rate(LinkRate::new(2_000_000., 400_000.));
    edges[6] = edges[6].clone().rate(LinkRate::new(1_500., 0.));
    edges[8] = edges[8].clone().rate(None);
    for k in 0..extra {
        nodes.push(NetNode::new(format!("x{k}"), format!("Nuovo {}", k + 1)).pos([880., -150. + 100. * k as f32]).tone(Tone::Highlight).size(9.).badge(NetBadge::new("1")));
        edges.push(NetEdge::new("p6", format!("x{k}")).directed(true).flow(0.5));
    }
    (nodes, edges)
}

impl Mappa {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (nodes, edges) = data(0);
        let net = cx.new(|cx| {
            let mut g = NetGraph::new().graph(nodes, edges).wheel(NetWheel::CtrlZoom);
            g.set_mode(NetMode::Fixed, cx);
            g
        });
        Self { net, extra: 0 }
    }
}

impl Render for Mappa {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let add = Button::new("mappa-add", "Aggiungi un nodo").disabled(self.extra >= 4).on_click(move |_, _, cx| {
            page.update(cx, |t, cx| {
                t.extra += 1;
                let (nodes, edges) = data(t.extra);
                t.net.update(cx, |g, cx| g.set_graph(nodes, edges, cx));
                cx.notify();
            })
        });
        Card::new()
            .fill()
            .child(SectionHeader::new("NetGraph: NetMode::Fixed, flussi e distintivi").action(add))
            .child(div().h(px(360.)).mt_3().child(self.net.clone()))
            .child(div().mt_2().text_note(cx).child("Coordinate date dall'app (il componente non dispone); impulsi sugli archi con flusso, fermi con il movimento ridotto; distintivi: conteggio o punto di stato."))
    }
}
