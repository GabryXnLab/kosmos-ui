//! Un gruppo, una fermata (CONTRATTI §C4): schede, segmenti, chip, voci di rail e dock, righe di lista hanno una sola
//! fermata di Tab e si percorrono con le frecce, Home e Fine. Lo schema è quello di `Tabs` di gpui-base (tabs.rs:356,
//! :389): un registro per gruppo che i controlli riempiono mentre si disegnano, una fermata scelta fra loro (quello a
//! fuoco, poi il selezionato, poi l'ultimo percorso, poi il primo abilitato) e le frecce sul contenitore. Qui vale per
//! ogni [`Control`](super::Control) che entra con `.roving()`, non solo per le schede.
//!
//! Due modi di entrare: un componente che costruisce i controlli da sé li costruisce dentro [`FocusGroup::within`];
//! uno che riceve figli già pronti (la `Rail` con le `NavItem`, un elenco di `ListRow`) li vede registrarsi mentre il
//! gruppo li impagina.

use std::{cell::RefCell, rc::Rc};

use gpui_kit::prelude::*;
use gpui_kit::*;

struct Entry {
    handle: FocusHandle,
    selected: bool,
    disabled: bool,
}

#[derive(Default)]
struct Registry {
    entries: Vec<Entry>,
    stop: Option<FocusHandle>,
    /// L'ultimo controllo visto a fuoco e il suo posto: se sparisce, il fuoco passa a chi ne prende il posto.
    last: Option<(FocusHandle, usize)>,
    /// `last` mancava già al disegno precedente senza che il fuoco si perdesse: vive in un altro gruppo.
    gone: bool,
    _lost: Option<Subscription>,
}

type Shared = Rc<RefCell<Registry>>;

thread_local! {
    static STACK: RefCell<Vec<Shared>> = const { RefCell::new(Vec::new()) };
}

/// Un controllo che si disegna dentro un gruppo vi si registra; restituisce se è la fermata di Tab (`None` fuori da un gruppo).
pub(super) fn join(handle: &FocusHandle, selected: bool, disabled: bool) -> Option<bool> {
    let registry = STACK.with(|s| s.borrow().last().cloned())?;
    let mut r = registry.borrow_mut();
    if !r.entries.iter().any(|e| &e.handle == handle) {
        r.entries.push(Entry { handle: handle.clone(), selected, disabled });
    }
    Some(!disabled && r.stop.as_ref() == Some(handle))
}

fn with_scope<R>(registry: &Shared, f: impl FnOnce() -> R) -> R {
    STACK.with(|s| s.borrow_mut().push(registry.clone()));
    let out = f();
    STACK.with(|s| s.borrow_mut().pop());
    out
}

/// Le frecce che muovono il focus nel gruppo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupArrows {
    /// ← e → (schede, segmenti, dock).
    #[default]
    Horizontal,
    /// ↑ e ↓ (rail, liste, menu).
    Vertical,
    /// Tutte e quattro: un gruppo che va a capo (chip).
    Both,
    /// Nessuna: il gruppo dà solo la fermata unica di Tab, le frecce le gestisce il proprietario (`MasterDetail`).
    None,
}

/// Contenitore «un gruppo, una fermata» per controlli di Kosmos: Tab entra sul selezionato (o sull'ultimo percorso, o
/// sul primo) ed esce con una pressione; frecce, Home e Fine muovono il focus dentro, a giro, saltando i disabilitati.
/// Muovere il focus non seleziona: Invio o Spazio attivano. Si veste come un `div`.
/// `FocusGroup::new("risultati").vertical().flex().flex_col().children(righe)` con righe [`ListRow`](crate::ListRow).
pub struct FocusGroup {
    id: ElementId,
    base: Stateful<Div>,
    arrows: GroupArrows,
    registry: Option<Shared>,
}

impl FocusGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self { base: div().id(id.clone()), id, arrows: GroupArrows::Horizontal, registry: None }
    }

    /// ↑ e ↓ invece di ← e →.
    pub fn vertical(mut self) -> Self {
        self.arrows = GroupArrows::Vertical;
        self
    }

    /// Tutte le frecce: per i gruppi che vanno a capo.
    pub fn wrapping(mut self) -> Self {
        self.arrows = GroupArrows::Both;
        self
    }

    /// Solo la fermata unica di Tab: frecce, Home e Fine restano al proprietario del gruppo.
    pub(crate) fn no_arrows(mut self) -> Self {
        self.arrows = GroupArrows::None;
        self
    }

    /// Per i componenti che costruiscono i controlli nel proprio `render`: i `Control::roving()` creati in `f` entrano
    /// nel gruppo. Va chiamato una volta per fotogramma, prima di aggiungere i figli.
    pub(crate) fn within<R>(&mut self, window: &mut Window, cx: &mut App, f: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let registry = self.registry(window, cx);
        with_scope(&registry, || f(window, cx))
    }

    /// Come [`within`](Self::within) per chi ha bisogno del proprio `Context` nel corpo: i controlli `roving()` creati
    /// finché la guardia vive entrano nel gruppo.
    pub(crate) fn enter(&mut self, window: &mut Window, cx: &mut App) -> ScopeGuard {
        let registry = self.registry(window, cx);
        STACK.with(|s| s.borrow_mut().push(registry));
        ScopeGuard
    }

    fn registry(&mut self, window: &mut Window, cx: &mut App) -> Shared {
        if let Some(r) = &self.registry {
            return r.clone();
        }
        let r = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "group".into()), cx, |window, cx| {
            let r = Shared::default();
            r.borrow_mut()._lost = Some(cx.on_focus_lost(window, |r: &mut Shared, window, cx| refocus(r, window, cx)));
            r
        }).read(cx).clone();
        r.borrow_mut().entries.clear();
        self.registry = Some(r.clone());
        r
    }
}

/// Guardia di [`FocusGroup::enter`]: all'uscita il gruppo smette di accogliere controlli.
pub(crate) struct ScopeGuard;

impl Drop for ScopeGuard {
    fn drop(&mut self) {
        STACK.with(|s| s.borrow_mut().pop());
    }
}

impl Styled for FocusGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for FocusGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl InteractiveElement for FocusGroup {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for FocusGroup {}

impl IntoElement for FocusGroup {
    type Element = Scope;

    fn into_element(self) -> Scope {
        Scope { group: Some(self), registry: None, inner: None }
    }
}

/// L'elemento del gruppo: pubblica il registro mentre i figli si impaginano e sceglie la fermata prima di disegnarli.
#[doc(hidden)]
pub struct Scope {
    group: Option<FocusGroup>,
    registry: Option<Shared>,
    inner: Option<AnyElement>,
}

impl Element for Scope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let Some(mut group) = self.group.take() else {
            return (window.request_layout(Style::default(), [], cx), ());
        };
        let registry = group.registry(window, cx);
        let arrows = group.arrows;
        let keys = registry.clone();
        let mut inner = group.base.on_key_down(move |e, w, cx| on_key(&keys, arrows, e, w, cx)).into_any_element();
        let layout = with_scope(&registry, || inner.request_layout(window, cx));
        self.registry = Some(registry);
        self.inner = Some(inner);
        (layout, ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        if let Some(r) = &self.registry {
            sync_stop(r, window);
        }
        if let Some(inner) = &mut self.inner {
            inner.prepaint(window, cx);
        }
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        if let Some(inner) = &mut self.inner {
            inner.paint(window, cx);
        }
    }
}

/// La fermata: il controllo a fuoco, poi il selezionato, poi l'ultima fermata, poi il primo abilitato. I controlli la
/// leggono al disegno successivo: se cambia, si ridisegna.
fn sync_stop(registry: &Shared, window: &mut Window) {
    let mut r = registry.borrow_mut();
    if let Some(i) = r.entries.iter().position(|e| e.handle.is_focused(window)) {
        r.last = Some((r.entries[i].handle.clone(), i));
    }
    // La perdita del fuoco arriva con il primo disegno senza il controllo: dopo, il gruppo non lo reclama più.
    let missing = r.last.as_ref().is_some_and(|(h, _)| !r.entries.iter().any(|e| &e.handle == h));
    if missing && r.gone {
        r.last = None;
    }
    r.gone = missing;
    let stop = {
        let find = |f: &dyn Fn(&Entry) -> bool| r.entries.iter().filter(|e| !e.disabled).find(|e| f(e)).map(|e| e.handle.clone());
        find(&|e| e.handle.is_focused(window))
            .or_else(|| find(&|e| e.selected))
            .or_else(|| r.stop.clone().filter(|s| r.entries.iter().any(|e| !e.disabled && &e.handle == s)))
            .or_else(|| find(&|_| true))
    };
    if stop != r.stop {
        r.stop = stop;
        window.refresh();
    }
}

/// Il controllo a fuoco non c'è più (riga o carta tolta dall'app): il fuoco passa a quello che ne ha preso il posto, o
/// all'ultimo, altrimenti la tastiera resterebbe muta. Un controllo passato a un altro gruppo non ha perso il fuoco.
fn refocus(registry: &Shared, window: &mut Window, cx: &mut App) {
    let next = {
        let r = registry.borrow();
        let Some((lost, at)) = r.last.as_ref().filter(|(h, _)| window.focused(cx).as_ref() == Some(h)) else { return };
        if r.entries.iter().any(|e| &e.handle == lost) {
            return;
        }
        let at = (*at).min(r.entries.len());
        let (before, after) = r.entries.split_at(at);
        after.iter().find(|e| !e.disabled).or_else(|| before.iter().rev().find(|e| !e.disabled)).map(|e| e.handle.clone())
    };
    if let Some(h) = next {
        window.focus(&h, cx);
    }
}

enum Step {
    Next,
    Previous,
    First,
    Last,
}

fn on_key(registry: &Shared, arrows: GroupArrows, e: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    if e.keystroke.modifiers.modified() || arrows == GroupArrows::None {
        return;
    }
    let horizontal = arrows != GroupArrows::Vertical;
    let vertical = arrows != GroupArrows::Horizontal;
    let step = match e.keystroke.key.as_str() {
        "left" if horizontal => Step::Previous,
        "right" if horizontal => Step::Next,
        "up" if vertical => Step::Previous,
        "down" if vertical => Step::Next,
        "home" => Step::First,
        "end" => Step::Last,
        _ => return,
    };
    let target = {
        let r = registry.borrow();
        let Some(current) = r.entries.iter().position(|e| e.handle.is_focused(window)) else {
            return;
        };
        let enabled: Vec<usize> = (0..r.entries.len()).filter(|&i| !r.entries[i].disabled).collect();
        let (Some(&first), Some(&last)) = (enabled.first(), enabled.last()) else {
            return;
        };
        let ix = match step {
            Step::First => first,
            Step::Last => last,
            Step::Next => enabled.iter().copied().find(|&i| i > current).unwrap_or(first),
            Step::Previous => enabled.iter().rev().copied().find(|&i| i < current).unwrap_or(last),
        };
        r.entries[ix].handle.clone()
    };
    window.focus(&target, cx);
    registry.borrow_mut().stop = Some(target);
    window.refresh();
    cx.stop_propagation();
}
