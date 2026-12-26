//! Ispettore testuale per agenti (S-05): l'albero dei controlli di una finestra in JSON, senza leggere un PNG.
//!
//! Fonte scelta: un registro di Kosmos. L'albero di accessibilità di gpui (`Window::debug_a11y_tree_json`) esiste solo
//! quando un client AT-SPI attiva l'adapter (su Xvfb nessuno lo fa) e copre solo gli elementi con `.role(..)` (14 in
//! Kosmos); l'`inspector` di gpui chiede una feature che ricompila gpui e mostra un elemento scelto col mouse, non un
//! albero. Qui ogni componente dichiara il suo nodo con [`Inspect::probe`]: un figlio `canvas` assoluto grande quanto il
//! componente registra i bounds al prepaint. Senza [`set_active`] `probe` costa un `load` atomico e non alloca nulla.
//!
//! Limiti: solo i componenti strumentati (non i `div` delle app, non `select` né i controlli di gpui-component usati
//! direttamente); nessuna gerarchia (i nodi sono in ordine di disegno, il contenimento si ricava dai rettangoli);
//! `visible` dice se il nodo interseca la maschera di ritaglio, non se è coperto da un overlay. Un testo troncato o
//! ritagliato ([`texts`]) va al nodo più piccolo della stessa area di scorrimento che ne contiene l'inizio; `null` = non
//! misurato: nel nodo non c'è testo passato da [`text`] (campi di gpui-component, contenuto dell'app, componenti non
//! ancora portati), o è un contenitore (scheda, elenco, tabella, campo, gruppo) senza nessun testo tagliato.
//!
//! PIN e password non escono: un `Field` mascherato o rivelabile, e ciò che l'app mette in [`secret_area`].

use std::cell::RefCell;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui_kit::{AbsoluteLength, App, Bounds, ElementId, ParentElement, Pixels, Rems, SharedString, Styled, Window, canvas, point};

mod scroll;
mod secret;
mod text;

pub(crate) use scroll::{close as close_area, open as open_area};
pub use scroll::{Extent, ScrollAxis, ScrollInfo, scroll_area, tracked};
pub use secret::secret_area;
pub(crate) use text::{record as record_layout, record_block};
pub use text::{TextStyleInfo, styled, text};

static ACTIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    static NODES: RefCell<Vec<Node>> = const { RefCell::new(Vec::new()) };
    static TEXTS: RefCell<Vec<(TextInfo, Option<usize>)>> = const { RefCell::new(Vec::new()) };
}

/// Ruolo di un nodo, sul modello di ARIA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Checkbox,
    Switch,
    Tab,
    Toggle,
    ListItem,
    Card,
    Pill,
    Slider,
    TextInput,
    Heading,
    Alert,
    Link,
    Radio,
    RadioGroup,
    Combobox,
    SpinButton,
    Image,
    DropZone,
    /// Elenco (le voci sono `ListItem`); testo = etichetta dell'elenco, se c'è.
    List,
    /// Tabella; testo = etichetta (di default il numero di righe da `Labels`).
    Table,
    /// Titolo di colonna di una tabella.
    ColumnHeader,
    /// Etichetta di un campo con il suo controllo dentro (`LabeledField`): il controllo ne riceve `label` e `invalid`.
    Field,
}

impl Role {
    /// Il testo del nodo è il valore, non il nome: il nome viene dall'etichetta del campo (`Probe::label`).
    pub fn has_value(self) -> bool {
        matches!(self, Role::TextInput | Role::Combobox | Role::SpinButton | Role::Slider)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Button => "button",
            Role::Checkbox => "checkbox",
            Role::Switch => "switch",
            Role::Tab => "tab",
            Role::Toggle => "toggle",
            Role::ListItem => "listitem",
            Role::Card => "card",
            Role::Pill => "pill",
            Role::Slider => "slider",
            Role::TextInput => "textinput",
            Role::Heading => "heading",
            Role::Alert => "alert",
            Role::Link => "link",
            Role::Radio => "radio",
            Role::RadioGroup => "radiogroup",
            Role::Combobox => "combobox",
            Role::SpinButton => "spinbutton",
            Role::Image => "image",
            Role::DropZone => "dropzone",
            Role::List => "list",
            Role::Table => "table",
            Role::ColumnHeader => "columnheader",
            Role::Field => "field",
        }
    }
}

/// Ciò che un componente dichiara di sé; i bounds li aggiunge il prepaint.
#[derive(Clone, Debug)]
pub struct Probe {
    pub role: Role,
    pub id: Option<SharedString>,
    pub text: Option<SharedString>,
    pub focusable: bool,
    pub disabled: bool,
    pub selected: bool,
    /// Operazione in corso: il controllo è presente e a fuoco ma non risponde ai clic (`Button::loading`).
    pub busy: bool,
    pub checked: Option<bool>,
    /// Ha il focus della finestra (da tastiera o dal mouse).
    pub focused: bool,
    /// Si attiva o si modifica (clic, tastiera, scrittura): `scripts/albero.py` gli chiede focus, testo e bersaglio minimo.
    pub interactive: bool,
    /// Livello di un titolo (`Role::Heading`): 1 = titolo della pagina.
    pub level: Option<u8>,
    /// Nome accessibile quando `text` è un valore (campi): l'etichetta del `LabeledField` che lo contiene o il segnaposto.
    pub label: Option<SharedString>,
    /// Valore non valido (campo con errore).
    pub invalid: bool,
}

impl Probe {
    pub fn new(role: Role) -> Self {
        Self { role, id: None, text: None, focusable: false, disabled: false, selected: false, busy: false, checked: None, focused: false, interactive: false, level: None, label: None, invalid: false }
    }

    pub fn id<'a>(mut self, id: impl Into<Option<&'a ElementId>>) -> Self {
        self.id = id.into().map(|id| id.to_string().into());
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn focusable(mut self, f: bool) -> Self {
        self.focusable = f;
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    pub fn selected(mut self, s: bool) -> Self {
        self.selected = s;
        self
    }

    pub fn busy(mut self, b: bool) -> Self {
        self.busy = b;
        self
    }

    pub fn checked(mut self, c: bool) -> Self {
        self.checked = Some(c);
        self
    }

    pub fn focused(mut self, f: bool) -> Self {
        self.focused = f;
        self
    }

    pub fn interactive(mut self, i: bool) -> Self {
        self.interactive = i;
        self
    }

    pub fn level(mut self, l: u8) -> Self {
        self.level = Some(l);
        self
    }

    /// Nome accessibile; vuoto = nessuno.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        let l = l.into();
        self.label = (!l.is_empty()).then_some(l);
        self
    }

    pub fn invalid(mut self, i: bool) -> Self {
        self.invalid = i;
        self
    }
}

/// Un nodo registrato nell'ultimo fotogramma: bounds in px logici, coordinate della finestra.
#[derive(Clone, Debug)]
pub struct Node {
    pub probe: Probe,
    pub bounds: Bounds<Pixels>,
    pub visible: bool,
    /// Un testo del nodo ha puntini o righe perse; `None` = nessun testo misurato.
    pub truncated: Option<bool>,
    /// Un testo del nodo esce dal contenitore che lo ritaglia; `None` = nessun testo misurato.
    pub clipped: Option<bool>,
    /// L'area di scorrimento più vicina che lo contiene.
    pub scroll: Option<ScrollInfo>,
    area: Option<usize>,
}

/// Un testo misurato nell'ultimo fotogramma.
#[derive(Clone, Debug)]
pub struct TextInfo {
    /// L'originale, non quello accorciato.
    pub text: SharedString,
    pub bounds: Bounds<Pixels>,
    pub truncated: bool,
    pub clipped: bool,
    /// Interseca la maschera di ritaglio.
    pub visible: bool,
    pub style: TextStyleInfo,
    pub scroll: Option<ScrollInfo>,
}

fn record_text(info: TextInfo) {
    if !secret::hidden() {
        TEXTS.with_borrow_mut(|t| t.push((info, scroll::current())));
    }
}

/// Aggiunge a un elemento il suo nodo dell'albero; `f` gira solo se l'ispettore è attivo. Va chiamato dopo i bordi:
/// un figlio assoluto parte dentro il bordo, e il canvas ne esce di quanto è largo per avere il rettangolo esterno.
pub trait Inspect: ParentElement + Styled + Sized {
    fn probe(mut self, f: impl FnOnce() -> Probe) -> Self {
        if !is_active() {
            return self;
        }
        let mut probe = f();
        // Il nome di un controllo resta (serve a chi prova l'app), il contenuto mostrato o il valore no.
        if secret::hidden() && (!probe.interactive || probe.role.has_value()) {
            probe.text = None;
        }
        let b = &self.style().border_widths;
        let out = |e: Option<AbsoluteLength>| match e {
            Some(AbsoluteLength::Pixels(p)) => AbsoluteLength::Pixels(-p),
            Some(AbsoluteLength::Rems(r)) => AbsoluteLength::Rems(Rems(-r.0)),
            None => AbsoluteLength::Pixels(Pixels::ZERO),
        };
        let (top, right, bottom, left) = (out(b.top), out(b.right), out(b.bottom), out(b.left));
        self.child(
            canvas(
                move |bounds, window, _| {
                    let visible = window.content_mask().bounds.intersects(&bounds);
                    let area = scroll::current();
                    NODES.with_borrow_mut(|n| n.push(Node { probe, bounds, visible, truncated: None, clipped: None, scroll: None, area }));
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top(top)
            .right(right)
            .bottom(bottom)
            .left(left),
        )
    }
}

impl<T: ParentElement + Styled + Sized> Inspect for T {}

pub fn set_active(on: bool) {
    ACTIVE.store(on, Ordering::Relaxed);
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Svuota il registro: i nodi successivi sono quelli del prossimo fotogramma.
pub fn clear() {
    NODES.with_borrow_mut(Vec::clear);
    TEXTS.with_borrow_mut(Vec::clear);
    scroll::clear();
}

/// I testi disegnati nell'ultimo fotogramma da [`text`] e [`styled`], tagliati o no, anche fuori da ogni nodo.
pub fn texts() -> Vec<TextInfo> {
    TEXTS.with_borrow(|t| t.iter().map(|(info, area)| TextInfo { scroll: scroll::get(*area), ..info.clone() }).collect())
}

/// I nodi dell'ultimo fotogramma, con i controlli a valore ([`Role::has_value`]) collegati al `Role::Field` più piccolo che li contiene: senza nome
/// proprio ne prendono l'etichetta, e l'errore del campo li rende `invalid`.
pub fn nodes() -> Vec<Node> {
    let mut nodes = NODES.with_borrow(Clone::clone);
    link_fields(&mut nodes);
    for n in &mut nodes {
        n.scroll = scroll::get(n.area);
    }
    TEXTS.with_borrow(|t| link_texts(&mut nodes, t));
    nodes
}

fn link_texts(nodes: &mut [Node], texts: &[(TextInfo, Option<usize>)]) {
    for (t, area) in texts {
        let half = |v: Pixels| v.min(Pixels::from(2.0f32)) * 0.5;
        let start = Bounds::new(point(t.bounds.origin.x + half(t.bounds.size.width), t.bounds.origin.y + half(t.bounds.size.height)), Default::default());
        let size = |n: &&mut Node| f32::from(n.bounds.size.width) * f32::from(n.bounds.size.height);
        let Some(n) = nodes.iter_mut().filter(|n| n.area == *area && contains(&n.bounds, &start)).min_by(|a, b| size(a).total_cmp(&size(b))) else { continue };
        // Un contenitore ha anche testo che non passa di qui: può dire di sì, mai di no.
        let whole = !matches!(n.probe.role, Role::Card | Role::List | Role::Table | Role::Field | Role::RadioGroup | Role::DropZone);
        let mark = |old: Option<bool>, new: bool| (new || whole).then(|| old.unwrap_or(false) | new).or(old);
        n.truncated = mark(n.truncated, t.truncated);
        n.clipped = mark(n.clipped, t.clipped);
    }
}

fn link_fields(nodes: &mut [Node]) {
    let fields: Vec<(Bounds<Pixels>, Option<SharedString>, bool)> =
        nodes.iter().filter(|n| n.probe.role == Role::Field).map(|n| (n.bounds, n.probe.text.clone(), n.probe.invalid)).collect();
    if fields.is_empty() {
        return;
    }
    let area = |b: &Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
    for n in nodes.iter_mut().filter(|n| n.probe.role.has_value()) {
        let Some((_, text, invalid)) = fields.iter().filter(|(b, ..)| contains(b, &n.bounds)).min_by(|a, b| area(&a.0).total_cmp(&area(&b.0))) else { continue };
        if n.probe.label.is_none() {
            n.probe.label = text.clone();
        }
        n.probe.invalid |= invalid;
    }
}

fn contains(outer: &Bounds<Pixels>, inner: &Bounds<Pixels>) -> bool {
    outer.origin.x <= inner.origin.x
        && outer.origin.y <= inner.origin.y
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height
}

/// Il registro in JSON: `{"viewport":{w,h},"min_target":px,"nodes":[{id,role,text,label,level,bounds:{x,y,w,h},visible,
/// interactive,focusable,disabled,selected,busy,checked,focused,invalid,truncated,clipped,scroll:{id,axis,visible:{w,h},
/// total:{w,h}}}],"texts":[{text,bounds,truncated,clipped,scroll}],"all_texts":[{text,bounds,truncated,clipped,visible,
/// style:{family,size,line_height,weight,italic,color},scroll}]}`; `texts` elenca solo i testi troncati o ritagliati,
/// `all_texts` tutti quelli misurati, `min_target` = `Controls::min_target` del tema.
pub fn to_json(viewport: gpui_kit::Size<Pixels>, min_target: Pixels) -> String {
    let mut s = format!(
        "{{\n\"viewport\": {{\"w\": {}, \"h\": {}}},\n\"min_target\": {},\n\"nodes\": [",
        f32::from(viewport.width),
        f32::from(viewport.height),
        f32::from(min_target)
    );
    for (i, n) in nodes().iter().enumerate() {
        let p = &n.probe;
        let b = n.bounds;
        let _ = write!(
            s,
            "{}\n  {{\"id\": {}, \"role\": \"{}\", \"text\": {}, \"label\": {}, \"level\": {}, \"bounds\": {{\"x\": {:.1}, \"y\": {:.1}, \"w\": {:.1}, \"h\": {:.1}}}, \"visible\": {}, \"interactive\": {}, \"focusable\": {}, \"disabled\": {}, \"selected\": {}, \"busy\": {}, \"checked\": {}, \"focused\": {}, \"invalid\": {}, \"truncated\": {}, \"clipped\": {}, \"scroll\": {}}}",
            if i == 0 { "" } else { "," },
            json_str(p.id.as_deref()),
            p.role.as_str(),
            json_str(p.text.as_deref()),
            json_str(p.label.as_deref()),
            p.level.map_or_else(|| "null".to_string(), |l| l.to_string()),
            f32::from(b.origin.x),
            f32::from(b.origin.y),
            f32::from(b.size.width),
            f32::from(b.size.height),
            n.visible,
            p.interactive,
            p.focusable,
            p.disabled,
            p.selected,
            p.busy,
            p.checked.map_or("null", |c| if c { "true" } else { "false" }),
            p.focused,
            p.invalid,
            json_flag(n.truncated),
            json_flag(n.clipped),
            json_scroll(n.scroll.as_ref()),
        );
    }
    s.push_str("\n],\n\"texts\": [");
    let texts = texts();
    for (i, t) in texts.iter().filter(|t| t.truncated || t.clipped).enumerate() {
        let _ = write!(
            s,
            "{}\n  {{\"text\": {}, \"bounds\": {}, \"truncated\": {}, \"clipped\": {}, \"scroll\": {}}}",
            if i == 0 { "" } else { "," },
            json_str(Some(&t.text)),
            json_bounds(t.bounds),
            t.truncated,
            t.clipped,
            json_scroll(t.scroll.as_ref()),
        );
    }
    s.push_str("\n],\n\"all_texts\": [");
    for (i, t) in texts.iter().enumerate() {
        let _ = write!(
            s,
            "{}\n  {{\"text\": {}, \"bounds\": {}, \"truncated\": {}, \"clipped\": {}, \"visible\": {}, \"style\": {}, \"scroll\": {}}}",
            if i == 0 { "" } else { "," },
            json_str(Some(&t.text)),
            json_bounds(t.bounds),
            t.truncated,
            t.clipped,
            t.visible,
            t.style.json(),
            json_scroll(t.scroll.as_ref()),
        );
    }
    s.push_str("\n]\n}\n");
    s
}

fn json_flag(v: Option<bool>) -> &'static str {
    v.map_or("null", |v| if v { "true" } else { "false" })
}

fn json_bounds(b: Bounds<Pixels>) -> String {
    format!("{{\"x\": {:.1}, \"y\": {:.1}, \"w\": {:.1}, \"h\": {:.1}}}", f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height))
}

fn json_scroll(v: Option<&ScrollInfo>) -> String {
    let Some(v) = v else { return "null".into() };
    let size = |s: gpui_kit::Size<Pixels>| format!("{{\"w\": {:.1}, \"h\": {:.1}}}", f32::from(s.width), f32::from(s.height));
    format!(
        "{{\"id\": {}, \"axis\": \"{}\", \"visible\": {}, \"total\": {}}}",
        json_str(Some(&v.id)),
        v.axis.as_str(),
        size(v.visible),
        v.total.map_or_else(|| "null".to_string(), size),
    )
}

fn json_str(v: Option<&str>) -> String {
    let Some(v) = v else { return "null".into() };
    let mut s = String::with_capacity(v.len() + 2);
    s.push('"');
    for c in v.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// Negli esempi: con `KOSMOS_DUMP_TREE=<file.json>` attiva l'ispettore e, a finestra ferma (1 s dopo l'apertura, le
/// animazioni d'ingresso durano meno), scrive l'albero di un fotogramma intero nel file.
pub fn dump_on_env(window: &mut Window, cx: &mut App) {
    let Some(path) = std::env::var_os("KOSMOS_DUMP_TREE") else { return };
    set_active(true);
    window.refresh();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let _ = cx.update(|window, _| {
                // Il primo callback gira prima del disegno del fotogramma N, il secondo prima di N+1: in mezzo un solo disegno.
                window.on_next_frame(move |window, _| {
                    clear();
                    window.refresh();
                    window.on_next_frame(move |window, cx| {
                        let n = NODES.with_borrow(Vec::len);
                        let min_target = crate::Kosmos::get(cx).theme.controls.min_target;
                        match std::fs::write(&path, to_json(window.viewport_size(), min_target)) {
                            Ok(()) => eprintln!("[kosmos] albero: {n} nodi in {}", path.to_string_lossy()),
                            Err(e) => eprintln!("[kosmos] albero non scritto in {}: {e}", path.to_string_lossy()),
                        }
                    });
                });
                window.refresh();
            });
        })
        .detach();
}
