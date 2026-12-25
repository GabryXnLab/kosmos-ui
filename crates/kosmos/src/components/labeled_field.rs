use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{Dot, FieldInfo, Tone, icon, info_button, visible_note};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Labels};

/// Etichetta + controllo + errori + avvisi + nota (suggerimento o motivo del blocco). Il controllo è un `Field`, una
/// `TextArea` o qualunque elemento; se è disabilitato lo si dice anche qui con `.disabled(motivo)`, che prende il
/// posto del suggerimento (il controllo si attenua da sé: `Field::disabled(true)`).
#[derive(IntoElement)]
pub struct LabeledField {
    label: SharedString,
    control: AnyElement,
    hint: Option<SharedString>,
    errors: Vec<SharedString>,
    warnings: Vec<SharedString>,
    disabled: Option<SharedString>,
    info: Option<FieldInfo>,
    optional: bool,
    site: &'static std::panic::Location<'static>,
}

impl LabeledField {
    #[track_caller]
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self { label: label.into(), control: control.into_any_element(), hint: None, errors: Vec::new(), warnings: Vec::new(), disabled: None, info: None, optional: false, site: std::panic::Location::caller() }
    }

    /// Id della `HoverCard` ⓘ: due campi con la stessa etichetta (es. due «Disequazione») devono averne uno ciascuno,
    /// altrimenti condividono lo stato di hover e nessuna scheda si apre; per questo conta anche il punto di chiamata.
    fn info_id(&self) -> String {
        format!("info-{}-{}:{}", self.label, self.site.file(), self.site.line())
    }

    /// Icona ⓘ accanto all'etichetta: la `HoverCard` con descrizione, unità, dominio ed esempio.
    pub fn info(mut self, info: FieldInfo) -> Self {
        self.info = Some(info);
        self
    }

    /// Chip «facoltativo» accanto all'etichetta (testo: `FieldLabels::optional`).
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn hint(mut self, h: impl Into<SharedString>) -> Self {
        self.hint = Some(h.into());
        self
    }

    /// Un solo errore, o nessuno (comodo con `Option`). Come `.errors`, aggiunge in coda.
    pub fn error(mut self, e: Option<SharedString>) -> Self {
        self.errors.extend(e);
        self
    }

    /// Una riga per errore, in `err` con il pallino rosso. Chi li mostra dovrebbe anche passare `invalid` al controllo.
    pub fn errors(mut self, e: Vec<SharedString>) -> Self {
        self.errors.extend(e);
        self
    }

    /// Una riga per avviso, in `fg2` con il pallino `warn`, dopo gli errori; non bloccano.
    pub fn warnings(mut self, w: Vec<SharedString>) -> Self {
        self.warnings.extend(w);
        self
    }

    /// Controllo non modificabile: il motivo prende il posto del suggerimento.
    pub fn disabled(mut self, reason: Option<SharedString>) -> Self {
        self.disabled = reason;
        self
    }
}

impl RenderOnce for LabeledField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.info_id();
        let (name, invalid) = (self.label.clone(), !self.errors.is_empty());
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, c) = (*k.palette(), k.theme.controls);
        let note = self.disabled.or(self.hint).filter(|n| visible_note(!self.errors.is_empty(), Some(n)).is_some());
        let line = move |tone: Tone, fg: Hsla, text: SharedString| {
            div().flex().items_start().gap(sp.s1_5).type_style(k.theme.type_scale.small, None).text_color(fg).child(div().pt(sp.s1_5).child(Dot::new(tone))).child(div().min_w_0().child(crate::inspect::text(text)))
        };
        let error_line = |text: SharedString| {
            div().flex().items_start().gap(sp.s1_5).type_style(k.theme.type_scale.small, None).text_color(p.err).child(div().pt(sp.s0_5).child(icon(c.error_icon).size(k.theme.shape.icon_sm).color(p.err))).child(div().min_w_0().child(crate::inspect::text(text)))
        };
        let label = div().flex().items_center().gap(sp.s1_5).type_style(k.theme.type_scale.small, None).font_weight(FontWeight::MEDIUM).text_color(p.fg2).child(crate::inspect::text(self.label.clone()));
        let label = if self.optional {
            label.child(div().flex_none().px(sp.s2).h(k.theme.shape.control_h_xs).flex().items_center().rounded_full().bg(p.raised).border_1().border_color(p.line).type_style(k.theme.type_scale.small, None).text_color(p.fg2).child(crate::inspect::text(Labels::get(cx).field.optional.clone())))
        } else {
            label
        };
        let label = match self.info {
            Some(info) => label.child(info_button(id, self.label, info)),
            None => label,
        };
        div()
            .probe(|| Probe::new(Role::Field).text(name).invalid(invalid))
            .flex()
            .flex_col()
            .gap(sp.s1_5)
            .child(label)
            .child(self.control)
            .children(self.errors.into_iter().map(error_line))
            .children(self.warnings.into_iter().map(|w| line(Tone::Warn, p.fg2, w)))
            .children(note.map(|n| {
                div().type_style(k.theme.type_scale.small, None).when_some(c.note_ink.color(&p), |d, c| d.text_color(c)).child(crate::inspect::text(n))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::LabeledField;
    use gpui_kit::div;

    #[test]
    fn same_label_at_different_call_sites_gets_distinct_info_ids() {
        let a = LabeledField::new("Disequazione", div());
        let b = LabeledField::new("Disequazione", div());
        assert_ne!(a.info_id(), b.info_id());
    }
}
