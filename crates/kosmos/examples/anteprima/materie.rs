//! Schermata «Materie» dell'anteprima (`docs/anteprima.html`, `data-screen="materie"`).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

use crate::dati::SUBJECTS;

/// (fonti, concetti) per materia, nello stesso ordine di `SUBJECTS`.
const COUNTS: [(u32, u32); 4] = [(9, 142), (7, 96), (5, 88), (2, 40)];

pub struct Materie;

impl Materie {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for Materie {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let cards = SUBJECTS.iter().zip(COUNTS).enumerate().map(|(i, (sub, (sources, concepts)))| {
            let c = p.series(i);
            let meta = |t: String| div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(t);
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .size_10()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(s.r_md)
                        .bg(p.soft(c))
                        .child(icon(sub.icon).size(s.icon * 1.2).color(c)),
                )
                .child(div().text_size(k.theme.type_scale.title.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(sub.name))
                .child(ProgressBar::new(Some(sub.progress)).color(c).id(("subject-bar", i)))
                .child(
                    div()
                        .flex()
                        .gap_2p5()
                        .child(meta(format!("{sources} fonti")))
                        .child(meta(format!("{concepts} concetti")))
                        .child(div().ml_auto().child(meta(format!("{:.0}%", sub.progress * 100.)))),
                )
        });
        let source = |ic: IconName, tone: Tone, name: &'static str, detail: &'static str, status: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .py_2()
                .child(
                    div()
                        .size_9()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .rounded(s.r_sm)
                        .bg(p.soft(tone.color(&p)))
                        .child(icon(ic).size(s.icon).color(tone.color(&p))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_color(p.fg).font_weight(FontWeight::MEDIUM).child(name))
                        .child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(detail)),
                )
                .child(status)
        };
        let ocr = div().font_family(k.theme.fonts.mono).text_size(k.theme.type_scale.small.size).text_color(p.fg3).child("41%");
        Page::new("Materie e fonti")
            .eyebrow("4 materie · 23 fonti")
            .action(Button::new("new-subject", "Nuova materia").primary().icon(IconName::Plus))
            .child(CardGrid::new().items(cards))
            .child(
                Card::new()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_size(k.theme.type_scale.title.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child("Fonti di Fisica 1"))
                            .child(Pill::new("7")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .mt_2()
                            .child(source(
                                IconName::BookOpen,
                                Tone::Accent,
                                "Mazzoldi, Fisica I",
                                "PDF · 612 pagine · letto e verificato",
                                Pill::new("Pronto").tone(Tone::Ok).icon(IconName::Check).into_any_element(),
                            ))
                            .child(source(
                                IconName::PenLine,
                                Tone::Highlight,
                                "Appunti a mano, lezioni 1-14",
                                "38 foto · OCR del manoscritto",
                                Pill::new("3 dubbi").tone(Tone::Warn).into_any_element(),
                            ))
                            .child(source(
                                IconName::Presentation,
                                Tone::Ok,
                                "Slide del corso, parte 2",
                                "PDF · lettura in corso",
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(icon(IconName::LoaderCircle).size(s.icon * 0.8).color(p.accent))
                                    .child(ocr)
                                    .into_any_element(),
                            )),
                    )
                    .child(
                        div()
                            .mt_3()
                            .py_5()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1()
                            .rounded(s.r_lg)
                            .border_1()
                            .border_dashed()
                            .border_color(p.line_strong)
                            .child(icon(IconName::Upload).size(s.icon * 1.4).color(p.fg3))
                            .child(div().text_color(p.fg).font_weight(FontWeight::MEDIUM).child("Trascina qui PDF, foto o appunti"))
                            .child(
                                div()
                                    .text_size(k.theme.type_scale.small.size)
                                    .text_color(p.fg3)
                                    .child("Li leggo, controllo gli errori di lettura e verifico i contenuti sul web"),
                            ),
                    ),
            )
    }
}
