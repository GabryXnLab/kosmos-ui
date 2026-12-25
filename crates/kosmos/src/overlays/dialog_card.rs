use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::inspect::{Inspect, Probe, Role};
use crate::{Elevation, IconSource, Kosmos, Tone, icon};

/// Il corpo di un dialog (titolo, dettaglio, corpo, bottoni) disegnabile anche in linea dentro una vista, senza overlay:
/// una domanda o un esito che riguarda solo quella vista. Con `.icon(..)` il tono dice a colpo d'occhio di che si tratta.
/// `open_dialog` usa lo stesso contenuto dentro la finestra modale.
#[derive(IntoElement)]
pub struct DialogCard {
    title: SharedString,
    detail: Option<SharedString>,
    icon: Option<(IconSource, Tone)>,
    body: Option<AnyElement>,
    actions: Vec<AnyElement>,
    width: Option<Pixels>,
    scroll_max_h: Option<Pixels>,
}

impl DialogCard {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), detail: None, icon: None, body: None, actions: Vec::new(), width: None, scroll_max_h: None }
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    /// Icona accanto al titolo, colorata dal tono.
    pub fn icon(mut self, i: impl Into<IconSource>, tone: Tone) -> Self {
        self.icon = Some((i.into(), tone));
        self
    }

    pub fn body(mut self, el: impl IntoElement) -> Self {
        self.body = Some(el.into_any_element());
        self
    }

    /// Bottoni in fondo, allineati a destra (di solito `Button`).
    pub fn actions(mut self, a: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions = a.into_iter().map(IntoElement::into_any_element).collect();
        self
    }

    /// Larghezza al posto di `Controls::dialog_w`.
    pub fn width(mut self, w: Pixels) -> Self {
        self.width = Some(w);
        self
    }

    /// Il corpo scorre oltre questa altezza (nel dialog modale).
    pub(super) fn scroll_max_h(mut self, h: Pixels) -> Self {
        self.scroll_max_h = Some(h);
        self
    }

    /// Contenuto senza cornice: quello che sta dentro la finestra modale o dentro la cornice in linea.
    pub(super) fn content(self, cx: &App) -> Div {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let title = { let t = self.title.clone(); div().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).probe(|| Probe::new(Role::Heading).text(t).level(2)).child(self.title) };
        let head = match self.icon {
            Some((i, tone)) => div().flex().items_center().gap(sp.s2_5).child(icon(i).color(tone.color(&p))).child(title),
            None => title,
        };
        div()
            .flex()
            .flex_col()
            .gap(sp.s4)
            .p(sp.s5)
            .child(div().flex().flex_col().gap(sp.s1_5).child(head).children(self.detail.map(|t| div().type_style(k.theme.type_scale.body, None).text_color(p.fg2).child(t))))
            .children(self.body.map(|b| match self.scroll_max_h {
                Some(max_h) => crate::inspect::tracked(div().id("kosmos-dialog-body").max_h(max_h).overflow_y_scroll().child(b), "kosmos-dialog-body", crate::inspect::ScrollAxis::Y),
                None => b,
            }))
            .when(!self.actions.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(sp.s2)
                        
                        .children(self.actions),
                )
            })
    }
}

impl RenderOnce for DialogCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let w = self.width.unwrap_or(s.bp_sm);
        div()
            .w(w)
            .max_w_full()
            .rounded(s.r_xl)
            .bg(p.float)
            .border_1()
            .border_color(p.line_strong)
            .shadow(p.shadow(Elevation::Float, s.card_shadow))
            .child(self.content(cx))
    }
}
