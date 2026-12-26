//! Testo semplice: un solo punto che a ispettore acceso ne registra riquadro e stile, confronta il testo disposto da gpui
//! con l'originale (troncato) e il suo ingombro con la maschera di ritaglio (ritagliato).

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, FontStyle, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Rgba, SharedString,
    StyledText, TextLayout, Window, point, px, size,
};

use super::{is_active, json_str, record_text};

/// Lo stile con cui un testo è disposto: quello ereditato dagli antenati, senza le evidenziazioni di uno `StyledText`.
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyleInfo {
    pub family: SharedString,
    pub size: Pixels,
    pub line_height: Pixels,
    pub weight: f32,
    pub italic: bool,
    pub color: Rgba,
}

impl TextStyleInfo {
    fn of(window: &Window) -> Self {
        let (style, rem) = (window.text_style(), window.rem_size());
        Self {
            family: style.font_family.clone(),
            size: style.font_size.to_pixels(rem),
            line_height: style.line_height_in_pixels(rem),
            weight: style.font_weight.0,
            italic: style.font_style != FontStyle::Normal,
            color: style.color.into(),
        }
    }

    pub(super) fn json(&self) -> String {
        let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        let c = self.color;
        format!(
            "{{\"family\": {}, \"size\": {:.1}, \"line_height\": {:.1}, \"weight\": {:.0}, \"italic\": {}, \"color\": \"#{:02x}{:02x}{:02x}{:02x}\"}}",
            json_str(Some(&self.family)),
            f32::from(self.size),
            f32::from(self.line_height),
            self.weight,
            self.italic,
            byte(c.r),
            byte(c.g),
            byte(c.b),
            byte(c.a),
        )
    }
}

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
    push(original, bounds, extent, layout.text() != original.as_ref(), window);
}

/// Un testo disposto senza `TextLayout` (titoli bilanciati): mai troncato, `bounds` è il suo ingombro.
pub(crate) fn record_block(original: &SharedString, bounds: Bounds<Pixels>, window: &Window) {
    push(original, bounds, bounds, false, window);
}

fn push(original: &SharedString, bounds: Bounds<Pixels>, extent: Bounds<Pixels>, truncated: bool, window: &Window) {
    let mask = window.content_mask().bounds;
    record_text(super::TextInfo {
        text: original.clone(),
        bounds,
        truncated,
        clipped: !inside(mask, extent),
        visible: mask.intersects(&bounds),
        style: TextStyleInfo::of(window),
        scroll: None,
    });
}

fn inside(mask: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    let t = px(1.);
    super::contains(&Bounds::new(point(mask.origin.x - t, mask.origin.y - t), size(mask.size.width + t + t, mask.size.height + t + t)), &b)
}
