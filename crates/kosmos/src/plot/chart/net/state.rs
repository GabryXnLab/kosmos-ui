//! Stato interattivo di `NetGraph` (puro: coordinate locali in px, nessun GPUI): dati, disposizione che avanza a passi
//! per fotogramma, vista, gesti (rotella, trascina lo sfondo, trascina un nodo, passaggio, clic, doppio clic) e la coda
//! degli eventi per l'app. La vista GPUI (`view.rs`) lo chiama e svuota la coda.
//! I modi (`NetMode`: l'arrivo viene da `modes.rs`, il passaggio è animato) e i gruppi chiusi (`group.rs`, grafo
//! derivato dai dati dell'app) stanno qui.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::Instant;

use gpui_kit::SharedString;

use super::camera::Camera;
use super::group;
use super::label_place::{Metrics, SHORT_CHARS, Spec, ellipsize};
use super::layout::{EdgeSpec, ForceLayout, NodeSpec};
use super::model::{NetEdge, NetEvent, NetMode, NetNode, STYLES};
use super::minimap;
use super::modes::{self, Geo};
use super::scene::{Link, Scene, Topo};
use super::seed::id_hash;
use super::tiers;

/// Tempo massimo di disposizione in un fotogramma: il resto del fotogramma resta all'interfaccia.
const FRAME_BUDGET_US: u128 = 5_000;
const MAX_STEPS_PER_FRAME: u32 = 8;
/// Spostamento (px) sotto il quale un trascinamento è ancora un clic.
const CLICK_SLOP: f32 = 4.;
/// Fotogrammi dell'animazione fra due modi.
pub const ANIM_FRAMES: u32 = 24;
/// Margine dell'inquadratura per asse: in orizzontale c'è posto per l'etichetta del nodo di bordo (22% della larghezza, 48-84 px).
fn fit_margin(size: [f32; 2]) -> [f32; 2] {
    [(size[0] * 0.22).clamp(48., 84.), 48.]
}

#[path = "drag.rs"]
mod drag;
use drag::Drag;

pub struct NetState {
    /// Dati dell'app (anche i nodi dei gruppi chiusi); `nodes` è ciò che si mostra.
    src_nodes: Vec<NetNode>,
    src_edges: Vec<NetEdge>,
    collapsed: BTreeSet<u32>,
    names: HashMap<u32, SharedString>,
    mode: NetMode,
    pub nodes: Vec<NetNode>,
    index: HashMap<SharedString, usize>,
    /// Disposizione a forze: la verità del modo `Stable`, ferma negli altri modi.
    layout: ForceLayout,
    /// Posizioni mostrate: quelle della disposizione, o l'animazione verso l'arrivo del modo.
    pos: Vec<[f32; 2]>,
    target: Vec<[f32; 2]>,
    from: Vec<[f32; 2]>,
    anim: Option<u32>,
    /// Raggi degli anelli del modo radiale (centrati nell'origine).
    pub rings: Vec<f32>,
    /// `(livello, y)` dei livelli del modo `Tiers` e i loro nomi (indice = livello).
    pub tiers: Vec<(u32, f32)>,
    pub tier_names: Vec<SharedString>,
    /// Cammino (id in ordine), se gli altri nodi si attenuano, ricerca; per nodo: numero del passo (0 = fuori),
    /// etichetta da tenere sempre, trovato dalla ricerca.
    path_ids: Vec<SharedString>,
    isolate: bool,
    query: String,
    pub step: Vec<u16>,
    keep: Vec<bool>,
    pub hit: Vec<bool>,
    pub minimap: bool,
    /// Per nodo: è un super-nodo (gruppo chiuso).
    pub sup: Vec<bool>,
    /// Archi aggregati: (indice in `scene.topo.links`, conteggio scritto).
    pub agg: Vec<(u32, SharedString)>,
    /// Archi con flusso animato: (indice in `scene.topo.links`, intensità 0..1).
    pub flows: Vec<super::rate::Flow>,
    pub scene: Scene,
    pub cam: Camera,
    pub size: [f32; 2],
    /// Inquadra da sé finché l'utente non muove la vista.
    pub(super) auto_fit: bool,
    /// Nodi senza posizione salvata: si comunicano all'app quando la disposizione si assesta.
    unsaved: Vec<usize>,
    pub selected: Vec<bool>,
    /// Etichette accorciate per il disegno (calcolate una volta).
    pub short: Vec<SharedString>,
    /// Lunghezze in caratteri di `short` e dell'etichetta intera (ingombro per evitare le collisioni).
    short_len: Vec<u16>,
    full_len: Vec<u16>,
    pub(super) label_metrics: Metrics,
    pub(super) drag: Drag,
    pub events: Vec<NetEvent>,
}

fn short_label(s: &SharedString) -> SharedString {
    ellipsize(s, SHORT_CHARS).map_or_else(|| s.clone(), Into::into)
}

impl Default for NetState {
    fn default() -> Self {
        Self::new(Vec::new(), &[])
    }
}

impl NetState {
    pub fn new(nodes: Vec<NetNode>, edges: &[NetEdge]) -> Self {
        let mut s = Self {
            src_nodes: nodes,
            src_edges: edges.to_vec(),
            collapsed: BTreeSet::new(),
            names: HashMap::new(),
            mode: NetMode::Stable,
            nodes: Vec::new(),
            index: HashMap::new(),
            layout: ForceLayout::new(&[], &[]),
            pos: Vec::new(),
            target: Vec::new(),
            from: Vec::new(),
            anim: None,
            rings: Vec::new(),
            tiers: Vec::new(),
            tier_names: Vec::new(),
            path_ids: Vec::new(),
            isolate: false,
            query: String::new(),
            step: Vec::new(),
            keep: Vec::new(),
            hit: Vec::new(),
            minimap: false,
            sup: Vec::new(),
            agg: Vec::new(),
            flows: Vec::new(),
            scene: Scene::default(),
            cam: Camera::default(),
            size: [0.; 2],
            auto_fit: true,
            unsaved: Vec::new(),
            selected: Vec::new(),
            short: Vec::new(),
            short_len: Vec::new(),
            full_len: Vec::new(),
            label_metrics: Metrics::default(),
            drag: Drag::None,
            events: Vec::new(),
        };
        s.rebuild();
        s
    }

    /// Nuovi dati: i nodi già presenti senza posizione salvata prendono quella attuale (la mappa mentale non si
    /// rimescola: la disposizione diventa incrementale) e la vista resta dov'è se l'utente l'ha mossa.
    pub fn replace(&mut self, nodes: Vec<NetNode>, edges: &[NetEdge]) {
        self.src_nodes = nodes;
        self.src_edges = edges.to_vec();
        let hovered = self.scene.hovered().is_some();
        self.rebuild();
        // La scena nuova non ha un nodo sotto il mouse: un fumetto dell'app non deve restare.
        if hovered {
            self.events.push(NetEvent::Hover(None));
        }
    }

    pub fn mode(&self) -> &NetMode {
        &self.mode
    }

    /// Cambia modo: le posizioni si animano verso la nuova geometria (o verso la disposizione stabile) e la vista si
    /// riadatta.
    pub fn set_mode(&mut self, mode: NetMode) {
        if mode == self.mode {
            return;
        }
        self.mode = mode;
        self.from = self.pos.clone();
        self.retarget();
        self.auto_fit = true;
    }

    /// Nome mostrato sul super-nodo del gruppo.
    pub fn set_group_name(&mut self, group: u32, name: SharedString) {
        self.names.insert(group, name);
        self.rebuild();
    }

    pub fn is_collapsed(&self, group: u32) -> bool {
        self.collapsed.contains(&group)
    }

    /// Chiude o apre un gruppo (nessun evento: lo decide l'app).
    pub fn set_collapsed(&mut self, group: u32, on: bool) {
        if on == self.collapsed.contains(&group) {
            return;
        }
        if on { self.collapsed.insert(group) } else { self.collapsed.remove(&group) };
        self.rebuild();
    }

    /// Gesto: chiude o apre il gruppo e lo dice all'app.
    pub(super) fn toggle_group(&mut self, group: u32) {
        self.set_collapsed(group, !self.collapsed.contains(&group));
        self.events.push(NetEvent::ToggleGroup(group.to_string().into()));
    }

    /// Ricostruisce il grafo mostrato da dati, gruppi chiusi e modo, tenendo le posizioni dei nodi che restano.
    fn rebuild(&mut self) {
        let held = self.held_node();
        let selected: Vec<SharedString> = self.nodes.iter().zip(&self.selected).filter(|(_, s)| **s).map(|(n, _)| n.id.clone()).collect();
        let known: HashMap<SharedString, [f32; 2]> = self.nodes.iter().zip(self.layout.positions()).map(|(n, p)| (n.id.clone(), *p)).collect();
        let shown: HashMap<SharedString, [f32; 2]> = if matches!(self.mode, NetMode::Stable) { HashMap::new() } else { self.nodes.iter().zip(&self.pos).map(|(n, p)| (n.id.clone(), *p)).collect() };
        let mut d = group::collapse(&self.src_nodes, &self.src_edges, &self.collapsed, &self.names);
        for (n, &sup) in d.nodes.iter_mut().zip(&d.sup) {
            if n.pos.is_none() {
                n.pos = group::seed_pos(n, sup, &self.src_nodes, &known);
            }
        }
        let mut index = HashMap::with_capacity(d.nodes.len());
        for (i, n) in d.nodes.iter().enumerate() {
            index.entry(n.id.clone()).or_insert(i);
        }
        let mut seen = HashSet::new();
        let (mut links, mut specs, mut weights, mut agg, mut flows) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (e, &count) in d.edges.iter().zip(&d.counts) {
            let (Some(&a), Some(&b)) = (index.get(&e.from), index.get(&e.to)) else { continue };
            if a == b || !seen.insert((a, b)) {
                continue;
            }
            let style = e.style.min(STYLES - 1);
            // «Giù»: tratteggiato (stile 1); la lunghezza a riposo resta quella dello stile chiesto.
            let shown = if e.down { 1 } else { style };
            if count > 1 {
                agg.push((links.len() as u32, SharedString::from(count.to_string())));
            }
            flows.extend(super::rate::Flow::of(links.len() as u32, e));
            links.push(Link { from: a as u32, to: b as u32, style: shown, directed: e.directed });
            specs.push(EdgeSpec {
                from: a as u32,
                to: b as u32,
                rest: (80. - 8. * f32::from(style)) / e.weight.sqrt(),
                strength: (0.04 * e.weight).clamp(0.02, 0.12),
            });
            weights.push(e.weight);
        }
        let node_specs: Vec<NodeSpec> = d.nodes.iter().map(|n| NodeSpec { key: id_hash(&n.id), radius: n.size, group: n.group, pos: n.pos, pinned: n.pinned }).collect();
        self.layout = ForceLayout::new(&node_specs, &specs);
        let topo = Topo::new(d.nodes.iter().map(|n| n.size).collect(), links, &weights);
        self.scene = Scene::new(topo);
        self.pos = self.layout.positions().to_vec();
        self.scene.sync(&self.pos);
        self.unsaved = d.nodes.iter().enumerate().filter(|(i, n)| n.pos.is_none() && !d.sup[*i]).map(|(i, _)| i).collect();
        self.short = d.nodes.iter().map(|n| short_label(&n.label)).collect();
        self.short_len = self.short.iter().map(|t| t.chars().count().min(u16::MAX as usize) as u16).collect();
        self.full_len = d.nodes.iter().map(|n| n.label.chars().count().min(u16::MAX as usize) as u16).collect();
        self.selected = vec![false; d.nodes.len()];
        self.nodes = d.nodes;
        self.sup = d.sup;
        self.agg = agg;
        self.flows = flows;
        self.index = index;
        self.regrab(held);
        self.anim = None;
        self.set_selected(&selected);
        self.refresh_marks();
        if !matches!(self.mode, NetMode::Stable) {
            self.from = self.nodes.iter().zip(&self.pos).map(|(n, p)| shown.get(&n.id).copied().unwrap_or(*p)).collect();
            self.retarget();
        } else {
            self.target.clear();
            self.rings.clear();
            self.tiers.clear();
        }
        if self.auto_fit {
            self.fit();
        }
    }

    /// Calcola l'arrivo del modo geometrico e avvia l'animazione da `from`; in `Stable` l'arrivo è la disposizione.
    fn retarget(&mut self) {
        self.rings.clear();
        self.tiers.clear();
        let n = self.nodes.len();
        if n == 0 {
            return;
        }
        let keys: Vec<u64> = self.nodes.iter().map(|n| id_hash(&n.id)).collect();
        let dates: Vec<Option<f32>> = self.nodes.iter().map(|n| n.date).collect();
        let links: Vec<(u32, u32)> = self.scene.topo.links.iter().map(|l| (l.from, l.to)).collect();
        let levels: Vec<Option<u32>> = self.nodes.iter().map(|n| n.level).collect();
        let groups: Vec<u32> = self.nodes.iter().map(|n| n.group).collect();
        let g = Geo { keys: &keys, radius: &self.scene.topo.radius, dates: &dates, links: &links, levels: &levels, groups: &groups };
        self.target = match &self.mode {
            NetMode::Stable => Vec::new(),
            NetMode::Layered => modes::layered(&g),
            NetMode::Timeline => modes::timeline(&g),
            // Le coordinate dell'app; chi non le ha resta dove l'ha messo il seme (vicino ai vicini).
            NetMode::Fixed => self.nodes.iter().zip(self.layout.positions()).map(|(n, p)| n.pos.unwrap_or(*p)).collect(),
            NetMode::Tiers => {
                let t = tiers::tiers(&g);
                self.tiers = t.bands;
                t.pos
            }
            NetMode::Radial { focus } => {
                let hub = || self.scene.topo.rank.iter().position(|&r| r == 0).unwrap_or(0);
                let own = self.index.get(focus).copied();
                let grouped = || self.src_nodes.iter().find(|n| n.id == *focus).and_then(|n| self.index.get(&group::super_id(n.group)).copied());
                let r = modes::radial(&g, own.or_else(grouped).unwrap_or_else(hub));
                self.rings = r.rings;
                r.pos
            }
        };
        if self.from.len() != n {
            self.from = self.pos.clone();
        }
        self.anim = Some(0);
    }

    pub fn positions(&self) -> &[[f32; 2]] {
        &self.pos
    }

    /// Nessuna animazione in corso e disposizione assestata.
    pub fn is_rested(&mut self) -> bool {
        self.anim.is_none() && (!matches!(self.mode, NetMode::Stable) || self.layout.advance(0))
    }

    pub fn set_selected(&mut self, ids: &[SharedString]) {
        self.selected.iter_mut().for_each(|s| *s = false);
        for id in ids {
            if let Some(&i) = self.index.get(id) {
                self.selected[i] = true;
            }
        }
    }

    pub fn set_size(&mut self, size: [f32; 2]) {
        if size != self.size {
            self.size = size;
            if self.auto_fit {
                self.fit();
            }
        }
    }

    /// Inquadra tutto il grafo e riprende l'inquadratura automatica.
    pub fn fit(&mut self) {
        self.auto_fit = true;
        if self.size[0] > 0. {
            self.cam = Camera::fit_xy(&self.pos, self.size, fit_margin(self.size));
        }
    }


    /// Un fotogramma: in `Stable` la disposizione avanza di qualche passo (finché c'è tempo); se c'è un'animazione fra
    /// modi le posizioni mostrate fanno un passo verso l'arrivo. `true` se serve un altro fotogramma.
    pub fn tick(&mut self) -> bool {
        let stable = matches!(self.mode, NetMode::Stable);
        let mut changed = false;
        if stable && !self.layout.advance(0) {
            let t = Instant::now();
            for _ in 0..MAX_STEPS_PER_FRAME {
                if self.layout.advance(1) || t.elapsed().as_micros() >= FRAME_BUDGET_US {
                    break;
                }
            }
            self.pos.copy_from_slice(self.layout.positions());
            changed = true;
        }
        if let Some(step) = self.anim {
            let step = step + 1;
            let t = step.min(ANIM_FRAMES) as f32 / ANIM_FRAMES as f32;
            let e = t * t * (3. - 2. * t);
            let goal = if stable { self.layout.positions() } else { &self.target };
            for (i, p) in self.pos.iter_mut().enumerate() {
                *p = [self.from[i][0] + (goal[i][0] - self.from[i][0]) * e, self.from[i][1] + (goal[i][1] - self.from[i][1]) * e];
            }
            self.anim = (step < ANIM_FRAMES).then_some(step);
            changed = true;
        }
        if changed {
            self.scene.sync(&self.pos);
            if self.auto_fit {
                self.fit();
            }
        }
        if stable && self.anim.is_none() && self.layout.advance(0) && !self.unsaved.is_empty() {
            let pos = self.layout.positions();
            let moved = self.unsaved.drain(..).map(|i| (self.nodes[i].id.clone(), pos[i], self.nodes[i].pinned)).collect();
            self.events.push(NetEvent::Moved(moved));
        }
        self.anim.is_some() || (stable && !self.layout.advance(0))
    }

    pub(super) fn short_len(&self, i: u32) -> u16 {
        self.short_len[i as usize]
    }

    pub(super) fn full_len(&self, i: u32) -> u16 {
        self.full_len[i as usize]
    }

    /// Piano del fotogramma sulle posizioni e la vista correnti (`scene.plan`).
    pub fn prepare(&mut self) {
        let spec = Spec { short: &self.short_len, full: &self.full_len, selected: &self.selected, keep: &self.keep, metrics: self.label_metrics };
        self.scene.prepare(&self.pos, &self.cam, self.size, &spec);
    }

    fn hit(&mut self, local: [f32; 2]) -> Option<usize> {
        let w = self.cam.to_world(self.size, local);
        self.scene.hit(&self.pos, w, self.cam.zoom)
    }

    fn hover_to(&mut self, h: Option<usize>) {
        if self.scene.set_hover(h) {
            self.events.push(NetEvent::Hover(h.map(|i| self.nodes[i].id.clone())));
        }
    }

    pub fn wheel(&mut self, local: [f32; 2], lines: f32) {
        self.auto_fit = false;
        self.cam.zoom_at(self.size, local, 1.12f32.powf(lines));
    }

    pub fn press(&mut self, local: [f32; 2], clicks: usize) {
        self.press_with(local, clicks, false);
    }

    /// Come `press`; `shift` = maiuscole premute: un clic su un nodo chiude (o apre) il suo gruppo. Il doppio clic su
    /// un super-nodo apre il gruppo.
    pub fn press_with(&mut self, local: [f32; 2], clicks: usize, shift: bool) {
        if self.minimap && minimap::contains(&minimap::rect(self.size), local) {
            self.drag = Drag::Mini;
            self.center_from_minimap(local);
            return;
        }
        match self.hit(local) {
            Some(i) if shift || (clicks >= 2 && self.sup[i]) => self.toggle_group(self.nodes[i].group),
            Some(i) => {
                let open = clicks >= 2;
                if open {
                    self.events.push(NetEvent::Open(self.nodes[i].id.clone()));
                }
                self.drag = Drag::Node { i, down: local, moved: false, open };
            }
            None if clicks >= 2 => self.fit(),
            None => self.drag = Drag::Pan { last: local },
        }
    }

    /// Movimento del mouse; `pressed` = tasto sinistro premuto. Fuori da `Stable` i nodi non si trascinano.
    pub fn moved(&mut self, local: [f32; 2], pressed: bool) {
        let stable = matches!(self.mode, NetMode::Stable);
        match (&mut self.drag, pressed) {
            (Drag::Pan { last }, true) => {
                self.cam.pan[0] += local[0] - last[0];
                self.cam.pan[1] += local[1] - last[1];
                *last = local;
                self.auto_fit = false;
            }
            (Drag::Mini, true) => self.center_from_minimap(local),
            (Drag::Node { i, down, moved, .. }, true) => {
                if !stable || (!*moved && (local[0] - down[0]).hypot(local[1] - down[1]) < CLICK_SLOP) {
                    return;
                }
                *moved = true;
                let i = *i;
                let w = self.cam.to_world(self.size, local);
                self.layout.pin(i, w);
                self.nodes[i].pinned = true;
                self.pos.copy_from_slice(self.layout.positions());
                self.scene.sync(&self.pos);
            }
            _ => {
                self.drag = Drag::None;
                let h = if self.minimap && minimap::contains(&minimap::rect(self.size), local) { None } else { self.hit(local) };
                self.hover_to(h);
            }
        }
    }

    pub fn release(&mut self) {
        if let Drag::Node { i, moved, open, .. } = std::mem::replace(&mut self.drag, Drag::None) {
            if moved {
                if !self.sup[i] {
                    let p = self.layout.positions()[i];
                    self.events.push(NetEvent::Moved(vec![(self.nodes[i].id.clone(), p, true)]));
                }
            } else if !open {
                self.events.push(NetEvent::Select(vec![self.nodes[i].id.clone()]));
            }
        }
    }

    pub fn leave(&mut self) {
        if matches!(self.drag, Drag::None) {
            self.hover_to(None);
        }
    }

    /// Id del nodo sotto il mouse (il bersaglio di un menu contestuale).
    pub fn hovered_id(&self) -> Option<SharedString> {
        self.scene.hovered().map(|i| self.nodes[i].id.clone())
    }

    /// La vista si centra sul punto della minimappa e non si inquadra più da sola.
    fn center_from_minimap(&mut self, local: [f32; 2]) {
        if let Some(m) = minimap::Map::new(&self.pos, &minimap::rect(self.size)) {
            let w = m.to_world(local);
            self.cam.pan = [-w[0] * self.cam.zoom, -w[1] * self.cam.zoom];
            self.auto_fit = false;
        }
    }

    /// Centra la vista sul nodo `id` (almeno a scala 0,8) e smette di inquadrare da sola; `false` se non c'è.
    pub fn focus_node(&mut self, id: &SharedString) -> bool {
        let Some(&i) = self.index.get(id) else { return false };
        self.cam.zoom = self.cam.zoom.max(0.8);
        self.cam.pan = [-self.pos[i][0] * self.cam.zoom, -self.pos[i][1] * self.cam.zoom];
        self.auto_fit = false;
        true
    }

    /// Cammino: i nodi in ordine (passo 1, 2, …) e gli archi fra passi consecutivi si evidenziano; con `isolate` gli
    /// altri nodi e archi si attenuano. Un id sconosciuto salta il passo.
    pub fn set_path(&mut self, ids: &[SharedString], isolate: bool) {
        self.path_ids = ids.to_vec();
        self.isolate = isolate;
        self.refresh_marks();
    }

    /// Ricerca: i nodi la cui etichetta contiene `q` (maiuscole indifferenti) restano in evidenza con l'etichetta, gli
    /// altri si attenuano; testo vuoto = nessuna ricerca. Restituisce quanti ne trova.
    pub fn set_query(&mut self, q: &str) -> usize {
        self.query = q.trim().to_lowercase();
        self.refresh_marks();
        self.hit.iter().filter(|h| **h).count()
    }

    /// Id dei nodi trovati dalla ricerca, nell'ordine dei dati.
    pub fn matches(&self) -> Vec<SharedString> {
        self.nodes.iter().zip(&self.hit).filter(|(_, h)| **h).map(|(n, _)| n.id.clone()).collect()
    }

    /// Ricalcola da cammino e ricerca: passi, archi del cammino, nodi trovati, attenuati e con etichetta fissa.
    fn refresh_marks(&mut self) {
        let n = self.nodes.len();
        self.step = vec![0; n];
        for (k, id) in self.path_ids.iter().enumerate() {
            if let Some(&i) = self.index.get(id) {
                self.step[i] = (k + 1).min(u16::MAX as usize) as u16;
            }
        }
        let on_path = self.step.iter().any(|s| *s > 0);
        self.scene.path_link = if on_path {
            let seq: Vec<Option<usize>> = self.path_ids.iter().map(|id| self.index.get(id).copied()).collect();
            let pairs: HashSet<(u32, u32)> = seq.windows(2).filter_map(|w| Some((w[0]? as u32, w[1]? as u32))).collect();
            self.scene.topo.links.iter().map(|l| pairs.contains(&(l.from, l.to)) || pairs.contains(&(l.to, l.from))).collect()
        } else {
            Vec::new()
        };
        self.scene.isolate = self.isolate && on_path;
        self.hit = if self.query.is_empty() { vec![false; n] } else { self.nodes.iter().map(|nd| nd.label.to_lowercase().contains(&self.query)).collect() };
        let searching = !self.query.is_empty();
        self.scene.faded = (0..n).map(|i| (self.isolate && on_path && self.step[i] == 0) || (searching && !self.hit[i])).collect();
        self.keep = (0..n).map(|i| self.step[i] > 0 || self.hit[i]).collect();
    }
}
