use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{Button, IconSource, icon};
use crate::{Elevation, Kosmos};
use crate::labels::{Labels, fill};
use crate::modules::TourLabels;

type OnClickFn = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// La scheda di una guida a passi: titolo della guida, «passo n di N» con puntini, titolo e testo del passo, elemento
/// indicato della schermata, Indietro / Chiudi / Avanti (Fine all'ultimo passo, testi di `TourLabels`). Non decide niente: i passi e il loro
/// avanzamento sono della vista. `overlay(true)` la dà larga e con ombra (da mettere sopra un velo); senza, è un blocco
/// dentro un dialog. Indietro compare solo se c'è `on_back`.
#[derive(IntoElement)]
pub struct TourCard {
    id: SharedString,
    guide: SharedString,
    title: SharedString,
    text: SharedString,
    position: usize,
    total: usize,
    highlight: Option<(IconSource, SharedString)>,
    intro: Option<SharedString>,
    notice: Option<SharedString>,
    overlay: bool,
    labels: Option<TourLabels>,
    on_back: Option<OnClickFn>,
    on_next: Option<OnClickFn>,
    on_close: Option<OnClickFn>,
}

impl TourCard {
    /// `guide` = nome della guida; `title` e `text` = il passo corrente. Di partenza passo 1 di 1.
    pub fn new(id: impl Into<SharedString>, guide: impl Into<SharedString>, title: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            guide: guide.into(),
            title: title.into(),
            text: text.into(),
            position: 1,
            total: 1,
            highlight: None,
            intro: None,
            notice: None,
            overlay: false,
            labels: None,
            on_back: None,
            on_next: None,
            on_close: None,
        }
    }

    /// Passo corrente (da 1) e numero dei passi.
    pub fn step(mut self, position: usize, total: usize) -> Self {
        self.total = total.max(1);
        self.position = position.clamp(1, self.total);
        self
    }

    /// «Nella schermata»: l'elemento che il passo indica, con la sua icona.
    pub fn highlight(mut self, name: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
        self.highlight = Some((name.into(), label.into()));
        self
    }

    /// Riga di contesto (a chi serve la guida), mostrata solo al primo passo.
    pub fn intro(mut self, text: impl Into<SharedString>) -> Self {
        self.intro = Some(text.into());
        self
    }

    /// Avviso in tono `warn` sotto il testo.
    pub fn notice(mut self, text: impl Into<SharedString>) -> Self {
        self.notice = Some(text.into());
        self
    }

    /// Testi dei pulsanti e dell'intestazione; senza, quelli di `Labels::tour`.
    pub fn labels(mut self, labels: TourLabels) -> Self {
        self.labels = Some(labels);
        self
    }

    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    pub fn on_back(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(f));
        self
    }

    pub fn on_next(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_next = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for TourCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let l = self.labels.clone().unwrap_or_else(|| Labels::get(cx).tour.clone());
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let btn = |n: u64, label: SharedString| Button::new(ElementId::NamedInteger(self.id.clone(), n), label);
        let dots = div().flex().items_center().gap(sp.s1).children((1..=self.total).map(|i| {
            div().size(s.r_sm * 0.75).rounded_full().bg(if i == self.position { p.accent } else { p.line_strong })
        }));
        let first = self.position == 1;
        let mut left: Vec<AnyElement> = Vec::new();
        if let Some(f) = self.on_back {
            left.push(btn(0, l.back.clone()).ghost().on_click(move |e, w, cx| f(e, w, cx)).into_any_element()); // componente: Button
        }
        let mut close = btn(1, l.close.clone()).ghost();
        if let Some(f) = self.on_close {
            close = close.on_click(move |e, w, cx| f(e, w, cx)); // componente: Button
        }
        left.push(close.into_any_element());
        let mut next = btn(2, if self.position == self.total { l.done.clone() } else { l.next.clone() }).primary();
        if let Some(f) = self.on_next {
            next = next.on_click(move |e, w, cx| f(e, w, cx)); // componente: Button
        }
        div()
            .when(self.overlay, |d| d.w(s.inspector_w * 1.6).max_w_full().shadow(p.shadow(Elevation::Modal, s.card_shadow)))
            .p(if self.overlay { s.page_pad } else { s.r_xl })
            .rounded(s.r_xl)
            .bg(if self.overlay { p.float } else { p.raised })
            .border_1()
            .border_color(p.line_strong)
            .flex()
            .flex_col()
            .gap(sp.s3)
            .type_style(k.theme.type_scale.body, None)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(fill(&fill(&fill(&l.step_of, "guide", &self.guide), "n", self.position), "total", self.total)))
                    .child(dots),
            )
            .child(div().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(self.title))
            .child(div().text_color(p.fg2).child(self.text))
            .when_some(self.highlight, |d, (name, label)| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(sp.s2)
                        .px(sp.s3)
                        .py(sp.s2)
                        .rounded(s.control_radius())
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line_strong)
                        .child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(l.on_screen.clone()))
                        .child(icon(name).color(p.fg2))
                        .child(div().font_weight(FontWeight::MEDIUM).text_color(p.fg).child(label)),
                )
            })
            .when(first, |d| d.children(self.intro.map(|t| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(t))))
            .children(self.notice.map(|n| div().type_style(k.theme.type_scale.small, None).text_color(p.warn).child(n)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(sp.s1)
                    .child(div().flex().gap(sp.s2).children(left))
                    .child(next),
            )
    }
}
