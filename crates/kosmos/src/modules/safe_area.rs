//! Margini sicuri (tacche, angoli, barre di sistema, tastiera a schermo): li dà l'app, per finestra, e li cambia quando
//! vuole. [`SafeArea`] tiene il contenuto dentro lasciando il fondo a tutto schermo; gli overlay di Kosmos (foglio dal
//! basso, sheet laterale, toast, dialog) li leggono da sé. A margini zero la resa è quella senza margini.

use std::cell::Cell;
use std::collections::HashMap;

use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Default)]
struct Insets(HashMap<WindowId, Edges<Pixels>>);

impl Global for Insets {}

/// Margini sicuri di `window`, in pixel logici. Ridisegna la finestra solo se cambiano.
pub fn set_safe_insets(insets: Edges<Pixels>, window: &mut Window, cx: &mut App) {
    let id = window.window_handle().window_id();
    if cx.default_global::<Insets>().0.insert(id, insets).unwrap_or_default() != insets {
        window.refresh();
    }
}

/// I margini dati con [`set_safe_insets`]; zero se l'app non ne ha dati.
pub fn safe_insets(window: &Window, cx: &App) -> Edges<Pixels> {
    let id = window.window_handle().window_id();
    cx.try_global::<Insets>().and_then(|i| i.0.get(&id)).copied().unwrap_or_default()
}

thread_local! {
    /// Quante `SafeArea` stanno componendo il sottoalbero in corso: una interna non somma i margini una seconda volta.
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

fn inside<R>(f: impl FnOnce() -> R) -> R {
    DEPTH.set(DEPTH.get() + 1);
    let out = f();
    DEPTH.set(DEPTH.get() - 1);
    out
}

/// Contenitore che rientra il contenuto dei margini sicuri della finestra. Si veste come un `div`: il fondo dato qui
/// copre tutto, margini compresi. Il padding è quello dei margini: un padding proprio va sul figlio. Annidata in
/// un'altra `SafeArea` non aggiunge niente.
/// `SafeArea::new().size_full().bg(p.bg).child(vista)`, con `set_safe_insets(..)` quando cambiano.
pub struct SafeArea {
    base: Div,
}

impl SafeArea {
    pub fn new() -> Self {
        Self { base: div() }
    }

    /// Riempie il genitore (`size_full`) disponendo i figli in colonna flessibile.
    pub fn fill(mut self) -> Self {
        self.base = self.base.size_full().flex().flex_col();
        self
    }
}

impl Default for SafeArea {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for SafeArea {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for SafeArea {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl ParentElement for SafeArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl IntoElement for SafeArea {
    type Element = SafeAreaElement;

    fn into_element(self) -> SafeAreaElement {
        SafeAreaElement { area: Some(self), inner: None }
    }
}

/// L'elemento di [`SafeArea`]: segna il sottoalbero mentre lo impagina e lo disegna (le viste in cache impaginano in
/// `prepaint`).
#[doc(hidden)]
pub struct SafeAreaElement {
    area: Option<SafeArea>,
    inner: Option<AnyElement>,
}

impl Element for SafeAreaElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let Some(SafeArea { mut base }) = self.area.take() else {
            return (window.request_layout(Style::default(), [], cx), ());
        };
        if DEPTH.get() == 0 {
            let i = safe_insets(window, cx);
            base = base.pt(i.top).pr(i.right).pb(i.bottom).pl(i.left);
        }
        let mut inner = base.into_any_element();
        let layout = inside(|| inner.request_layout(window, cx));
        self.inner = Some(inner);
        (layout, ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        if let Some(inner) = &mut self.inner {
            inside(|| inner.prepaint(window, cx));
        }
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        if let Some(inner) = &mut self.inner {
            inside(|| inner.paint(window, cx));
        }
    }
}
