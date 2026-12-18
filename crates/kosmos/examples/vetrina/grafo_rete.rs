//! Pagina «Grafo di rete» della vetrina: `NetGraph` con ~500 nodi d'esempio (tre materie, quattro tipi di oggetto,
//! quattro stili d'arco). Rotella = zoom, trascina lo sfondo = sposta, trascina un nodo = lo fissa, doppio clic sullo
//! sfondo = adatta; passando su un nodo si accende il suo vicinato. Il selettore cambia modo (stabile, radiale attorno
//! al nodo selezionato, livelli, tempo) e le posizioni si animano; i bottoni chiudono un gruppo in un super-nodo con
//! gli archi aggregati (maiuscole + clic su un nodo chiude il suo gruppo, doppio clic sul super-nodo lo apre).
//! L'ultimo evento ricevuto è scritto in alto.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

#[path = "grafo_mappa.rs"]
mod mappa;
#[path = "grafo_catena.rs"]
mod catena;

pub struct GrafoRetePage {
    net: Entity<NetGraph>,
    last: SharedString,
    mode: usize,
    wheel: usize,
    focus: SharedString,
    mappa: Entity<mappa::Mappa>,
    catena: Entity<catena::Catena>,
    _sub: Subscription,
}

const SUBJECTS: [(&str, Tone); 3] = [("Fisica", Tone::Accent), ("Analisi", Tone::Ok), ("Geometria", Tone::Warn)];
const KINDS: [&str; 4] = ["Nota", "Formula", "Esercizio", "Errore"];
const LINKS: [&str; 4] = ["Scritto", "Struttura", "Calcolato", "Richiede"];
const N: usize = 504;

/// Congruenziale: serve solo a variare la forma dell'esempio, sempre la stessa.
fn rng(seed: u64) -> impl FnMut() -> usize {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (s >> 33) as usize
    }
}

fn data() -> (Vec<NetNode>, Vec<NetEdge>) {
    let mut r = rng(7);
    let nodes: Vec<NetNode> = (0..N)
        .map(|i| {
            let (subject, tone) = SUBJECTS[i % 3];
            let kind = (i / 3) % 4;
            let n = NetNode::new(format!("o{i}"), format!("{} · {} {}", subject, KINDS[kind], i / 12 + 1)).date((i / 3) as f32).group((i % 3) as u32).shape(kind as u8).tone(tone).size(5. + (r() % 5) as f32);
            match i % 11 {
                0 => n.ring((r() % 100) as f32 / 100.),
                5 => n.ghost(true),
                _ => n,
            }
        })
        .collect();
    let mut edges: Vec<NetEdge> = (1..N).map(|i| NetEdge::new(format!("o{}", r() % i), format!("o{i}")).style(((i / 3) % 2) as u8)).collect();
    for k in 0..N / 2 {
        let a = r() % N;
        let b = if k % 4 == 0 { r() % N } else { (a + 3 * (1 + r() % 20)) % N };
        edges.push(NetEdge::new(format!("o{a}"), format!("o{b}")).style(2 + (k % 2) as u8).directed(k % 2 == 1));
    }
    (nodes, edges)
}

impl GrafoRetePage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let (nodes, edges) = data();
        let legend = NetLegend {
            shapes: KINDS.iter().map(|k| LegendItem::new(*k)).collect(),
            styles: LINKS.iter().map(|k| LegendItem::new(*k)).collect(),
        };
        let net = cx.new(|cx| {
            let mut g = NetGraph::new().graph(nodes, edges).legend(legend);
            for (k, (name, _)) in SUBJECTS.iter().enumerate() {
                g.set_group_name(k as u32, *name, cx);
            }
            g
        });
        let handle = net.clone();
        let sub = cx.subscribe(&net, move |this, _, ev: &NetEvent, cx| {
            this.last = match ev {
                NetEvent::Hover(Some(id)) => format!("passaggio su {id}").into(),
                NetEvent::Hover(None) => "mouse fuori dai nodi".into(),
                NetEvent::Select(ids) => {
                    this.focus = ids.first().cloned().unwrap_or_else(|| this.focus.clone());
                    handle.update(cx, |g, cx| g.set_selected(ids, cx));
                    format!("selezionato {}", ids.first().map_or("", |s| s.as_ref())).into()
                }
                NetEvent::Open(id) => format!("aperto {id}").into(),
                NetEvent::ToggleGroup(g) => format!("gruppo {g}: {}", if handle.read(cx).is_collapsed(g.parse().unwrap_or(0)) { "chiuso" } else { "aperto" }).into(),
                NetEvent::Moved(m) => format!("posizioni da salvare: {} (fissati {})", m.len(), m.iter().filter(|(_, _, pinned)| *pinned).count()).into(),
            };
            cx.notify();
        });
        Self { net, last: "nessun evento".into(), mode: 0, wheel: 0, focus: "o0".into(), mappa: cx.new(mappa::Mappa::new), catena: cx.new(|_| catena::Catena::new()), _sub: sub }
    }
}

impl Render for GrafoRetePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = |t: &str| div().text_note(cx).child(t.to_string());
        let (page, net) = (cx.entity(), self.net.clone());
        let modes = Segmented::new("net-mode", ["Stabile", "Radiale", "Livelli", "Tempo"], self.mode).on_select(move |i, _, cx| {
            page.update(cx, |t, cx| {
                t.mode = i;
                let mode = match i {
                    1 => NetMode::Radial { focus: t.focus.clone() },
                    2 => NetMode::Layered,
                    3 => NetMode::Timeline,
                    _ => NetMode::Stable,
                };
                t.net.update(cx, |g, cx| g.set_mode(mode, cx));
                cx.notify();
            })
        });
        let (page, wnet) = (cx.entity(), self.net.clone());
        let wheel = Segmented::new("net-wheel", ["Rotella: zoom", "Ctrl + zoom", "Rotella spenta"], self.wheel).on_select(move |i, _, cx| {
            page.update(cx, |t, cx| {
                t.wheel = i;
                let w = [NetWheel::Zoom, NetWheel::CtrlZoom, NetWheel::Off][i.min(2)];
                wnet.update(cx, |g, cx| g.set_wheel(w, cx));
                cx.notify();
            })
        });
        let toggles = SUBJECTS.iter().enumerate().map(|(k, (name, _))| {
            let net = net.clone();
            let closed = self.net.read(cx).is_collapsed(k as u32);
            let label = if closed { format!("Apri {name}") } else { format!("Chiudi {name}") };
            Button::new(("net-grp", k), label).ghost().on_click(move |_, _, cx| net.update(cx, |g, cx| g.set_collapsed(k as u32, !g.is_collapsed(k as u32), cx)))
        });
        div().flex().flex_col().gap_4().child(self.mappa.clone()).child(self.catena.clone()).child(
            Card::new()
                .fill()
                .child(SectionHeader::new(format!("NetGraph: {N} oggetti")).action(Pill::new(self.last.clone())))
                .child(div().flex().flex_wrap().items_center().gap_3().mt_3().child(modes).child(wheel).children(toggles))
                .child(div().h(px(600.)).mt_3().child(self.net.clone()))
                .child(div().mt_2().child(note("Rotella: zoom (`.wheel(NetWheel::CtrlZoom)`: solo con Ctrl, altrimenti scorre la pagina). Sfondo: sposta. Nodo: trascina per fissarlo (solo in «Stabile»). Doppio clic sullo sfondo: adatta. Radiale: attorno all'ultimo nodo selezionato. Maiuscole + clic: chiude il gruppo; doppio clic su un super-nodo: lo apre."))),
        )
    }
}
