//! Aree segrete (PIN, password): ciò che vi è disegnato non entra nel registro dell'ispettore.

use std::cell::Cell;

use gpui_kit::{AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Window};

use super::is_active;

thread_local! {
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn hidden() -> bool {
    DEPTH.get() > 0
}

/// Dichiara `el` area segreta: nessun testo disegnato dentro esce da [`texts`](super::texts) né dal JSON, e i nodi non
/// interattivi (titoli, avvisi) o a valore (campi) perdono `text`; i controlli tengono il loro nome. Serve dove l'app
/// mostra da sé un PIN o una password (eco di un tastierino); `Field` mascherato o rivelabile lo fa da solo. Non copre
/// ciò che gpui disegna più tardi (`deferred`: tendine, popover). Spento l'ispettore restituisce `el` e basta.
pub fn secret_area(el: impl IntoElement) -> AnyElement {
    if !is_active() {
        return el.into_any_element();
    }
    Secret(el.into_any_element()).into_any_element()
}

struct Secret(AnyElement);

impl Element for Secret {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        // I componenti `RenderOnce` si compongono (e chiamano `probe`) qui, non al prepaint.
        DEPTH.set(DEPTH.get() + 1);
        let layout = self.0.request_layout(window, cx);
        DEPTH.set(DEPTH.get() - 1);
        (layout, ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        DEPTH.set(DEPTH.get() + 1);
        self.0.prepaint(window, cx);
        DEPTH.set(DEPTH.get() - 1);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        self.0.paint(window, cx);
    }
}
