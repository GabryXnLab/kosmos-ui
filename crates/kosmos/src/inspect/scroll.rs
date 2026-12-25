//! Aree di scorrimento: chi scorre si dichiara con un involucro trasparente al layout, e i nodi e i testi disegnati
//! dentro ne portano id, verso ed estensione.

use std::cell::RefCell;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::is_active;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAxis {
    X,
    Y,
    Both,
}

impl ScrollAxis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Both => "both",
        }
    }
}

/// L'area di scorrimento più vicina che contiene un nodo.
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollInfo {
    pub id: SharedString,
    pub axis: ScrollAxis,
    pub visible: Size<Pixels>,
    /// `None`: l'area non ha uno stato da cui leggere l'estensione del contenuto.
    pub total: Option<Size<Pixels>>,
}

/// Da dove si legge quanto è grande il contenuto.
pub enum Extent {
    Handle(ScrollHandle),
    /// Pagine larghe quanto l'area, affiancate.
    Pages(usize),
    /// Altezza totale nota (liste virtuali a righe fisse).
    Height(Pixels),
    Unknown,
}

thread_local! {
    static AREAS: RefCell<Vec<ScrollInfo>> = const { RefCell::new(Vec::new()) };
    static STACK: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

/// Apre l'area: ciò che si registra fino a [`close`] le appartiene.
pub(crate) fn open(id: Option<ElementId>, axis: ScrollAxis, visible: Size<Pixels>) -> usize {
    let id: SharedString = id.map(|id| id.to_string().into()).unwrap_or_default();
    let ix = AREAS.with_borrow_mut(|a| {
        a.push(ScrollInfo { id, axis, visible, total: None });
        a.len() - 1
    });
    STACK.with_borrow_mut(|s| s.push(ix));
    ix
}

pub(crate) fn close(ix: usize, extent: &Extent) {
    STACK.with_borrow_mut(Vec::pop);
    AREAS.with_borrow_mut(|a| {
        let Some(area) = a.get_mut(ix) else { return };
        area.total = match extent {
            Extent::Handle(h) => {
                let (seen, more) = (h.bounds().size, h.max_offset());
                area.visible = seen;
                Some(size(seen.width + more.x, seen.height + more.y))
            }
            Extent::Pages(n) => Some(size(area.visible.width * *n as f32, area.visible.height)),
            Extent::Height(h) => Some(size(area.visible.width, (*h).max(area.visible.height))),
            Extent::Unknown => None,
        };
    });
}

pub(super) fn current() -> Option<usize> {
    STACK.with_borrow(|s| s.last().copied())
}

pub(super) fn get(ix: Option<usize>) -> Option<ScrollInfo> {
    ix.and_then(|ix| AREAS.with_borrow(|a| a.get(ix).cloned()))
}

pub(super) fn clear() {
    AREAS.with_borrow_mut(Vec::clear);
    STACK.with_borrow_mut(Vec::clear);
}

/// Dichiara `el` area di scorrimento. Spento l'ispettore restituisce `el` e basta.
pub fn scroll_area(el: impl IntoElement, id: impl Into<ElementId>, axis: ScrollAxis, extent: Extent) -> AnyElement {
    if !is_active() {
        return el.into_any_element();
    }
    Scope { child: el.into_any_element(), id: id.into(), axis, extent }.into_any_element()
}

/// [`scroll_area`] per un `div` che scorre senza un suo `ScrollHandle`: a ispettore acceso gliene dà uno (tenuto fra i
/// fotogrammi) per leggere l'estensione.
pub fn tracked<E>(el: E, id: impl Into<ElementId>, axis: ScrollAxis) -> AnyElement
where
    E: StatefulInteractiveElement + IntoElement + 'static,
{
    if !is_active() {
        return el.into_any_element();
    }
    Tracked { el, id: id.into(), axis }.into_any_element()
}

#[derive(IntoElement)]
struct Tracked<E: StatefulInteractiveElement + IntoElement + 'static> {
    el: E,
    id: ElementId,
    axis: ScrollAxis,
}

impl<E: StatefulInteractiveElement + IntoElement + 'static> RenderOnce for Tracked<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = ElementId::NamedChild(self.id.clone().into(), "kosmos-inspect".into());
        let handle = window.use_keyed_state(key, cx, |_, _| ScrollHandle::new()).read(cx).clone();
        scroll_area(self.el.track_scroll(&handle), self.id, self.axis, Extent::Handle(handle))
    }
}

struct Scope {
    child: AnyElement,
    id: ElementId,
    axis: ScrollAxis,
    extent: Extent,
}

impl Element for Scope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        let ix = open(Some(self.id.clone()), self.axis, bounds.size);
        self.child.prepaint(window, cx);
        close(ix, &self.extent);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.child.paint(window, cx);
    }
}
