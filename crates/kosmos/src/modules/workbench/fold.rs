//! Campi in alto ridotti dopo un lancio: una striscia con il riepilogo dei valori al posto della card, e il pulsante
//! che riduce la card quando l'esito c'è già.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Workbench;
use crate::labels::Labels;
use crate::{Button, ButtonSize, Card, IconButton, IconSource, Kosmos, Text, TypeStyled, icon};

impl Workbench {
    /// La striscia: icona, «Parametri», i valori compilati su una riga (troncati), «Modifica». Un clic ovunque la riapre.
    pub(super) fn fields_strip(&self, cx: &mut Context<Self>) -> AnyElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let wl = Labels::get(cx).workbench.clone();
        let summary = if self.fields.is_some() { String::new() } else { summary_text(&self.inspector.read(cx).summary(cx)) };
        fn open(t: &mut Workbench, _: &ClickEvent, _: &mut Window, cx: &mut Context<Workbench>) {
            t.fields_folded = false;
            cx.notify();
        }
        let row = div()
            .id("wb-fields-strip")
            .flex()
            .items_center()
            .gap(sp.s3)
            .min_w_0()
            .cursor_pointer()
            .on_click(cx.listener(open))
            .child(icon(IconSource::lucide("sliders-horizontal")).size(s.icon).color(p.accent))
            .child(div().flex_none().child(Text::overline(wl.params.clone())))
            .child(div().flex_1().min_w_0().truncate().font_family(k.theme.fonts.mono).type_style(k.theme.type_scale.small, None).text_color(p.fg2).child(crate::inspect::text(summary)))
            .child(Button::new("wb-fields-edit", wl.params_edit.clone()).ghost().size(ButtonSize::Sm).icon(IconSource::lucide("chevron-down")).on_click(cx.listener(open))); // componente: Button
        Card::new().padding(s.r_sm).child(row).into_any_element()
    }

    /// Pulsante che riduce la card dei campi: solo quando c'è un esito da guardare al loro posto.
    pub(super) fn fold_button(&self, cx: &mut Context<Self>) -> Option<IconButton> {
        let has_result = !self.panels.is_empty() || !self.results.is_empty();
        has_result.then(|| {
            IconButton::new("wb-fields-fold", IconSource::lucide("chevron-up"), Labels::get(cx).workbench.params_collapse.clone()).on_click(cx.listener(|t, _, _, cx| { // componente: IconButton
                t.fields_folded = true;
                cx.notify();
            }))
        })
    }
}

/// «Funzione x^3 · Ordine 1 · Esatto»: etichetta e valore per campo; un interruttore acceso (valore vuoto) dà la sola etichetta.
pub(super) fn summary_text(items: &[(SharedString, SharedString)]) -> String {
    items.iter().map(|(label, value)| if value.is_empty() { label.to_string() } else { format!("{label} {value}") }).collect::<Vec<_>>().join(" · ")
}

#[cfg(test)]
mod tests {
    use super::summary_text;

    #[test]
    fn summary_joins_label_and_value() {
        let items = [("Funzione".into(), "x^3*sin(x)".into()), ("Ordine".into(), "1".into()), ("Esatto".into(), "".into())];
        assert_eq!(summary_text(&items), "Funzione x^3*sin(x) · Ordine 1 · Esatto");
        assert_eq!(summary_text(&[]), "");
    }
}
