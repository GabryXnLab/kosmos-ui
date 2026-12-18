use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};
use crate::tokens::mix;
use crate::{IconName, Kosmos, PageHeaderStyle, icon};

type Back = (SharedString, Rc<dyn Fn(&mut Window, &mut App)>);

/// Intestazione di pagina da sola: occhiello, titolo, sottotitolo a sinistra, azioni a destra. È quella che `Page` usa al suo
/// interno; serve quando la pagina non è una `Page` (corpo e scorrimento propri) ma la testata deve essere la stessa.
/// Margini, distanza, a-capo delle azioni e peso del sottotitolo vengono dal tema (`page_header_*`, `page_*_text`).
#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    eyebrow: Option<SharedString>,
    subtitle: Option<SharedString>,
    actions: Vec<AnyElement>,
    embedded: bool,
    back: Option<Back>,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), eyebrow: None, subtitle: None, actions: Vec::new(), embedded: false, back: None }
    }

    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(e.into());
        self
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Freccia indietro davanti al titolo, con l'etichetta della pagina precedente («Progetti»): per le pagine di
    /// dettaglio raggiunte da un elenco. Di solito chiama `History::back`.
    pub fn back(mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.back = Some((label.into(), Rc::new(f)));
        self
    }

    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }

    /// `Page` mette già margini laterali e alto sulla sua colonna: l'intestazione porta solo il margine basso.
    pub(crate) fn embedded(mut self) -> Self {
        self.embedded = true;
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = self.title.clone();
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let wrap = c.page_header == PageHeaderStyle::Wrapping;
        let embedded = self.embedded;
        let back = self.back.map(|(label, f)| {
            Control::new("kosmos-page-back".into(), label.clone(), Role::Button).activate(Some(Box::new(move |_, w, cx| f(w, cx)))).build(s.r_sm, window, cx, move |lv, d| {
                d.flex().flex_none().items_center().gap(sp.s1).min_h(c.min_target).mb(sp.s2).self_start()
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(mix(p.fg2, p.fg, lv.hover))
                    .child(icon(IconName::ArrowLeft).size(s.icon * 0.8).color(p.fg2))
                    .child(label)
            })
        });
        div()
            .flex()
            .when(wrap, |d| d.flex_wrap().items_center())
            .when(!wrap, |d| d.items_end().justify_between())
            .gap(sp.s4)
            .when(!embedded, |d| d.px(s.page_pad).pt(if wrap { sp.s5 } else { s.page_pad }).pb(sp.s4))
            .when(embedded && wrap, |d| d.pb(sp.s4))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .when(!wrap || self.eyebrow.is_some(), |d| d.gap(sp.s1))
                    .when(wrap, |d| d.flex_1().min_w(s.card_min_w))
                    .when(!wrap, |d| d.min_w_0())
                    .when_some(back, |d, b| d.child(b))
                    .when_some(self.eyebrow, |d, e| {
                        d.child(div().type_style(k.theme.type_scale.eyebrow, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child(e.to_uppercase()))
                    })
                    .child(div().type_style(k.theme.type_scale.display, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).probe(|| Probe::new(Role::Heading).text(title).level(1)).child(self.title))
                    .when_some(self.subtitle, |d, t| d.child(div().type_style(if wrap { k.theme.type_scale.small } else { k.theme.type_scale.lead }, None).when_some(c.note_ink.color(&p), |d, c| d.text_color(c)).child(t))),
            )
            .map(|d| match (wrap, self.actions.is_empty()) {
                (_, true) => d,
                // Azioni come figli diretti: a capo una alla volta, come la riga a capo di Riftgate prima di K7.1c.
                (true, false) => d.children(self.actions),
                (false, false) => d.child(div().flex().flex_none().items_center().gap(sp.s2).children(self.actions)),
            })
    }
}
