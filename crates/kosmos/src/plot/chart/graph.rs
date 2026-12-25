//! `GraphMap`: grafo a nodi e archi orientati, da sinistra a destra per livelli (prerequisiti, dipendenze fra servizi,
//! passi di una pipeline). Il chiamante dà nodi e archi; la disposizione (rango, ordine, curve) la calcola `graph_geom`
//! e si ricalcola solo se cambiano dati o larghezza: il passaggio del mouse cambia solo i colori.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::graph_geom::{Frame, Layout, MIN_WIDTH, NODE_W_MAX, border_width, frame_with, layout, preferred_node_w};
use super::shared::{Empty, empty_view};
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{Kosmos, Palette, Tone, TypeStyled, mix, mono_number, tooltip};

/// Opacità di un arco a riposo e attenuazione degli altri mentre un nodo è sotto il mouse.
const EDGE_ALPHA: f32 = 0.6;
const EDGE_DIM: f32 = 0.35;
/// Spessore degli archi a riposo e di quelli del nodo sotto il mouse.
const EDGE_W: f32 = 1.4;
const EDGE_W_HL: f32 = 2.;
/// Tinta del fondo del nodo e del suo bordo (frazione del colore del tono) e del binario della barra.
const FILL_ALPHA: f32 = 0.13;
const EDGE_LINE_ALPHA: f32 = 0.6;
const TRACK_ALPHA: f32 = 0.22;

/// Nodo: `id` univoco, etichetta, avanzamento 0..1 (`None` = ignoto), tono e un sottotitolo facoltativo.
#[derive(Clone, Debug)]
pub struct GraphNode {
    id: SharedString,
    label: SharedString,
    value: Option<f32>,
    tone: Tone,
    subtitle: Option<SharedString>,
    flag: Option<SharedString>,
}

impl GraphNode {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), value: None, tone: Tone::Neutral, subtitle: None, flag: None }
    }

    /// Avanzamento 0..1 (barra e percentuale); senza, il nodo è ignoto: bordo tratteggiato, nessun riempimento e «—».
    pub fn value(mut self, v: impl Into<Option<f32>>) -> Self {
        self.value = v.into().filter(|v| v.is_finite()).map(|v| v.clamp(0., 1.));
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Riga tenue sotto l'etichetta del nodo ignoto e nella scheda al passaggio di tutti.
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Targhetta breve (es. «DA STUDIARE») sopra il bordo superiore del nodo, a bordo tratteggiato.
    pub fn flag(mut self, text: impl Into<SharedString>) -> Self {
        self.flag = Some(text.into());
        self
    }
}

/// Arco orientato dal nodo `from` al nodo `to` (per id). Un id che non esiste, un arco su se stesso e i doppioni si ignorano.
#[derive(Clone, Debug)]
pub struct GraphEdge {
    from: SharedString,
    to: SharedString,
}

impl GraphEdge {
    pub fn new(from: impl Into<SharedString>, to: impl Into<SharedString>) -> Self {
        Self { from: from.into(), to: to.into() }
    }
}

/// Un clic su un nodo emette il suo id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphMapEvent {
    Select(SharedString),
}

/// Percorsi di un arco in coordinate finestra: a riposo, evidenziato e punta.
struct Built {
    line: Option<Path>,
    bold: Option<Path>,
    head: Option<Path>,
}

struct Cache {
    key: (Bounds<Pixels>, u64),
    edges: Vec<Built>,
}

/// Vista con stato: `cx.new(|_| GraphMap::new().nodes(..).edges(..))`; l'altezza la decide il grafo, la larghezza il
/// contenitore (sotto `min_width` scorre in orizzontale).
pub struct GraphMap {
    nodes: Vec<GraphNode>,
    links: Vec<GraphEdge>,
    lay: Layout,
    /// Per nodo: testo della percentuale e della scheda al passaggio.
    texts: Vec<(SharedString, SharedString)>,
    selected: Option<SharedString>,
    hover: Option<usize>,
    fmt: Option<Rc<dyn Fn(f32) -> String>>,
    floor: f32,
    min_h: f32,
    empty: Option<Empty>,
    width: f32,
    version: u64,
    /// Larghezza massima dei nodi chiesta dall'etichetta più lunga (`preferred_node_w`), fissata a ogni cambio di dati.
    node_w: f32,
    /// Caratteri dell'etichetta più lunga (per le righe d'etichetta di ogni larghezza).
    longest: usize,
    framed: Option<((u32, u64), Frame)>,
    cache: Option<Cache>,
}

impl EventEmitter<GraphMapEvent> for GraphMap {}

impl Default for GraphMap {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphMap {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            links: Vec::new(),
            lay: Layout::default(),
            texts: Vec::new(),
            selected: None,
            hover: None,
            fmt: None,
            floor: MIN_WIDTH,
            min_h: 0.,
            empty: None,
            width: 0.,
            version: 0,
            node_w: NODE_W_MAX,
            longest: 0,
            framed: None,
            cache: None,
        }
    }

    pub fn nodes(mut self, nodes: Vec<GraphNode>) -> Self {
        self.nodes = nodes;
        self.sync();
        self
    }

    pub fn edges(mut self, edges: Vec<GraphEdge>) -> Self {
        self.links = edges;
        self.sync();
        self
    }

    /// Nodo evidenziato come selezione corrente (la decide il chiamante, di solito in risposta a `GraphMapEvent::Select`).
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Formato dell'avanzamento nel nodo (default: percentuale intera, «86%»).
    pub fn value_format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.fmt = Some(Rc::new(f));
        self.sync();
        self
    }

    /// Larghezza sotto la quale il grafo non si stringe e scorre in orizzontale (default 620 px).
    /// Altezza minima del grafo in px (di serie decide il numero di livelli): per allinearlo a un pannello vicino.
    pub fn min_height(mut self, h: f32) -> Self {
        self.min_h = h.max(0.);
        self
    }

    pub fn min_width(mut self, w: f32) -> Self {
        self.floor = w;
        self
    }

    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    pub fn set_graph(&mut self, nodes: Vec<GraphNode>, edges: Vec<GraphEdge>, cx: &mut Context<Self>) {
        self.nodes = nodes;
        self.links = edges;
        self.sync();
        cx.notify();
    }

    pub fn set_selected(&mut self, id: Option<SharedString>, cx: &mut Context<Self>) {
        if self.selected != id {
            self.selected = id;
            cx.notify();
        }
    }

    /// Ricalcola disposizione e testi dopo un cambio di dati.
    fn sync(&mut self) {
        self.version += 1;
        self.hover = None;
        let mut index = std::collections::HashMap::with_capacity(self.nodes.len());
        for (i, n) in self.nodes.iter().enumerate() {
            index.entry(n.id.clone()).or_insert(i);
        }
        let pairs: Vec<_> = self.links.iter().filter_map(|e| Some((*index.get(&e.from)?, *index.get(&e.to)?))).collect();
        self.lay = layout(self.nodes.len(), &pairs);
        self.longest = self.nodes.iter().map(|n| n.label.chars().count()).max().unwrap_or(0);
        self.node_w = preferred_node_w(self.longest);
        let fmt = self.fmt.clone();
        self.texts = self
            .nodes
            .iter()
            .map(|n| {
                let value = match (n.value, &fmt) {
                    (None, _) => "—".to_string(),
                    (Some(v), Some(f)) => f(v),
                    (Some(v), None) => format!("{}%", (v * 100.).round() as i64),
                };
                let tip = match &n.subtitle {
                    Some(s) => format!("{} · {value} · {s}", n.label),
                    None => format!("{} · {value}", n.label),
                };
                (value.into(), tip.into())
            })
            .collect();
    }

    fn min_w(&self) -> f32 {
        self.lay.min_width(self.floor)
    }

    /// Disposizione per la larghezza data, ricalcolata solo se è cambiata o se sono cambiati i dati.
    fn frame_for(&mut self, width: f32) -> &Frame {
        let key = (width.to_bits(), self.version);
        if self.framed.as_ref().is_none_or(|(k, _)| *k != key) {
            self.framed = Some((key, frame_with(&self.lay, width, self.node_w, self.longest)));
        }
        self.framed.as_ref().map_or_else(|| unreachable!("appena calcolato"), |(_, f)| f)
    }

    fn set_hover(&mut self, h: Option<usize>, cx: &mut Context<Self>) {
        if self.hover != h {
            self.hover = h;
            cx.notify();
        }
    }

    /// Passata del canvas: misura la larghezza e disegna gli archi (i nodi sono elementi sopra il canvas).
    fn paint(&mut self, b: Bounds<Pixels>, p: &Palette, w: &mut Window, cx: &mut Context<Self>) {
        let width = f32::from(b.size.width);
        if (width - self.width).abs() > 0.5 {
            self.width = width;
            cx.notify();
        }
        let key = (b, self.version);
        if self.cache.as_ref().is_none_or(|c| c.key != key) {
            let f = self.frame_for(width).clone();
            self.cache = Some(Cache { key, edges: f.curves.iter().map(|c| build(c, b.origin)).collect() });
        }
        let (Some(cache), Some((_, f))) = (&self.cache, &self.framed) else { return };
        for (c, built) in f.curves.iter().zip(&cache.edges) {
            let lit = self.hover.is_some_and(|h| h == c.from || h == c.to);
            let color = match (self.hover, lit) {
                (Some(_), true) => p.accent,
                (Some(_), false) => p.fg2.opacity(EDGE_ALPHA * EDGE_DIM),
                (None, _) => p.fg2.opacity(EDGE_ALPHA),
            };
            if let Some(path) = if lit { &built.bold } else { &built.line } {
                w.paint_path(path.clone(), color);
            }
            if let Some(head) = &built.head {
                w.paint_path(head.clone(), color);
            }
        }
    }

    fn node(&self, i: usize, r: super::graph_geom::Rect, lines: usize, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let k = *Kosmos::get(cx);
        let n = &self.nodes[i];
        let id = n.id.clone();
        let mono = k.theme.fonts.mono;
        let known = n.value.is_some();
        let ink = if known { n.tone.color(p) } else { p.fg3 };
        let (hot, picked) = (self.hover == Some(i), self.selected.as_ref() == Some(&n.id));
        let (value, tip) = self.texts[i].clone();
        let label = div().w_full().overflow_hidden().text_ellipsis().when(lines < 2, |d| d.whitespace_nowrap()).when(lines >= 2, |d| d.line_clamp(lines)).text_color(p.fg).font_weight(FontWeight::MEDIUM).child(n.label.clone());
        let bottom = match n.value {
            Some(v) => div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div().flex_1().h(px(4.)).rounded_full().bg(ink.opacity(TRACK_ALPHA)).child(div().h_full().w(relative(v)).rounded_full().bg(ink)),
                )
                .child(div().text_color(ink).font_weight(FontWeight::SEMIBOLD).child(mono_number(&value, mono))),
            None => div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .text_color(p.fg3)
                .child(div().flex_1().overflow_hidden().text_ellipsis().whitespace_nowrap().children(n.subtitle.clone()))
                .when(n.subtitle.is_none(), |d| d.child(value)),
        };
        let flag = n.flag.clone().map(|f| {
            div()
                .absolute()
                .top(px(-15.))
                .left(px(8.))
                .max_w(px(r.w - 16.))
                .px(px(6.))
                .rounded_full()
                .border_1()
                .border_dashed()
                .border_color(p.fg3)
                .bg(p.surface)
                .text_color(p.fg2)
                .font_weight(FontWeight::SEMIBOLD)
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(f)
        });
        let me = cx.entity();
        let select = id.clone();
        let activate: crate::components::OnClick = Box::new(move |_, _, cx| me.update(cx, |_, cx| cx.emit(GraphMapEvent::Select(select.clone()))));
        let radius = k.theme.shape.r_sm;
        let ctl_id = ElementId::named_usize(format!("kosmos-graph-{}", cx.entity_id().as_u64()), i);
        let ctl = Control::new(ctl_id, n.label.clone(), Role::Card).selected(picked).activate(Some(activate)).build(radius, window, cx, |_, d| {
            d.relative()
                .size_full()
                .px(px(10.))
                .flex()
                .flex_col()
                .justify_center()
                .items_stretch()
                .gap(px(6.))
                .rounded(radius)
                .type_style(k.theme.type_scale.eyebrow, None)
                .border(px(border_width(hot, picked)))
                .border_color(if picked { p.accent } else if hot { ink } else { ink.opacity(EDGE_LINE_ALPHA) })
                // Fondo opaco (superficie + tinta): gli archi che passano sotto il nodo non devono trasparire.
                .bg(if known { mix(p.surface, ink, FILL_ALPHA) } else { p.surface })
                .when(!known, |d| d.border_dashed())
                .child(label)
                .child(bottom)
                .children(flag)
        });
        // Il passaggio del mouse evidenzia gli archi del nodo: sta sull'involucro, il nucleo ha già il suo.
        div()
            .id(ElementId::named_usize(format!("kosmos-graph-slot-{}", cx.entity_id().as_u64()), i))
            .absolute()
            .left(px(r.x))
            .top(px(r.y))
            .w(px(r.w))
            .h(px(r.h))
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                let now = if *over { Some(i) } else if this.hover == Some(i) { None } else { this.hover };
                this.set_hover(now, cx);
            }))
            .tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(tip, None))
            .child(ctl)
    }
}

/// Percorsi (corpo normale e spesso, punta) di una curva con l'origine del disegno in coordinate finestra.
fn build(c: &super::graph_geom::Curve, o: Point<Pixels>) -> Built {
    let at = |&(x, y): &(f32, f32)| point(o.x + px(x), o.y + px(y));
    let pts: Vec<_> = c.pts.iter().map(at).collect();
    let stroke = |width: f32| {
        let mut pb = PathBuilder::stroke(px(width));
        pb.add_polygon(&pts, false);
        pb.build().ok()
    };
    // Anche la punta si costruisce qui: a ogni fotogramma costava un path per arco.
    let mut head = PathBuilder::fill();
    head.add_polygon(&c.head.each_ref().map(at), true);
    Built { line: stroke(EDGE_W), bold: stroke(EDGE_W_HL), head: head.build().ok() }
}

impl Render for GraphMap {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        if self.nodes.is_empty() {
            return empty_view(self.empty.as_ref(), cx.entity_id(), cx);
        }
        let width = if self.width > 0. { self.width.max(self.min_w()) } else { self.min_w() };
        let (rects, height, lines) = {
            let f = self.frame_for(width);
            (f.nodes.clone(), f.height, f.label_lines)
        };
        let me = cx.entity();
        let flagged = self.nodes.iter().any(|n| n.flag.is_some());
        let nodes: Vec<_> = rects.into_iter().enumerate().map(|(i, r)| self.node(i, r, lines, &p, window, cx)).collect();
        let scroller = div()
            .id(("kosmos-graph-scroll", cx.entity_id()))
            .w_full()
            // Spazio per le targhette sopra i nodi della prima fila (lo scorrimento ritaglia ciò che esce dal contenitore).
            .when(flagged, |d| d.pt(px(15.)))
            .overflow_x_scroll()
            .child(
                div()
                    .relative()
                    .w_full()
                    .min_w(px(self.min_w()))
                    .h(px(height.max(self.min_h)))
                    .child(canvas(|_, _, _| (), move |b, _, w, cx| me.update(cx, |g, cx| g.paint(b, &p, w, cx))).absolute().size_full())
                    .children(nodes),
            );
        crate::inspect::tracked(scroller, ("kosmos-graph-scroll", cx.entity_id()), crate::inspect::ScrollAxis::X)
    }
}

#[cfg(test)]
mod tests {
    use super::{GraphEdge, GraphMap, GraphNode};

    fn n(id: &str) -> GraphNode {
        GraphNode::new(id.to_string(), id.to_string())
    }

    #[test]
    fn edges_by_id_ignore_unknown_loops_and_duplicates() {
        let g = GraphMap::new().nodes(vec![n("a"), n("b"), n("c")]).edges(vec![GraphEdge::new("a", "b"), GraphEdge::new("a", "b"), GraphEdge::new("b", "b"), GraphEdge::new("x", "c"), GraphEdge::new("b", "c")]);
        assert_eq!(g.lay.edges, vec![(0, 1), (1, 2)]);
        assert_eq!(g.lay.rank, vec![0, 1, 2]);
    }

    #[test]
    fn value_is_clamped_and_unknown_shows_a_dash() {
        let g = GraphMap::new().nodes(vec![n("a").value(1.7), n("b").value(f32::NAN), n("c").value(None), n("d").value(0.86)]);
        assert_eq!(g.nodes.iter().map(|n| n.value).collect::<Vec<_>>(), vec![Some(1.), None, None, Some(0.86)]);
        assert_eq!(g.texts[0].0, "100%");
        assert_eq!(g.texts[2].0, "—");
        assert_eq!(g.texts[3].0, "86%");
    }

    #[test]
    fn custom_format_and_subtitle_reach_the_card_text() {
        let g = GraphMap::new().nodes(vec![n("a").value(0.5).subtitle("nota")]).value_format(|v| format!("{v:.1}"));
        assert_eq!(g.texts[0], ("0.5".into(), "a · 0.5 · nota".into()));
    }

    #[test]
    fn min_height_and_flag_are_stored() {
        let g = GraphMap::new().nodes(vec![n("a").flag("DA STUDIARE")]).min_height(300.);
        assert_eq!(g.min_h, 300.);
        assert_eq!(g.nodes[0].flag.as_deref(), Some("DA STUDIARE"));
        assert_eq!(GraphMap::new().min_height(-5.).min_h, 0.);
    }

    #[gpui_kit::test]
    fn arrow_heads_are_built_with_the_edges(cx: &mut gpui_kit::TestAppContext) {
        let chart = GraphMap::new().nodes(vec![n("a"), n("b")]).edges(vec![GraphEdge::new("a", "b")]);
        let (c, v) = super::super::env_tests::open(cx, chart);
        let heads = c.read_with(&v, |c, _| c.cache.as_ref().map(|c| c.edges.iter().filter(|e| e.head.is_some()).count()));
        assert_eq!(heads, Some(1));
    }
}
