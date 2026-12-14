//! Pagina «Carta e voti»: `FlipCard` (carta ribaltabile), `RatingRow` (riga dei voti a due righe), `Callout::marked`.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct CartaPage {
    girata: bool,
    ultimo: Option<usize>,
}

impl CartaPage {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self { girata: false, ultimo: None }
    }
}

impl Render for CartaPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let this = cx.entity();
        let eyebrow = |t: &'static str| div().text_size(k.theme.type_scale.small.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child(t);
        let carta = FlipCard::new("carta")
            .label("Enuncia il teorema di Rolle")
            .flipped(self.girata)
            .front(div().flex().flex_col().items_center().gap_3().child(eyebrow("ANALISI 1 · ENUNCIATO")).child(div().text_size(k.theme.type_scale.heading.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child("Enuncia il teorema di Rolle")).child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child("Clic o Spazio per girare")))
            .back(div().flex().flex_col().items_center().gap_3().child(eyebrow("RISPOSTA")).child(div().max_w(px(420.)).text_color(p.fg).child("Se f è continua su [a, b], derivabile su (a, b) e f(a) = f(b), esiste c con f′(c) = 0.")))
            .on_flip({
                let this = this.clone();
                move |g, _, cx| this.update(cx, |t, cx| {
                    t.girata = g;
                    cx.notify();
                })
            });
        let voti = RatingRow::new("voti", [RatingOption::new("Di nuovo", "1 min", Tone::Err), RatingOption::new("Difficile", "6 min", Tone::Warn), RatingOption::new("Bene", "1 g", Tone::Ok), RatingOption::new("Facile", "4 g", Tone::Accent)])
            .enabled(self.girata)
            .on_pick(move |i, _, cx| this.update(cx, |t, cx| {
                t.ultimo = Some(i);
                t.girata = false;
                cx.notify();
            }));
        let nota = self.ultimo.map(|i| format!("Ultimo voto scelto: {}", ["Di nuovo", "Difficile", "Bene", "Facile"][i]));
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .p_6()
            .child(SectionHeader::new("FlipCard e RatingRow"))
            .child(carta)
            .child(div().w_full().max_w(px(560.)).child(voti))
            .children(nota.map(|n| div().text_size(k.theme.type_scale.small.size).text_color(p.fg2).child(n)))
            .child(SectionHeader::new("Callout::marked(true)"))
            .child(
                div().w_full().max_w(px(560.)).child(
                    Callout::new(Tone::Accent).icon(IconSource::lucide("circle-question-mark")).title("Prova tu").marked(true).child("f(x) = x² − 4x è iniettiva su [2, +∞)? Come lo giustifichi?").child(
                        div().flex().gap_2().child(Pill::new("Rispondo io").icon(IconName::PenLine)).child(Pill::new("Dammi un indizio").icon(IconName::Lightbulb)),
                    ),
                ),
            )
    }
}
