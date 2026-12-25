use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::Card;
use crate::Kosmos;

/// `true` se una riga con `available` di larghezza deve impilare il controllo sotto l'etichetta (sotto `min`).
pub fn stacks_below(available: Pixels, min: Pixels) -> bool {
    available < min
}

/// Riga di impostazione senza stato proprio: etichetta e descrizione a sinistra, un controllo qualsiasi a destra.
/// Il separatore sottile in cima lo mette `.divider(true)` (lo fa da solo [`SettingGroup`] per le righe dopo la prima).
/// Per un modulo con stato (valori, eventi) vedi `SettingsForm`; qui il controllo e il suo stato sono dell'app.
#[derive(IntoElement)]
pub struct SettingLine {
    label: SharedString,
    description: Option<SharedString>,
    label_extra: Option<AnyElement>,
    control: Option<AnyElement>,
    stacked: bool,
    stack_below: Option<Pixels>,
    divider: bool,
}

impl SettingLine {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), description: None, label_extra: None, control: None, stacked: false, stack_below: None, divider: false }
    }

    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Elemento accanto all'etichetta (es. il pulsante ⓘ di `info_button`).
    pub fn label_extra(mut self, el: impl IntoElement) -> Self {
        self.label_extra = Some(el.into_any_element());
        self
    }

    /// Il controllo a destra: interruttore, `Segmented`, campo, pulsante, un gruppo di chip…
    pub fn control(mut self, el: impl IntoElement) -> Self {
        self.control = Some(el.into_any_element());
        self
    }

    /// Controllo sotto l'etichetta, a tutta larghezza.
    pub fn stacked(mut self, on: bool) -> Self {
        self.stacked = on;
        self
    }

    /// Impila il controllo quando la finestra è più stretta di `min`.
    pub fn stack_below(mut self, min: Pixels) -> Self {
        self.stack_below = Some(min);
        self
    }

    /// Filetto `line` sopra la riga.
    pub fn divider(mut self, on: bool) -> Self {
        self.divider = on;
        self
    }
}

impl RenderOnce for SettingLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let stacked = self.stacked || self.stack_below.is_some_and(|m| stacks_below(window.viewport_size().width, m));
        let label = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(sp.s0_5)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s1_5)
                    .type_style(k.theme.type_scale.body, None)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.fg)
                    .child(crate::inspect::text(self.label))
                    .children(self.label_extra),
            )
            .children(self.description.map(|d| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(crate::inspect::text(d))));
        div()
            .w_full()
            .flex()
            .gap(sp.s4)
            .py(sp.s3)
            .when(self.divider, |d| d.border_t_1().border_color(p.line))
            .when(stacked, |d| d.flex_col().items_stretch().gap(sp.s2))
            .when(!stacked, |d| d.items_center())
            .child(label)
            .children(self.control.map(|c| div().when(!stacked, |d| d.flex_none()).flex().items_center().gap(sp.s2).child(c)))
    }
}

/// Card con titolo (e sottotitolo) che raccoglie `SettingLine` con il filetto fra una riga e l'altra.
#[derive(IntoElement)]
pub struct SettingGroup {
    title: SharedString,
    subtitle: Option<SharedString>,
    subtitle_end: bool,
    id: Option<ElementId>,
    lines: Vec<SettingLine>,
}

impl SettingGroup {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), subtitle: None, subtitle_end: false, id: None, lines: Vec::new() }
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Il sottotitolo sta a destra del titolo, sulla stessa riga (se non ci stanno insieme, scende sotto); di serie segue il titolo.
    pub fn subtitle_end(mut self) -> Self {
        self.subtitle_end = true;
        self
    }

    /// Id dell'elemento (per scorrere fino al gruppo con uno `ScrollHandle`/`SectionNav`).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn line(mut self, l: SettingLine) -> Self {
        self.lines.push(l);
        self
    }

    pub fn lines(mut self, ls: impl IntoIterator<Item = SettingLine>) -> Self {
        self.lines.extend(ls);
        self
    }
}

impl RenderOnce for SettingGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let header = div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .when(self.subtitle_end, |d| d.justify_between())
            .gap_x(sp.s3)
            .pb(sp.s1)
            .child(div().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(crate::inspect::text(self.title)))
            .children(self.subtitle.map(|s| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(crate::inspect::text(s))));
        let lines = self.lines.into_iter().enumerate().map(|(i, l)| l.divider(i > 0));
        let card = Card::new().w_full().child(header).children(lines);
        match self.id {
            Some(id) => div().id(id).w_full().child(card).into_any_element(),
            None => card.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{SettingGroup, SettingLine, stacks_below};

    #[test]
    fn stacks_only_below_the_minimum() {
        assert!(stacks_below(px(399.), px(400.)));
        assert!(!stacks_below(px(400.), px(400.)));
        assert!(!stacks_below(px(900.), px(400.)));
    }

    #[test]
    fn builders_keep_the_parts() {
        let l = SettingLine::new("Tema").description("d").stacked(true).divider(true);
        assert!(l.stacked && l.divider && l.description.is_some() && l.control.is_none());
        let g = SettingGroup::new("G").subtitle("s").line(SettingLine::new("a")).lines([SettingLine::new("b"), SettingLine::new("c")]);
        assert_eq!(g.lines.len(), 3);
        assert!(!g.subtitle_end && g.subtitle_end().subtitle_end);
    }
}
