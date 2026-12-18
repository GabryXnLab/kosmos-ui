//! Dati e eventi di `NetGraph`: il componente non sa cosa siano «equazione» o «richiede»; `shape` e `style` sono
//! indici nella legenda, `tone` il colore, `group` il raggruppamento che la disposizione tiene vicino.

use gpui_kit::SharedString;

use super::rate::LinkRate;
use crate::Tone;

/// Forme dei nodi disegnabili (l'indice `shape` si riduce modulo questo numero) e stili d'arco (idem).
pub const SHAPES: u8 = 4;
pub const STYLES: u8 = 4;

/// Raggio di un nodo che non lo specifica (px alla scala 1).
pub const DEFAULT_RADIUS: f32 = 7.;

#[derive(Clone, Debug)]
pub struct NetNode {
    pub id: SharedString,
    pub label: SharedString,
    pub shape: u8,
    pub tone: Tone,
    /// Raggio in px alla scala 1.
    pub size: f32,
    /// Arco di avanzamento 0..1 attorno al nodo (padronanza); `None` = ignoto, nessun arco.
    pub ring: Option<f32>,
    /// Fantasma: esiste solo come riferimento (bordo tratteggiato, nessun riempimento).
    pub ghost: bool,
    pub group: u32,
    /// Posizione salvata dall'app (diventa l'ancora del nodo).
    pub pos: Option<[f32; 2]>,
    pub pinned: bool,
    /// Posizione sull'asse del modo `Timeline` (giorni, anni: l'unità la sceglie l'app); `None` = senza data.
    pub date: Option<f32>,
    /// Colore dell'arco di avanzamento (`ring`); senza, `highlight`. L'app lo sceglie per fascia (superato, quasi, fragile).
    pub ring_tone: Option<Tone>,
    /// Frontiera (pronto da imparare): doppio anello `accent` attorno al nodo.
    pub frontier: bool,
    /// Livello del nodo nel modo `Tiers` (0 = in alto); senza, quello che ricavano gli archi.
    pub level: Option<u32>,
    /// Distintivo in alto a destra del nodo (stato o conteggio).
    pub badge: Option<NetBadge>,
}

/// Distintivo di un nodo: un testo corto (conteggio, sigla di stato) nel colore del tono; testo vuoto = solo un punto.
#[derive(Clone, Debug, PartialEq)]
pub struct NetBadge {
    pub text: SharedString,
    pub tone: Tone,
}

impl NetBadge {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into(), tone: Tone::Accent }
    }

    /// Solo un punto colorato (stato senza testo).
    pub fn dot(tone: Tone) -> Self {
        Self { text: SharedString::default(), tone }
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }
}

impl NetNode {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), shape: 0, tone: Tone::Neutral, size: DEFAULT_RADIUS, ring: None, ghost: false, group: 0, pos: None, pinned: false, date: None, ring_tone: None, frontier: false, level: None, badge: None }
    }

    pub fn shape(mut self, s: u8) -> Self {
        self.shape = s;
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    pub fn size(mut self, r: f32) -> Self {
        self.size = if r.is_finite() { r.clamp(2., 40.) } else { DEFAULT_RADIUS };
        self
    }

    pub fn ring(mut self, v: impl Into<Option<f32>>) -> Self {
        self.ring = v.into().filter(|v| v.is_finite()).map(|v| v.clamp(0., 1.));
        self
    }

    pub fn ghost(mut self, g: bool) -> Self {
        self.ghost = g;
        self
    }

    pub fn group(mut self, g: u32) -> Self {
        self.group = g;
        self
    }

    pub fn pos(mut self, p: impl Into<Option<[f32; 2]>>) -> Self {
        self.pos = p.into().filter(|p| p[0].is_finite() && p[1].is_finite());
        self
    }

    pub fn date(mut self, d: impl Into<Option<f32>>) -> Self {
        self.date = d.into().filter(|d| d.is_finite());
        self
    }

    pub fn ring_tone(mut self, t: impl Into<Option<Tone>>) -> Self {
        self.ring_tone = t.into();
        self
    }

    pub fn frontier(mut self, f: bool) -> Self {
        self.frontier = f;
        self
    }

    pub fn level(mut self, l: impl Into<Option<u32>>) -> Self {
        self.level = l.into();
        self
    }

    pub fn pinned(mut self, p: bool) -> Self {
        self.pinned = p;
        self
    }

    pub fn badge(mut self, b: impl Into<Option<NetBadge>>) -> Self {
        self.badge = b.into();
        self
    }
}

/// Arco fra due nodi per id; un id che non esiste, un arco su se stesso e i doppioni si ignorano.
#[derive(Clone, Debug)]
pub struct NetEdge {
    pub from: SharedString,
    pub to: SharedString,
    pub style: u8,
    pub weight: f32,
    pub directed: bool,
    /// Flusso animato da `from` a `to`: intensità 0..1 (1-3 impulsi in viaggio); `None` = arco fermo. Con il movimento
    /// ridotto gli impulsi restano fermi lungo l'arco.
    pub flow: Option<f32>,
    /// Misura in byte/s: densità e velocità degli impulsi ne derivano (`LinkLook`). `None` = ignota, l'arco non si muove.
    /// Ha la precedenza su `flow`.
    pub rate: Option<LinkRate>,
    /// Collegamento «giù»: tratteggiato, senza impulsi.
    pub down: bool,
}

impl NetEdge {
    pub fn new(from: impl Into<SharedString>, to: impl Into<SharedString>) -> Self {
        Self { from: from.into(), to: to.into(), style: 0, weight: 1., directed: false, flow: None, rate: None, down: false }
    }

    pub fn flow(mut self, intensity: impl Into<Option<f32>>) -> Self {
        self.flow = intensity.into().filter(|v| v.is_finite()).map(|v| v.clamp(0., 1.));
        self
    }

    pub fn rate(mut self, r: impl Into<Option<LinkRate>>) -> Self {
        self.rate = r.into();
        self
    }

    pub fn down(mut self, d: bool) -> Self {
        self.down = d;
        self
    }

    pub fn style(mut self, s: u8) -> Self {
        self.style = s;
        self
    }

    pub fn weight(mut self, w: f32) -> Self {
        self.weight = if w.is_finite() { w.clamp(0.1, 10.) } else { 1. };
        self
    }

    pub fn directed(mut self, d: bool) -> Self {
        self.directed = d;
        self
    }
}

/// Una voce di legenda: nome e, se l'app lo sa, quanti oggetti ci sono.
#[derive(Clone, Debug)]
pub struct LegendItem {
    pub label: SharedString,
    pub count: Option<usize>,
}

impl LegendItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), count: None }
    }

    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }
}

/// Legenda: l'indice di una voce è il `shape` (o lo `style`) che descrive.
#[derive(Clone, Debug, Default)]
pub struct NetLegend {
    pub shapes: Vec<LegendItem>,
    pub styles: Vec<LegendItem>,
}

/// Disposizione del grafo. `Stable` = a forze con posizioni salvate; gli altri sono geometrie calcolate (non si
/// trascinano né si salvano) e il passaggio fra modi anima le posizioni.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum NetMode {
    #[default]
    Stable,
    /// Anelli per distanza dall'oggetto `focus` (grafo locale); senza un fuoco valido, il nodo di peso maggiore.
    Radial { focus: SharedString },
    /// Livelli da sinistra a destra lungo gli archi (`graph_geom::layout`).
    Layered,
    /// x = `NetNode::date`.
    Timeline,
    /// Livelli dall'alto verso il basso (`NetNode::level`) e una corsia per gruppo, da sinistra a destra: l'albero delle
    /// conoscenze. I nomi dei livelli: `NetGraph::set_tier_names`.
    Tiers,
    /// Coordinate date dall'app (`NetNode::pos`, px del mondo): il componente non fa disposizione e un nodo nuovo non
    /// sposta gli altri. Un nodo senza `pos` va vicino ai suoi vicini (come in `Stable`). I nodi non si trascinano.
    Fixed,
}

/// Cosa il componente dice all'app; nessuna logica d'app dentro.
#[derive(Clone, Debug, PartialEq)]
pub enum NetEvent {
    /// Il mouse è sopra un nodo (`Some`) o è uscito (`None`).
    Hover(Option<SharedString>),
    /// Clic su un nodo: la selezione la tiene l'app (`NetGraph::set_selected`).
    Select(Vec<SharedString>),
    /// Doppio clic su un nodo.
    Open(SharedString),
    /// Posizioni da salvare `(id, posizione, fissato)`: il nodo trascinato (fissato) e, a fine disposizione, i nodi
    /// che non avevano una posizione salvata. Le persiste l'app.
    Moved(Vec<(SharedString, [f32; 2], bool)>),
    /// Un gruppo si è chiuso (in un super-nodo) o aperto: shift+clic su un nodo del gruppo, doppio clic sul super-nodo.
    /// Il componente lo applica da sé; l'evento serve all'app per ricordarlo. Porta il numero del gruppo.
    ToggleGroup(SharedString),
}

/// Cosa fa la rotella sul grafo. Il default è `Zoom` (grafo a pagina intera); in una pagina che scorre conviene `CtrlZoom`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NetWheel {
    /// Ogni scorrimento cambia la scala (e non arriva al contenitore).
    #[default]
    Zoom,
    /// Zoom solo con Ctrl (o Cmd); senza modificatori la rotella non cambia la scala e passa al `Scroll` genitore.
    CtrlZoom,
    /// La rotella non zooma mai e passa sempre al genitore.
    Off,
}

impl NetWheel {
    /// `true` se uno scorrimento con questi modificatori è uno zoom del grafo (e quindi non va al contenitore).
    pub fn zooms(self, ctrl_or_cmd: bool) -> bool {
        match self {
            NetWheel::Zoom => true,
            NetWheel::CtrlZoom => ctrl_or_cmd,
            NetWheel::Off => false,
        }
    }
}
