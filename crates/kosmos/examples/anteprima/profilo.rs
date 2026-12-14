//! Schermata «Profilo» dell'anteprima (`docs/anteprima.html`, `data-screen="profilo"`): tratti con incertezza, prove e correzione.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

/// (testo, tono e etichetta, inizio e larghezza della banda in %, punto in %, icona e prova, azione)
type Trait = (&'static str, Tone, &'static str, f32, f32, f32, IconName, &'static str, &'static str);

const TRAITS: [Trait; 3] = [
    ("Capisci meglio partendo da un esempio", Tone::Accent, "probabile", 58., 28., 72., IconName::Eye, "osservato in 14 sessioni", "Non è vero"),
    ("Studi meglio la sera", Tone::Ok, "confermato", 76., 16., 84., IconName::MessageCircle, "l'hai detto tu, 3 volte", "Modifica"),
    ("Salti i passaggi algebrici", Tone::Warn, "incerto", 30., 44., 52., IconName::PenLine, "6 esercizi su 19", "Non è vero"),
];

pub struct Profilo {
    marked: Vec<bool>,
}

impl Profilo {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self { marked: vec![false; TRAITS.len()] }
    }
}

impl Render for Profilo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let honest = div()
            .flex()
            .items_start()
            .gap_3()
            .p_4()
            .rounded(s.r_lg)
            .bg(p.soft(p.accent))
            .text_color(p.fg)
            .child(icon(IconName::ShieldCheck).color(p.accent))
            .child(div().flex_1().child("Qui ci sono solo tratti utili per insegnarti, ognuno con la sua incertezza e le prove. Puoi correggerli o cancellarli: Athena non tiene nient'altro."));
        let cards = TRAITS.iter().enumerate().map(|(i, &(text, tone, label, from, width, point, ic, why, act))| {
            let marked = self.marked[i];
            let track = div().relative().h_2().rounded_full().bg(p.raised).border_1().border_color(p.line);
            let track = track
                .child(div().absolute().top_0().h_full().rounded_full().left(relative(from / 100.)).w(relative(width / 100.)).bg(p.soft(tone.color(&p))))
                .child(div().absolute().top(px(-4.)).size(px(14.)).ml(px(-7.)).rounded_full().left(relative(point / 100.)).bg(tone.color(&p)).border_2().border_color(p.surface));
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(div().flex().items_start().gap_2().child(div().flex_1().min_w_0().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(text)).child(div().flex_none().child(Pill::new(label).tone(tone))))
                .child(track)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .justify_between()
                        .gap_2()
                        .text_size(k.theme.type_scale.small.size)
                        .text_color(p.fg3)
                        .child(div().flex().items_center().gap_1().child(icon(ic).size(k.theme.type_scale.small.size)).child(why))
                        .child(
                            Button::new(("trait-act", i), if marked { "Segnato come sbagliato" } else { act })
                                .size(ButtonSize::Sm)
                                .on_click(cx.listener(move |t, _, _, cx| {
                                    t.marked[i] = !t.marked[i];
                                    cx.notify();
                                })),
                        ),
                )
        });
        Page::new("Profilo").eyebrow("Quello che Athena pensa di te").child(honest).child(CardGrid::new().items(cards))
    }
}
