//! Pannelli dei risultati: griglia a 12 colonne, una scheda per pannello sotto `compact_below`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{ResultView, steps::view_body};
use crate::{Breakpoint, Card, Col, Grid, IconSource, Ink, Kosmos, Pill, Span, Text, Tone, icon};

/// Altezza del corpo di un pannello con grafico o tabella; passaggi e viste proprie seguono il contenuto
/// (una scena 3D la fissa con `body_height`).
const BODY_H: f32 = 320.;

/// Slot generico della griglia dei risultati (risultato, grafico 2D, scena 3D, considerazioni, passaggi…): titolo,
/// icona, nota a destra e un [`ResultView`]. Larghezza predefinita: tutta la riga stretto, metà da `bp_md`.
pub struct Panel {
    pub(super) title: SharedString,
    pub(super) icon: Option<IconSource>,
    pub(super) note: Option<SharedString>,
    pub(super) view: ResultView,
    pub(super) span: Span,
    pub(super) rows: u16,
    pub(super) order: Vec<(Breakpoint, i32)>,
    pub(super) badge: Option<(SharedString, Tone)>,
    pub(super) badge_icon: Option<IconSource>,
    pub(super) body_h: Option<Pixels>,
}

impl Panel {
    pub fn new(title: impl Into<SharedString>, view: ResultView) -> Self {
        let body_h = matches!(view, ResultView::Plot(_) | ResultView::Table(_)).then(|| px(BODY_H));
        Self { title: title.into(), icon: None, note: None, view, span: Span::new(12).md(6), rows: 1, order: Vec::new(), badge: None, badge_icon: None, body_h }
    }

    /// Pannello senza intestazione: solo il corpo nella card (titolo vuoto; nelle schede compare col titolo vuoto).
    pub fn untitled(view: ResultView) -> Self {
        Self::new("", view)
    }

    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }

    /// Nota in piccolo accanto al titolo («dal motore»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
        self.note = Some(n.into());
        self
    }

    /// Colonne su 12 (o uno `Span` per breakpoint): `Span::new(12).lg(5)` = tutta riga stretto, 5/12 da `bp_lg`.
    pub fn span(mut self, s: impl Into<Span>) -> Self {
        self.span = s.into();
        self
    }

    /// Righe della griglia occupate (di serie 1): un pannello alto accanto a due corti non lascia vuoto sotto.
    pub fn row_span(mut self, n: u16) -> Self {
        self.rows = n.max(1);
        self
    }

    /// Posizione del pannello da `bp` in su (chiave come `order` di CSS, di serie 0; vedi [`Col::order_at`]): a 1024 px
    /// il grafico sta sotto i due pannelli affiancati (`order_at(Base, 3)`), a 1440 accanto a loro (`order_at(Xl, 0)`).
    pub fn order_at(mut self, bp: Breakpoint, key: i32) -> Self {
        self.order.push((bp, key));
        self
    }

    /// Pillola nell'intestazione, a destra del titolo (es. uno stato: «verificato»).
    pub fn badge(mut self, text: impl Into<SharedString>, tone: Tone) -> Self {
        self.badge = Some((text.into(), tone));
        self
    }

    /// Icona davanti al testo della pillola di `badge` (es. una spunta per «verificato»); senza `badge` non si vede.
    pub fn badge_icon(mut self, name: impl Into<IconSource>) -> Self {
        self.badge_icon = Some(name.into());
        self
    }

    /// Altezza del corpo al posto di quella predefinita.
    pub fn body_height(mut self, h: Pixels) -> Self {
        self.body_h = Some(h);
        self
    }

    fn header(&self, cx: &App) -> Div {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .children(self.icon.clone().map(|i| icon(i).size(k.theme.shape.icon).color(p.accent)))
            .when(!self.title.is_empty(), |d| d.child(Text::h3(self.title.clone())))
            .children(self.badge.clone().map(|(t, tone)| {
                let pill = Pill::new(t).tone(tone);
                match self.badge_icon.clone() {
                    Some(i) => pill.icon(i),
                    None => pill,
                }
            }))
            .child(div().flex_1())
            .children(self.note.clone().map(|n| Text::caption(n).ink(Ink::Fg3)))
    }

    /// Card con intestazione e corpo.
    fn card(&self, scroll: bool, cx: &App) -> Card {
        let sp = Kosmos::get(cx).theme.space;
        let body = div().w_full().min_h_0().when_some(self.body_h, |d, h| d.h(h)).child(view_body(&self.view, scroll, cx));
        let titled = !self.title.is_empty() || self.icon.is_some() || self.note.is_some() || self.badge.is_some();
        Card::new().fill().child(div().flex().flex_col().gap(sp.s3).when(titled, |d| d.child(self.header(cx))).child(body))
    }
}

/// I pannelli in griglia.
pub(super) fn grid(panels: &[Panel], cx: &App) -> impl IntoElement {
    let mut g = Grid::new("wb-panels");
    for p in panels {
        let col = Col::new(div().h_full().flex().flex_col().child(p.card(false, cx))).rows(p.rows).spans(p.span);
        g = g.cell(p.order.iter().fold(col, |c, &(bp, key)| c.order_at(bp, key)));
    }
    crate::inspect::tracked(div().id("wb-panel-grid").size_full().overflow_y_scroll().child(g), "wb-panel-grid", crate::inspect::ScrollAxis::Y)
}

/// Il pannello `i` a tutta area (scheda attiva).
pub(super) fn tab(panels: &[Panel], i: usize, cx: &App) -> AnyElement {
    let Some(p) = panels.get(i) else { return div().into_any_element() };
    div().size_full().flex().flex_col().child(p.card(true, cx)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::Panel;
    use crate::{Breakpoint, ResultView, Span, Step};

    #[test]
    fn only_plots_and_tables_have_a_default_height() {
        let steps = Panel::new("Passaggi", ResultView::Steps(vec![Step::new("a", "b")]));
        assert!(steps.body_h.is_none());
        assert!(Panel::new("t", ResultView::Steps(vec![])).body_height(gpui_kit::px(100.)).body_h.is_some());
    }

    #[test]
    fn default_span_is_half_from_md_and_overridable() {
        let p = Panel::new("t", ResultView::Steps(vec![]));
        assert_eq!([p.span.at(Breakpoint::Base), p.span.at(Breakpoint::Md)], [12, 6]);
        let q = p.span(Span::new(12).lg(5));
        assert_eq!([q.span.at(Breakpoint::Md), q.span.at(Breakpoint::Lg)], [12, 5]);
    }

    #[test]
    fn order_at_is_stored_per_breakpoint() {
        let p = Panel::new("t", ResultView::Steps(vec![])).order_at(Breakpoint::Base, 3).order_at(Breakpoint::Xl, 0);
        assert_eq!(p.order, [(Breakpoint::Base, 3), (Breakpoint::Xl, 0)]);
    }

    #[test]
    fn row_span_and_badge_are_stored() {
        let p = Panel::new("t", ResultView::Steps(vec![])).row_span(2).badge("verificato", crate::Tone::Ok);
        assert_eq!(p.rows, 2);
        assert!(p.badge.is_some() && p.badge_icon.is_none());
        let p = p.badge_icon(crate::IconName::Check);
        assert!(p.badge_icon.is_some());
        assert_eq!(Panel::new("t", ResultView::Steps(vec![])).row_span(0).rows, 1);
    }
}
