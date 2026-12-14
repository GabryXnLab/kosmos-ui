//! Pagina «Albero conoscenze» della vetrina (VA-64): `NetGraph` in modo `Tiers` con i livelli nominati, la frontiera
//! (nodi da studiare, anello tratteggiato), un cammino verso l'obiettivo, la ricerca per etichetta, la minimappa e il
//! menu del clic destro su un nodo. La logica è qui; il componente disegna e emette `NetEvent`.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

const TIERS: [&str; 4] = ["Basi", "Strumenti", "Teoria", "Applicazioni"];
const TOPICS: [&str; 5] = ["Vettori", "Derivate", "Integrali", "Cinematica", "Dinamica"];
/// Obiettivo e cammino di prerequisiti che porta a lui.
const GOAL: &str = "n3-0";
const PATH: [&str; 4] = ["n0-0", "n1-0", "n2-0", GOAL];

pub struct AlberoConoscenzePage {
    net: Entity<NetGraph>,
    search: Entity<InputState>,
    last: SharedString,
    path_on: bool,
    _subs: Vec<Subscription>,
}

fn data() -> (Vec<NetNode>, Vec<NetEdge>) {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (l, tier) in TIERS.iter().enumerate() {
        for k in 0..6 {
            let id = format!("n{l}-{k}");
            let topic = TOPICS[(l + k) % TOPICS.len()];
            let mut n = NetNode::new(id.clone(), format!("{topic} · {tier} {}", k + 1)).level(l as u32).group(k as u32 % 3).size(7.);
            n = match (l + k) % 4 {
                0 => n.ring(1.).ring_tone(Tone::Ok),
                1 => n.ring(0.5).ring_tone(Tone::Warn),
                2 => n.frontier(true),
                _ => n.ring(0.),
            };
            nodes.push(n);
            if l > 0 {
                edges.push(NetEdge::new(format!("n{}-{}", l - 1, k), id.clone()).directed(true));
                edges.push(NetEdge::new(format!("n{}-{}", l - 1, (k + 1) % 6), id).directed(true).style(1));
            }
        }
    }
    (nodes, edges)
}

impl AlberoConoscenzePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (nodes, edges) = data();
        let page = cx.entity().downgrade();
        let net = cx.new(|cx| {
            let mut g = NetGraph::new()
                .graph(nodes, edges)
                .minimap(true)
                .node_menu(move |id, menu, _, _| {
                    let Some(id) = id else { return menu.item(menu_item("Adatta alla vista", Some(IconName::Maximize), None, |_, _| {})) };
                    let (p1, p2, id1, id2) = (page.clone(), page.clone(), id.clone(), id.clone());
                    menu.item(menu_item("Studia ora", Some(IconName::BookOpen), None, move |_, cx| {
                        let _ = p1.update(cx, |t, cx| {
                            t.last = format!("studia {id1}").into();
                            cx.notify();
                        });
                    }))
                    .item(menu_item("Mostra cammino", Some(IconName::Route), None, move |_, cx| {
                        let _ = p2.update(cx, |t, cx| {
                            t.last = format!("cammino verso {id2}").into();
                            cx.notify();
                        });
                    }))
                });
            g.set_tier_names(TIERS.iter().map(|t| SharedString::from(*t)).collect(), cx);
            g.set_mode(NetMode::Tiers, cx);
            let path: Vec<SharedString> = PATH.iter().map(|p| SharedString::from(*p)).collect();
            g.set_path(&path, false, cx);
            g
        });
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Cerca un argomento…"));
        let subs = vec![
            cx.subscribe(&net, |this, _, ev: &NetEvent, cx| {
                this.last = match ev {
                    NetEvent::Select(ids) => format!("selezionato {}", ids.first().map_or("", |s| s.as_ref())).into(),
                    NetEvent::Open(id) => format!("aperto {id}").into(),
                    _ => return,
                };
                cx.notify();
            }),
            cx.subscribe_in(&search, window, |this, s, ev: &gpui_kit::component::input::InputEvent, _, cx| {
                if matches!(ev, gpui_kit::component::input::InputEvent::Change) {
                    let q = s.read(cx).value();
                    let n = this.net.update(cx, |g, cx| {
                        let n = g.set_query(&q, cx);
                        if let Some(first) = g.matches().first().cloned() {
                            g.focus_node(&first, cx);
                        }
                        n
                    });
                    this.last = if q.is_empty() { "ricerca vuota".into() } else { format!("{n} trovati").into() };
                    cx.notify();
                }
            }),
        ];
        Self { net, search, last: "nessun evento".into(), path_on: true, _subs: subs }
    }
}

impl Render for AlberoConoscenzePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (page, net) = (cx.entity(), self.net.clone());
        let label = if self.path_on { "Nascondi cammino" } else { "Mostra cammino" };
        let toggle = Button::new("tiers-path", label).ghost().on_click(move |_, _, cx| {
            page.update(cx, |t, cx| {
                t.path_on = !t.path_on;
                let ids: Vec<SharedString> = if t.path_on { PATH.iter().map(|p| SharedString::from(*p)).collect() } else { Vec::new() };
                net.update(cx, |g, cx| g.set_path(&ids, t.path_on, cx));
                cx.notify();
            })
        });
        div().flex().flex_col().gap_4().child(
            Card::new()
                .fill()
                .child(SectionHeader::new("Albero delle conoscenze: livelli").action(Pill::new(self.last.clone())))
                .child(div().flex().items_end().gap_3().mt_3().child(div().w(px(320.)).child(Field::new(&self.search).label("Cerca").icon(IconName::Search))).child(toggle))
                .child(div().h(px(560.)).mt_3().child(self.net.clone()))
                .child(div().mt_2().child(div().text_note(cx).child("Livelli dall'alto in basso con il nome sulla riga; anello tratteggiato = frontiera (da studiare); anello pieno = padronanza. Il cammino numerato porta all'obiettivo (con «Mostra cammino» il resto si attenua). Ricerca: i trovati restano accesi e la vista si centra sul primo. Clic destro su un nodo: menu. Minimappa in basso a destra."))),
        )
    }
}
