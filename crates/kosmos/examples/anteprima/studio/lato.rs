//! Pannello laterale della schermata Studio: concetto, fonti usate, come ti sto spiegando.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub fn panel(cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let (p, s) = (*k.palette(), k.theme.shape);
    let h3 = |t: &'static str| div().text_size(k.theme.type_scale.title.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(t);
    let prereq = |ic: IconName, tone: Tone, name: &'static str, status: &'static str| {
        div()
            .flex()
            .items_center()
            .gap_2p5()
            .px_2p5()
            .py_2()
            .rounded(s.r_sm)
            .bg(p.raised)
            .child(icon(ic).size(s.icon * 0.8).color(tone.color(&p)))
            .child(div().flex_1().child(name))
            .child(Pill::new(status).tone(tone))
    };
    let src = |i: usize, ic: IconName, name: &'static str, detail: &'static str| {
        div()
            .flex()
            .items_center()
            .gap_2p5()
            .py_2()
            .when(i > 0, |d| d.border_t_1().border_color(p.line))
            .text_size(k.theme.type_scale.small.size)
            .child(icon(ic).size(s.icon * 0.8).color(p.fg3))
            .child(div().flex_1().child(name))
            .child(div().text_color(p.fg3).child(detail))
    };
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_3()
        .w(px(290.))
        .child(
            Card::new()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(ProgressRing::new(0.62).size(px(56.)))
                        .child(
                            div()
                                .child(div().text_size(k.theme.type_scale.small.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child("CONCETTO"))
                                .child(h3("Teorema di Lagrange")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .mt_3()
                        .child(prereq(IconName::CircleCheck, Tone::Ok, "Continuità", "solido"))
                        .child(prereq(IconName::CircleCheck, Tone::Ok, "Derivabilità", "solido"))
                        .child(prereq(IconName::CircleDashed, Tone::Warn, "Teorema di Rolle", "incerto")),
                ),
        )
        .child(
            Card::new().child(h3("Fonti usate")).child(
                div()
                    .mt_1p5()
                    .child(src(0, IconName::BookOpen, "Bramanti, Analisi 1", "p. 210-214"))
                    .child(src(1, IconName::PenLine, "Appunti a mano", "lez. 12"))
                    .child(src(2, IconName::Globe, "Verifica sul web", "2 conferme")),
            ),
        )
        .child(
            Card::new().child(h3("Come ti sto spiegando")).child(
                div()
                    .mt_1p5()
                    .text_size(k.theme.type_scale.small.size)
                    .text_color(p.fg2)
                    .child("Prima un grafico, poi la formula: con te funziona meglio.")
                    .child(div().mt_2().child(Button::new("see-profile", "Vedi profilo").ghost())),
            ),
        )
}
