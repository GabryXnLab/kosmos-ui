use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::Kosmos;
use crate::inspect::{Inspect, Probe, Role};

/// Occhiello maiuscolo (semibold `fg3`) da solo: etichetta di una sezione o di un gruppo di righe.
#[derive(IntoElement)]
pub struct SectionLabel {
    text: SharedString,
}

impl SectionLabel {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for SectionLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        div()
            .type_style(k.theme.type_scale.eyebrow, None)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.fg3)
            .child(self.text.to_uppercase())
    }
}

/// Larghezza sotto la quale il titolo di una `SectionHeader` non si restringe più: l'azione va a capo.
const TITLE_MIN_W: f32 = 140.;

/// Eyebrow maiuscolo, titolo e un'azione a destra.
#[derive(IntoElement)]
pub struct SectionHeader {
    eyebrow: Option<SharedString>,
    title: SharedString,
    action: Option<AnyElement>,
}

impl SectionHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { eyebrow: None, title: title.into(), action: None }
    }

    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(e.into());
        self
    }

    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.action = Some(a.into_any_element());
        self
    }

    /// Di serie: dalla v1.2.2 ogni azione resta sulla riga del titolo se ci sta com'è (base = il suo contenuto) e solo allora
    /// scende sotto; non serve più chiamarlo, resta per compatibilità.
    pub fn compact_action(self) -> Self {
        self
    }
}

impl RenderOnce for SectionHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        // Titolo e azione (chip, controlli) stanno sulla stessa riga finché il titolo, che va a capo se serve, non scende
        // sotto `TITLE_MIN_W`: solo allora l'azione va a capo sotto.
        // L'azione prende lo spazio avanzato: chip che vanno a capo li spezza un elemento alla volta, il titolo resta su una riga.
        div()
            .probe(|| Probe::new(Role::Heading).text(self.title.clone()).level(2))
            .flex()
            .flex_wrap()
            .items_start()
            .justify_between()
            .gap_x(sp.s4)
            .gap_y(sp.s2)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(sp.s0_5)
                    .min_w(px(TITLE_MIN_W))
                    .max_w_full()
                    .when_some(self.eyebrow, |d, e| d.child(div().truncate().child(SectionLabel::new(e))))
                    .child(div().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(self.title)),
            )
            // Base = contenuto dell'azione: una breve sta sulla riga del titolo, una larga scende sotto (a tutta larghezza, allineata a
            // destra) e si restringe/va a capo dentro la card (`min_w_0`, `max_w_full`), mai fuori.
            .children(self.action.map(|a| div().flex().flex_grow_1().flex_shrink_1().min_w_0().justify_end().child(div().min_w_0().max_w_full().child(a))))
    }
}
