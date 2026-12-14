use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{IconName, IconSource, icon};
use crate::Kosmos;

/// Un controllo sotto la figura: etichetta a sinistra, valore in mono a destra, sotto il controllo vero e proprio
/// (di solito uno [`ControlledSlider`](super::ControlledSlider) o uno `Slider`). Più controlli stanno in riga in parti uguali.
#[derive(IntoElement)]
pub struct FigureControl {
    label: SharedString,
    value: SharedString,
    control: AnyElement,
}

impl FigureControl {
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self { label: label.into(), value: value.into(), control: control.into_any_element() }
    }
}

impl RenderOnce for FigureControl {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(sp.s1)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg2)
                    .child(self.label)
                    .child(div().font_family(k.theme.fonts.mono).text_color(p.fg).child(self.value)),
            )
            .child(self.control)
    }
}

/// Blocco grafico dentro un messaggio o una pagina: intestazione (icona, titolo, nota, azioni a destra), corpo arbitrario
/// (un `Plot`, un canvas dell'app) di altezza fissa, riga di controlli e piè libero (es. «Calcolato dal motore»).
#[derive(IntoElement)]
pub struct FigureCard {
    title: SharedString,
    icon: IconSource,
    note: Option<SharedString>,
    actions: Vec<AnyElement>,
    body_h: Option<Pixels>,
    controls: Vec<FigureControl>,
    footer: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl FigureCard {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: IconName::ChartLine.into(),
            note: None,
            actions: Vec::new(),
            body_h: None,
            controls: Vec::new(),
            footer: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = name.into();
        self
    }

    /// Testo secondario accanto al titolo (es. «sposta a e b»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
        self.note = Some(n.into());
        self
    }

    /// Azione a destra dell'intestazione (di solito un `IconButton` con tooltip: apri, stacca, schermo intero).
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }

    /// Altezza del corpo; senza, il corpo prende quella dei figli.
    pub fn body_height(mut self, h: Pixels) -> Self {
        self.body_h = Some(h);
        self
    }

    pub fn control(mut self, c: FigureControl) -> Self {
        self.controls.push(c);
        self
    }

    /// Riga sotto i controlli.
    pub fn footer(mut self, f: impl IntoElement) -> Self {
        self.footer = Some(f.into_any_element());
        self
    }
}

impl Styled for FigureCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// I figli sono il corpo della figura.
impl ParentElement for FigureCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FigureCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let mut el = div()
            .flex()
            .flex_col()
            .min_w_0()
            .rounded(s.r_lg)
            .bg(p.raised)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s2)
                    .pl(sp.s3_5)
                    .pr(sp.s2_5)
                    .py(sp.s2_5)
                    .type_style(k.theme.type_scale.small, None)
                    .text_color(p.fg2)
                    .child(icon(self.icon).size(s.icon * 0.8).color(p.fg2))
                    .child(div().text_color(p.fg).font_weight(FontWeight::SEMIBOLD).child(self.title))
                    .children(self.note)
                    .child(div().flex().ml_auto().children(self.actions)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .px(sp.s2)
                    .when_some(self.body_h, |d, h| d.h(h).flex_none())
                    .children(self.children),
            )
            .when(!self.controls.is_empty(), |d| d.child(div().flex().gap(sp.s6).px(sp.s3_5).pt(sp.s1).children(self.controls)))
            .children(self.footer.map(|f| div().flex().items_center().gap(sp.s3).px(sp.s3_5).py(sp.s2).child(f)));
        el.style().refine(&self.style);
        el
    }
}
