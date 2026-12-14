use crate::tokens::mix;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{IconName, IconSource, Tone, icon};
use crate::Kosmos;
use crate::inspect::{Inspect, Probe, Role};

/// Avviso in linea (non un toast): fondo tenue del tono, icona, titolo opzionale e testo o figli arbitrari.
/// `Tone::Ok` successo, `Warn` avviso, `Err` errore, `Accent`/`Neutral`/`Highlight` informazione.
#[derive(IntoElement)]
pub struct Callout {
    tone: Tone,
    icon: Option<IconSource>,
    title: Option<SharedString>,
    text: Option<SharedString>,
    action: Option<AnyElement>,
    marked: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Callout {
    pub fn new(tone: Tone) -> Self {
        Self { tone, icon: None, title: None, text: None, action: None, marked: false, style: StyleRefinement::default(), children: Vec::new() }
    }

    /// Cambia il tono dopo la costruzione (`Callout::new(tone)` lo dà subito).
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Scorciatoie per i quattro casi comuni.
    pub fn info(text: impl Into<SharedString>) -> Self {
        Self::new(Tone::Accent).text(text)
    }

    pub fn success(text: impl Into<SharedString>) -> Self {
        Self::new(Tone::Ok).text(text)
    }

    pub fn warning(text: impl Into<SharedString>) -> Self {
        Self::new(Tone::Warn).text(text)
    }

    pub fn error(text: impl Into<SharedString>) -> Self {
        Self::new(Tone::Err).text(text)
    }

    /// Icona diversa da quella del tono.
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    pub fn title(mut self, t: impl Into<SharedString>) -> Self {
        self.title = Some(t.into());
        self
    }

    pub fn text(mut self, t: impl Into<SharedString>) -> Self {
        self.text = Some(t.into());
        self
    }

    /// Elemento d'azione a destra (un `Button` per riprovare, chiudere...).
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.action = Some(a.into_any_element());
        self
    }

    /// Resa «tipizzata» del mockup di Studio: barra piena a sinistra, bordo tenue del tono e titolo in maiuscoletto del
    /// colore del tono (per una domanda di controllo, una definizione). Senza, resta il fondo tenue di sempre.
    pub fn marked(mut self, marked: bool) -> Self {
        self.marked = marked;
        self
    }

    fn default_icon(tone: Tone) -> IconName {
        match tone {
            Tone::Ok => IconName::CircleCheck,
            Tone::Warn => IconName::TriangleAlert,
            Tone::Err => IconName::CircleX,
            _ => IconName::Info,
        }
    }
}

impl Styled for Callout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Callout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Callout {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let c = self.tone.color(&p);
        let mut el = div()
            .flex()
            .items_start()
            .gap(sp.s2_5)
            .min_w_0()
            .px(sp.s3)
            .py(sp.s2_5)
            .rounded(s.r_md)
            .bg(p.soft(c))
            .when(self.marked, |d| d.relative().overflow_hidden().border_1().border_color(mix(p.surface, c, 0.26)).child(div().absolute().top_0().bottom_0().left_0().w(s.bar).bg(c)))
            .probe(|| {
                let pr = Probe::new(Role::Alert);
                match self.title.as_ref().or(self.text.as_ref()) {
                    Some(t) => pr.text(t.clone()),
                    None => pr,
                }
            })
            .type_style(k.theme.type_scale.small, None)
            .text_color(p.fg)
            .child(div().flex_none().h(k.theme.type_scale.small.size * 1.5).flex().items_center().child(icon(self.icon.unwrap_or_else(|| Self::default_icon(self.tone).into())).size(s.icon * 0.9).color(c)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .flex_1()
                    .min_w_0()
                    .gap(sp.s1)
                    .children(self.title.map(|t| {
                        if self.marked {
                            div().type_style(k.theme.type_scale.eyebrow, None).font_weight(FontWeight::SEMIBOLD).text_color(c).child(t.to_uppercase())
                        } else {
                            div().font_weight(FontWeight::SEMIBOLD).text_color(c).child(t)
                        }
                    }))
                    .children(self.text)
                    .children(self.children),
            )
            .children(self.action.map(|a| div().flex_none().child(a)));
        el.style().refine(&self.style);
        el
    }
}
