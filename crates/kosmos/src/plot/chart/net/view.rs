//! `NetGraph`: la vista GPUI del grafo di rete. Tutta la logica è in `state.rs` e `scene.rs`; qui ci sono solo gli
//! eventi del mouse (coordinate locali), il canvas che avanza la disposizione di qualche passo per fotogramma e disegna
//! il piano, la legenda e gli `NetEvent` verso l'app.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::label_place::Metrics;
use super::legend::legend;
use super::model::{NetEdge, NetEvent, NetLegend, NetMode, NetNode, NetWheel};
use super::paint::{Frame, paint};
use super::state::NetState;
use crate::plot::chart::shared::{Empty, empty_view};
use crate::plot::render::Ink;
use crate::inspect::Inspect;
use crate::{Kosmos, Palette, PopupMenu, context_menu};

/// Righe di rotella per un passo di zoom (come `Plot`): un passo = ×1,12.
const WHEEL_LINE: f32 = 16.;

/// Costruttore del menu contestuale: il nodo sotto il mouse al clic destro (`None` = sullo sfondo) e il menu da riempire.
type NodeMenu = dyn Fn(Option<SharedString>, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu;

/// Vista con stato: `cx.new(|_| NetGraph::new().graph(nodes, edges).legend(l))`, poi `cx.subscribe` su `NetEvent`.
pub struct NetGraph {
    pub(super) st: NetState,
    legend: NetLegend,
    empty: Option<Empty>,
    menu: Option<Rc<NodeMenu>>,
    wheel: NetWheel,
    pub(super) bounds: Bounds<Pixels>,
    /// Origine del tempo degli impulsi dei flussi.
    born: Instant,
}

impl EventEmitter<NetEvent> for NetGraph {}

impl Default for NetGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl NetGraph {
    pub fn new() -> Self {
        Self { st: NetState::default(), legend: NetLegend::default(), empty: None, menu: None, wheel: NetWheel::default(), bounds: Bounds::default(), born: Instant::now() }
    }

    pub fn graph(mut self, nodes: Vec<NetNode>, edges: Vec<NetEdge>) -> Self {
        self.st = NetState::new(nodes, &edges);
        self
    }

    pub fn legend(mut self, l: NetLegend) -> Self {
        self.legend = l;
        self
    }

    pub fn empty_state(mut self, title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, on_action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.empty = Some(Empty::new(title, detail, label, on_action));
        self
    }

    /// Minimappa in basso a destra (nodi, vista corrente); un clic o un trascinamento dentro sposta la vista.
    pub fn minimap(mut self, on: bool) -> Self {
        self.st.minimap = on;
        self
    }

    /// Rotella: `NetWheel::Zoom` (default), `CtrlZoom` (in pagine che scorrono) o `Off`.
    pub fn wheel(mut self, w: NetWheel) -> Self {
        self.wheel = w;
        self
    }

    pub fn set_wheel(&mut self, w: NetWheel, cx: &mut Context<Self>) {
        self.wheel = w;
        cx.notify();
    }

    /// Menu del clic destro: `build` riceve il nodo sotto il mouse (`None` = sullo sfondo) e il menu da riempire.
    pub fn node_menu(mut self, build: impl Fn(Option<SharedString>, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static) -> Self {
        self.menu = Some(Rc::new(build));
        self
    }

    /// Nomi dei livelli del modo `Tiers` (indice = `NetNode::level`), scritti sulla riga del livello.
    pub fn set_tier_names(&mut self, names: Vec<SharedString>, cx: &mut Context<Self>) {
        self.st.tier_names = names;
        cx.notify();
    }

    /// Cammino verso un obiettivo: passi numerati nell'ordine, archi fra passi consecutivi evidenziati; con `isolate`
    /// il resto si attenua.
    pub fn set_path(&mut self, ids: &[SharedString], isolate: bool, cx: &mut Context<Self>) {
        self.st.set_path(ids, isolate);
        cx.notify();
    }

    /// Ricerca per etichetta: i trovati restano in evidenza, gli altri si attenuano; vuoto = nessuna ricerca. Quanti ne trova.
    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) -> usize {
        let n = self.st.set_query(q);
        cx.notify();
        n
    }

    /// Id dei nodi trovati dall'ultima ricerca.
    pub fn matches(&self) -> Vec<SharedString> {
        self.st.matches()
    }

    /// Centra la vista sul nodo (almeno a scala 0,8); `false` se non esiste.
    pub fn focus_node(&mut self, id: &SharedString, cx: &mut Context<Self>) -> bool {
        let ok = self.st.focus_node(id);
        cx.notify();
        ok
    }

    /// Nuovi dati: i nodi già presenti restano dove sono e la disposizione si aggiusta in pochi passi.
    pub fn set_graph(&mut self, nodes: Vec<NetNode>, edges: Vec<NetEdge>, cx: &mut Context<Self>) {
        self.st.replace(nodes, &edges);
        self.flush(cx);
    }

    /// Nodi evidenziati come selezione (la decide l'app, di solito in risposta a `NetEvent::Select`).
    pub fn set_selected(&mut self, ids: &[SharedString], cx: &mut Context<Self>) {
        self.st.set_selected(ids);
        cx.notify();
    }

    /// Cambia la disposizione: le posizioni si animano e la vista si riadatta.
    pub fn set_mode(&mut self, mode: NetMode, cx: &mut Context<Self>) {
        self.st.set_mode(mode);
        cx.notify();
    }

    pub fn mode(&self) -> &NetMode {
        self.st.mode()
    }

    /// Nome del gruppo `group` sul suo super-nodo (senza, il numero).
    pub fn set_group_name(&mut self, group: u32, name: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.st.set_group_name(group, name.into());
        cx.notify();
    }

    /// Chiude (super-nodo con archi aggregati) o apre un gruppo; non emette `NetEvent::ToggleGroup`, che è il gesto.
    pub fn set_collapsed(&mut self, group: u32, collapsed: bool, cx: &mut Context<Self>) {
        self.st.set_collapsed(group, collapsed);
        cx.notify();
    }

    pub fn is_collapsed(&self, group: u32) -> bool {
        self.st.is_collapsed(group)
    }

    /// Inquadra tutto il grafo.
    pub fn fit(&mut self, cx: &mut Context<Self>) {
        self.st.fit();
        cx.notify();
    }

    fn local(&self, pos: Point<Pixels>) -> [f32; 2] {
        [f32::from(pos.x - self.bounds.origin.x), f32::from(pos.y - self.bounds.origin.y)]
    }

    /// Passa all'app gli eventi accumulati e ridisegna.
    fn flush(&mut self, cx: &mut Context<Self>) {
        for e in std::mem::take(&mut self.st.events) {
            cx.emit(e);
        }
        cx.notify();
    }

    fn paint(&mut self, b: Bounds<Pixels>, p: &Palette, ink: &Ink, w: &mut Window, cx: &mut Context<Self>) {
        self.bounds = b;
        self.st.set_size([f32::from(b.size.width), f32::from(b.size.height)]);
        let animating = self.st.tick();
        self.st.label_metrics = Metrics::for_size(f32::from(ink.size));
        self.st.prepare();
        // Un impulso percorre l'arco in due giri dello `Spinner`.
        let flowing = !self.st.flows.is_empty() && p.ambient_motion() && !cx.reduce_motion();
        let lap = Kosmos::get(cx).theme.motion.spin.as_secs_f32() * 2.;
        let secs = if flowing { self.born.elapsed().as_secs_f32() } else { 0. };
        let phase = if lap > 0. { secs / lap } else { 0. };
        paint(&Frame { st: &self.st, origin: b.origin, p, ink, phase, secs }, w, cx);
        if animating || flowing {
            w.request_animation_frame();
        }
        for e in std::mem::take(&mut self.st.events) {
            cx.emit(e);
        }
    }
}

impl Render for NetGraph {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        if self.st.nodes.is_empty() {
            return empty_view(self.empty.as_ref(), cx.entity_id(), cx);
        }
        let me = cx.entity();
        let font = font(k.theme.fonts.ui);
        let text_size = k.theme.type_scale.small.size;
        let menu = self.menu.clone();
        let me_menu = me.clone();
        let base = div()
            .probe(|| crate::plot::chart::shared::figure_probe([], cx))
            .id(("kosmos-net", cx.entity_id()))
            .relative()
            .size_full()
            .min_h(px(240.))
            .rounded(s.r_md)
            .overflow_hidden()
            .bg(p.desk)
            .cursor_pointer()
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                if !this.wheel.zooms(e.modifiers.control || e.modifiers.platform) {
                    return;
                }
                let lines = e.delta.pixel_delta(px(WHEEL_LINE)).y / px(WHEEL_LINE);
                this.st.wheel(this.local(e.position), lines);
                cx.stop_propagation();
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                this.st.press_with(this.local(e.position), e.click_count, e.modifiers.shift);
                this.flush(cx);
            }))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                this.st.moved(this.local(e.position), e.pressed_button == Some(MouseButton::Left));
                this.flush(cx);
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| {
                this.st.release();
                this.flush(cx);
            }))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| {
                this.st.release();
                this.flush(cx);
            }))
            .on_hover(cx.listener(|this, inside: &bool, _, cx| {
                if !*inside {
                    this.st.leave();
                    this.flush(cx);
                }
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, cx| {
                        let ink = Ink { p: &p, font: font.clone(), size: text_size };
                        me.update(cx, |g, cx| g.paint(b, &p, &ink, w, cx));
                    },
                )
                .absolute()
                .size_full(),
            )
            .children(legend(&self.legend, cx));
        match menu {
            Some(build) => context_menu(base, move |m, w, cx| build(me_menu.read(cx).st.hovered_id(), m, w, cx)).into_any_element(),
            None => base.into_any_element(),
        }
    }
}
