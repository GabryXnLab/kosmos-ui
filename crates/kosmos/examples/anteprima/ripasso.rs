//! Schermata «Ripasso» dell'anteprima (`docs/anteprima.html`, `data-screen="ripasso"`).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Toast};
use kosmos::tokens::mix;
use kosmos::*;

/// (materia · argomento, domanda, risposta)
const CARDS: [(&str, &str, &str); 3] = [
    ("Analisi 1 · enunciato", "Enuncia il teorema di Rolle", "Se f è continua su [a, b], derivabile su (a, b) e f(a) = f(b), esiste c in (a, b) con f′(c) = 0."),
    ("Fisica 1 · unità", "Unità di misura del momento d'inerzia", "kg·m², perché I = Σ mᵢ rᵢ²."),
    ("Geometria e algebra · teoria", "Quando una matrice quadrata è invertibile?", "Se e solo se det A ≠ 0, cioè quando le colonne sono linearmente indipendenti."),
];
const TOTAL: usize = 14;
const RATES: [(&str, &str, &str); 4] =
    [("Di nuovo", "1 min", "1 minuto"), ("Difficile", "6 min", "6 minuti"), ("Bene", "1 g", "1 giorno"), ("Facile", "4 g", "4 giorni")];
const CARD_W: f32 = 560.;

pub struct Ripasso {
    index: usize,
    flipped: bool,
}

impl Ripasso {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { index: 0, flipped: false }
    }
}

impl Render for Ripasso {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let (subject, question, answer) = CARDS[self.index % CARDS.len()];
        let flipped = self.flipped;
        let this = cx.entity();

        let progress = div()
            .w_full()
            .flex()
            .items_center()
            .gap_3()
            .text_size(k.theme.type_scale.small.size)
            .text_color(p.fg2)
            .child(div().font_family(k.theme.fonts.mono).child(format!("{} / {TOTAL}", self.index + 1)))
            .child(div().flex_1().child(ProgressBar::new(Some((self.index + 1) as f32 / TOTAL as f32)).id("ripasso-bar")))
            .child(subject.split(" · ").next().unwrap_or(subject).to_string());

        let face = if flipped {
            div()
                .bg(mix(p.surface, p.accent, 0.1))
                .child(div().text_size(k.theme.type_scale.small.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child("RISPOSTA"))
                .child(div().max_w(px(420.)).text_size(k.theme.type_scale.body.size * 1.15).line_height(relative(1.55)).text_color(p.fg).child(answer))
        } else {
            div()
                .bg(p.surface)
                .child(div().text_size(k.theme.type_scale.small.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child(subject.to_uppercase()))
                .child(div().max_w(px(380.)).text_size(k.theme.type_scale.heading.size).line_height(relative(1.3)).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(question))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .text_size(k.theme.type_scale.small.size)
                        .text_color(p.fg3)
                        .child(icon(IconName::Hand).size(px(14.)).color(p.fg3))
                        .child("Tocca per girare"),
                )
        };
        let card = face
            .id("flip")
            .w_full()
            .h(px(CARD_W * 10. / 16.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_6()
            .rounded(s.r_xl)
            .shadow(p.shadow(Elevation::Float, true))
            .text_center()
            .cursor_pointer()
            .on_click({
                let this = this.clone();
                move |_, _, cx| this.update(cx, |r, cx| { r.flipped = !r.flipped; cx.notify(); })
            });

        let tones = [p.err, p.warn, p.ok, p.accent];
        let rate = div().w_full().flex().gap_2().when(!flipped, |d| d.opacity(0.35)).children(RATES.iter().enumerate().map(|(i, (label, short, long))| {
            let this = this.clone();
            div()
                .id(("rate", i))
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .gap_0p5()
                .py_2p5()
                .rounded(s.r_lg)
                .text_size(k.theme.type_scale.small.size)
                .bg(p.surface)
                .shadow(p.shadow(Elevation::Card, s.card_shadow))
                .text_color(tones[i])
                .font_weight(FontWeight::SEMIBOLD)
                .when(flipped, |d| {
                    d.cursor_pointer().hover(move |st| st.bg(p.hover)).on_click(move |_, w, cx| {
                        overlays::toast(Toast::new(format!("Prossimo ripasso tra {long}")), w, cx);
                        this.update(cx, |r, cx| { r.index += 1; r.flipped = false; cx.notify(); });
                    })
                })
                .child(*label)
                .child(div().text_size(k.theme.type_scale.small.size * 0.92).font_weight(FontWeight::MEDIUM).text_color(p.fg3).child(*short))
        }));

        Page::new("14 carte, circa 22 minuti")
            .eyebrow("Ripasso a intervalli")
            .action(Pill::new("9 giorni di fila").tone(Tone::Highlight).icon(IconName::Flame))
            .child(
                div().w_full().max_w(px(CARD_W)).mx_auto().flex().flex_col().items_center().gap_4().child(progress).child(card).child(rate),
            )
    }
}
