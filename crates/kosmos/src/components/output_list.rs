use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconButton, IconSource, IconTile, OnClick, Pill, TileSize, mix};
use crate::inspect::{Inspect, Probe, Role};
use crate::Kosmos;

/// Riga di una `OutputList`: icona del tipo, titolo, sottotitolo/data, un `Pill` opzionale (es. «7/10») e un'azione.
pub struct OutputRow {
    id: ElementId,
    icon: IconSource,
    series: usize,
    title: SharedString,
    subtitle: Option<SharedString>,
    badge: Option<Pill>,
    action: Option<IconButton>,
    on_click: Option<OnClick>,
}

impl OutputRow {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon: icon.into(), series: 0, title: title.into(), subtitle: None, badge: None, action: None, on_click: None }
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Colore `series(i)` della tessera del tipo.
    pub fn series(mut self, i: usize) -> Self {
        self.series = i;
        self
    }

    pub fn badge(mut self, b: Pill) -> Self {
        self.badge = Some(b);
        self
    }

    /// Azione della riga (di norma un `IconButton` «⋯» o «apri»); il suo clic non apre la riga.
    pub fn action(mut self, a: IconButton) -> Self {
        self.action = Some(a);
        self
    }

    /// Clic sulla riga.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Elenco di uscite generate (quiz, riassunti, note…) con un'intestazione `titolo · nota`.
#[derive(IntoElement)]
pub struct OutputList {
    title: SharedString,
    note: Option<SharedString>,
    rows: Vec<OutputRow>,
}

impl OutputList {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), note: None, rows: Vec::new() }
    }

    /// Nota a destra dell'intestazione (es. «da 3 fonti»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
        self.note = Some(n.into());
        self
    }

    pub fn row(mut self, r: OutputRow) -> Self {
        self.rows.push(r);
        self
    }

    pub fn rows(mut self, rs: impl IntoIterator<Item = OutputRow>) -> Self {
        self.rows.extend(rs);
        self
    }
}

impl RenderOnce for OutputList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let head = div()
            .flex()
            .items_baseline()
            .justify_between()
            .mx(sp.s1_5)
            .mt(sp.s4)
            .mb(sp.s1_5)
            .child(div().type_style(k.theme.type_scale.eyebrow, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child(self.title.to_uppercase()))
            .children(self.note.map(|n| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(n)));
        let name = self.title.clone();
        div().probe(|| Probe::new(Role::List).text(name)).flex().flex_col().child(head).children(self.rows.into_iter().map(|r| {
            let (label, id, on_click) = (r.title.clone(), r.id.clone(), r.on_click);
            let kids = [
                Some(IconTile::new(r.icon).series(r.series).size(TileSize::Sm).into_any_element()),
                Some(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(sp.s0_5)
                        .child(div().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::MEDIUM).text_color(p.fg).truncate().child(crate::inspect::text(r.title)))
                        .children(r.subtitle.map(|t| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).truncate().child(crate::inspect::text(t))))
                        .into_any_element(),
                ),
                r.badge.map(|b| b.into_any_element()),
                // Il clic dell'azione non deve arrivare alla riga.
                r.action.map(|a| div().flex_none().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(a).into_any_element()),
            ]
            .into_iter()
            .flatten();
            match on_click {
                Some(f) => Control::new(id, label, Role::ListItem).activate(Some(f)).build(s.r_sm, window, cx, |lv, d| row_frame(d, &k, lv.hover).children(kids)).into_any_element(),
                None => row_frame(div().id(id), &k, 0.).children(kids).into_any_element(),
            }
        }))
    }
}

fn row_frame<E: Styled + FluentBuilder>(d: E, k: &Kosmos, level: f32) -> E {
    let (sp, s, p) = (k.theme.space, k.theme.shape, k.palette());
    d.flex()
        .items_center()
        .gap(sp.s2_5)
        .min_h(s.row_h + sp.s2)
        .py(sp.s1_5)
        .pl(sp.s2)
        .pr(sp.s1_5)
        .rounded(s.r_sm)
        .bg(mix(gpui_kit::transparent_black(), p.hover, level))
}

#[cfg(test)]
mod tests {
    use super::{OutputList, OutputRow};
    use crate::{IconButton, Pill};
    use crate::IconName;

    #[test]
    fn list_keeps_rows_and_row_slots() {
        let l = OutputList::new("Uscite").note("da 3 fonti").rows([
            OutputRow::new("q", IconName::ListChecks, "Quiz").subtitle("10 domande").badge(Pill::new("7/10")).action(IconButton::new("q-m", IconName::Ellipsis, "altro")),
            OutputRow::new("r", IconName::Notebook, "Nota").series(1),
        ]);
        assert_eq!(l.rows.len(), 2);
        assert!(l.rows[0].badge.is_some() && l.rows[0].action.is_some());
        assert_eq!(l.rows[1].series, 1);
    }
}
