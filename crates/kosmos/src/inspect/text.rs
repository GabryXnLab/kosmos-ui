//! Testo troncato e testo ritagliato: un solo punto per il testo semplice, che a ispettore acceso confronta il testo
//! disposto da gpui con l'originale e il suo ingombro con la maschera di ritaglio.

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString, StyledText,
    TextLayout, Window, point, px, size,
};

use super::{is_active, record_text};

/// Testo semplice da mettere in un contenitore che può tagliarlo (`truncate`, `line_clamp`, altezza fissa). Spento
/// l'ispettore è la stringa stessa; acceso disegna uguale e registra se è troncato o ritagliato.
pub fn text(text: impl Into<SharedString>) -> AnyElement {
    let text = text.into();
    if !is_active() {
        return text.into_any_element();
    }
    styled(text.clone(), StyledText::new(text))
}

/// Come [`text`] per un [`StyledText`] già composto (evidenziazioni): `original` è il suo testo.
pub fn styled(original: impl Into<SharedString>, inner: StyledText) -> AnyElement {
    if !is_active() {
        return inner.into_any_element();
    }
    Measured { original: original.into(), inner }.into_any_element()
}

struct Measured {
    original: SharedString,
    inner: StyledText,
}

impl Element for Measured {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        self.inner.request_layout(id, iid, window, cx)
    }

    fn prepaint(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, bounds: Bounds<Pixels>, state: &mut (), window: &mut Window, cx: &mut App) {
        self.inner.prepaint(id, iid, bounds, state, window, cx);
        record(self.inner.layout(), &self.original, window);
    }

    fn paint(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, bounds: Bounds<Pixels>, state: &mut (), pre: &mut (), window: &mut Window, cx: &mut App) {
        self.inner.paint(id, iid, bounds, state, pre, window, cx);
    }
}

/// Dal prepaint di un testo già disposto. Troncato: gpui ha disposto un testo diverso dall'originale (puntini o righe
/// perse). Ritagliato: le righe escono dalla maschera di ritaglio (oltre 1 px, per gli arrotondamenti).
pub(crate) fn record(layout: &TextLayout, original: &SharedString, window: &Window) {
    let (bounds, line_height) = (layout.bounds(), layout.line_height());
    let (mut w, mut h) = (bounds.size.width, Pixels::ZERO);
    for line in layout.line_layouts() {
        let s = line.size(line_height);
        w = w.max(s.width);
        h += s.height;
    }
    let extent = Bounds::new(bounds.origin, size(w, h.max(bounds.size.height)));
    record_text(original.clone(), bounds, layout.text() != original.as_ref(), !inside(window.content_mask().bounds, extent));
}

fn inside(mask: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    let t = px(1.);
    super::contains(&Bounds::new(point(mask.origin.x - t, mask.origin.y - t), size(mask.size.width + t + t, mask.size.height + t + t)), &b)
}
