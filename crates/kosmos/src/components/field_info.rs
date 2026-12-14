//! Scheda informativa di un campo (ⓘ): descrizione, unità, dominio, esempio. Dati e logica pura, più l'icona con la `HoverCard`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{FieldLabels, HoverCard, Kosmos, Labels, TypeStyled};

use super::{IconName, icon};

/// Larghezza della colonna delle etichette nella scheda ⓘ.
const LABEL_W: Pixels = px(56.);
/// Larghezza della scheda ⓘ.
const CARD_W: Pixels = px(300.);

/// Che cosa sa un campo di sé stesso, per la scheda ⓘ. Tutto opzionale: le righe vuote non si disegnano.
/// `FieldInfo::new("Il numero di giri").unit("giri/min").domain("da 0 a 6000").example("1200")`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldInfo {
    pub description: SharedString,
    pub unit: Option<SharedString>,
    pub domain: Option<SharedString>,
    pub example: Option<SharedString>,
    /// Righe libere dopo Unità, Dominio ed Esempio: (etichetta, valore).
    pub extra: Vec<(SharedString, SharedString)>,
}

impl FieldInfo {
    pub fn new(description: impl Into<SharedString>) -> Self {
        Self { description: description.into(), ..Self::default() }
    }

    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn domain(mut self, domain: impl Into<SharedString>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
        self.example = Some(example.into());
        self
    }

    /// Una riga libera «etichetta → valore» (es. «Precisione», «±0,1»), dopo quelle fisse.
    pub fn row(mut self, label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.extra.push((label.into(), value.into()));
        self
    }

    /// Le righe «etichetta → valore» presenti, nell'ordine Unità, Dominio, Esempio e poi le libere; `true` = valore da comporre in codice.
    pub fn rows(&self, l: &FieldLabels) -> Vec<(SharedString, SharedString, bool)> {
        [(&l.unit, &self.unit, false), (&l.domain, &self.domain, false), (&l.example, &self.example, true)]
            .into_iter()
            .filter_map(|(label, v, code)| v.as_ref().filter(|v| !v.trim().is_empty()).map(|v| (label.clone(), v.clone(), code)))
            .chain(self.extra.iter().filter(|(_, v)| !v.trim().is_empty()).map(|(k, v)| (k.clone(), v.clone(), false)))
            .collect()
    }
}

/// «Usa l'esempio» si offre solo se c'è un esempio e il campo non lo contiene già.
pub fn use_example_visible(value: &str, example: Option<&str>) -> bool {
    example.is_some_and(|e| !e.trim().is_empty() && value.trim() != e.trim())
}

/// Un campo mostra l'errore, con precedenza, e solo se manca l'errore il suggerimento.
pub fn visible_note(has_error: bool, hint: Option<&str>) -> Option<&str> {
    if has_error { None } else { hint }
}

/// Icona ⓘ accanto a un'etichetta: dopo una sosta apre la scheda col titolo, la descrizione e le righe di `info`.
/// Con `open` la scheda è già visibile (catture); `id` deve essere unico nella finestra.
pub fn info_button(id: impl Into<SharedString>, title: SharedString, info: FieldInfo) -> impl IntoElement {
    let id: SharedString = id.into();
    HoverCard::new(
        ElementId::from(id.clone()),
        div().id((ElementId::from(id), "icona")).flex().items_center().p_px().child(IconGlyph),
        move |_, cx| info_card(&title, &info, cx),
    )
    .placement(gpui_kit::base::Placement::Bottom)
    .align(gpui_kit::base::Align::Start)
}

#[derive(IntoElement)]
struct IconGlyph;

impl RenderOnce for IconGlyph {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        icon(IconName::Info).size(k.theme.shape.icon * 0.9).color(k.palette().fg3)
    }
}

/// Contenuto della scheda ⓘ (titolo, descrizione, righe): lo stesso della `HoverCard`, usabile in linea per le catture.
pub fn info_card(title: &SharedString, info: &FieldInfo, cx: &App) -> Div {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let p = *k.palette();
    let scale = k.theme.type_scale;
    let rows = info.rows(&Labels::get(cx).field).into_iter().map(|(label, value, code)| {
        let v = div().min_w_0().text_color(p.fg).child(value);
        let v = if code { v.font_family(k.theme.fonts.mono) } else { v };
        div().flex().gap(sp.s3).child(div().w(LABEL_W).flex_none().text_color(p.fg3).child(label)).child(v)
    });
    div()
        .w(CARD_W)
        .flex()
        .flex_col()
        .gap(sp.s2)
        .child(div().type_style(scale.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(title.clone()))
        .child(div().type_style(scale.small, None).text_color(p.fg2).child(info.description.clone()))
        .child(div().flex().flex_col().gap(sp.s1).type_style(scale.small, None).children(rows))
}

#[cfg(test)]
mod tests {
    use super::{FieldInfo, use_example_visible, visible_note};
    use crate::FieldLabels;
    use gpui_kit::SharedString;

    #[test]
    fn rows_skip_missing_and_blank_values_in_fixed_order() {
        let i = FieldInfo::new("d").example("1e-6").unit("s").domain("  ");
        let rows = i.rows(&FieldLabels::italian());
        assert_eq!(rows.iter().map(|r| r.0.as_ref()).collect::<Vec<_>>(), ["Unità", "Esempio"]);
        assert_eq!(rows[1], (SharedString::from("Esempio"), SharedString::from("1e-6"), true));
        assert!(FieldInfo::new("solo testo").rows(&FieldLabels::italian()).is_empty());
    }

    #[test]
    fn free_rows_follow_the_fixed_ones_and_labels_follow_the_language() {
        let i = FieldInfo::new("d").row("Precisione", "±0,1").row("Vuota", " ").unit("s");
        let rows = i.rows(&FieldLabels::english());
        assert_eq!(rows.iter().map(|r| (r.0.as_ref(), r.1.as_ref())).collect::<Vec<_>>(), [("Unit", "s"), ("Precisione", "±0,1")]);
    }

    #[test]
    fn use_example_hidden_when_already_there_or_missing() {
        assert!(use_example_visible("", Some("x^2")));
        assert!(use_example_visible("x", Some("x^2")));
        assert!(!use_example_visible(" x^2 ", Some("x^2")));
        assert!(!use_example_visible("x", None));
        assert!(!use_example_visible("x", Some(" ")));
    }

    #[test]
    fn error_takes_the_place_of_the_hint() {
        assert_eq!(visible_note(false, Some("suggerimento")), Some("suggerimento"));
        assert_eq!(visible_note(true, Some("suggerimento")), None);
        assert_eq!(visible_note(false, None), None);
    }
}
