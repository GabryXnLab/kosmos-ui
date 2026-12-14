//! Schermata «Oggi» dell'anteprima (`docs/anteprima.html`, `data-screen="oggi"`).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Toast};
use kosmos::tokens::mix;
use kosmos::*;

use crate::dati::SUBJECTS;

pub struct Oggi;

impl Oggi {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}

fn stat(icon_name: IconName, tone: Tone, label: &str, value: &str, note: &str, cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let (p, s) = (*k.palette(), k.theme.shape);
    let c = tone.color(&p);
    Card::new().fill().child(
        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_color(p.fg2)
                    .text_size(k.theme.type_scale.small.size)
                    .child(div().flex().items_center().justify_center().size(px(34.)).rounded(s.r_md).bg(p.soft(c)).child(icon(icon_name).size(s.icon).color(c)))
                    .child(label.to_string()),
            )
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap_1()
                    .child(div().font_family(k.theme.fonts.mono).text_size(k.theme.type_scale.display.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(value.to_string()))
                    .child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(note.to_string())),
            ),
    )
}

fn slot(time: &str, title: &str, sub: &str, end: impl IntoElement, now: bool, cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let (p, s) = (*k.palette(), k.theme.shape);
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2p5()
        .rounded(s.r_md)
        .bg(if now { p.soft(p.accent) } else { p.raised })
        .child(
            div()
                .w(px(52.))
                .font_family(k.theme.fonts.mono)
                .text_size(k.theme.type_scale.small.size)
                .text_color(if now { p.accent } else { p.fg3 })
                .when(now, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(time.to_string()),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(title.to_string()))
                .child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg2).child(sub.to_string())),
        )
        .child(end)
}

fn quote(text: &str, cx: &App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let (p, s) = (*k.palette(), k.theme.shape);
    div().px_1p5().rounded(s.r_xs).bg(p.soft(p.warn)).text_color(p.fg).font_family(k.theme.fonts.mono).child(text.to_string())
}

impl Render for Oggi {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let crumb = |t: &'static str| div().text_color(p.fg2).child(t);
        let chevron = || icon(IconName::ChevronRight).size(px(14.)).color(p.fg3);
        let hero = div()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded(s.r_xl)
            .bg(mix(p.surface, p.accent, 0.1))
            .shadow(p.shadow(Elevation::Card, s.card_shadow))
            .when(!s.card_shadow, |d| d.border_1().border_color(p.line))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_size(k.theme.type_scale.small.size)
                    .child(Pill::new("Riprendi").tone(Tone::Accent).icon(IconName::Play))
                    .child(crumb("Analisi 1"))
                    .child(chevron())
                    .child(crumb("Derivate"))
                    .child(chevron())
                    .child(crumb("Teoremi fondamentali")),
            )
            .child(
                div()
                    .text_size(k.theme.type_scale.heading.size)
                    .line_height(relative(1.2))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.fg)
                    .child("Teorema di Lagrange: hai capito l'enunciato, manca il perché delle ipotesi."),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .text_size(k.theme.type_scale.small.size)
                                    .text_color(p.fg2)
                                    .child("Padronanza del concetto")
                                    .child(div().font_family(k.theme.fonts.mono).child("62%")),
                            )
                            .child(ProgressBar::new(Some(0.62))),
                    )
                    .child(Button::new("continua", "Continua con il tutor").primary().icon(IconName::Sparkles)),
            );
        let stats = MetricRow::new()
            .tile(stat(IconName::Layers, Tone::Accent, "Ripassi dovuti", "14", "≈ 22 min", cx))
            .tile(stat(IconName::Flame, Tone::Highlight, "Giorni di fila", "9", "record 12", cx))
            .tile(stat(IconName::Target, Tone::Ok, "Esercizi giusti", "81%", "7 giorni", cx));
        let plan = Card::new().fill().child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child("Piano di oggi"))
                        .child(Pill::new("3 blocchi · 1 h 35")),
                )
                .child(slot("16:00", "Ripasso a intervalli", "14 carte · Analisi, Fisica", Pill::new("Fatto").tone(Tone::Ok).icon(IconName::Check), false, cx))
                .child(slot("18:30", "Lagrange e Cauchy", "Spiegazione e 4 esercizi guidati", Button::new("inizia", "Inizia").primary().size(ButtonSize::Sm), true, cx))
                .child(slot("21:00", "Moto del proiettile", "Simulazione e 3 problemi", Pill::new("45 min"), false, cx)),
        );
        let toast_btn = |id: &'static str, label: &'static str, msg: &'static str| {
            Button::new(id, label).on_click(move |_, w, cx| overlays::toast(Toast::new(msg), w, cx))
        };
        let doubts = Card::new().fill().child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child("Dubbi sulla lettura"))
                        .child(Pill::new("3 da confermare").tone(Tone::Warn)),
                )
                .child(div().text_color(p.fg2).child("Nei tuoi appunti a mano ho letto passaggi che non mi convincono."))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .rounded(s.r_md)
                        .bg(p.raised)
                        .child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg2).child("Appunti Fisica · pag. 7"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .text_color(p.fg)
                                .child(div().flex().flex_wrap().items_center().child("Ho letto\u{a0}").child(quote("v = v₀ + a·t²", cx)).child(", ma per un moto uniformemente"))
                                .child(div().flex().flex_wrap().items_center().child("accelerato dovrebbe essere\u{a0}").child(quote("v = v₀ + a·t", cx)).child(".")),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(toast_btn("correggi", "Correggi", "Correzione salvata negli appunti"))
                                .child(toast_btn("giusto", "È giusto così", "Lasciato come scritto")),
                        ),
                ),
        );
        let rings = SUBJECTS.iter().enumerate().map(|(i, sub)| {
            div()
                .id(("ringc", i))
                .flex_1()
                .flex()
                .items_center()
                .gap_3()
                .p_2p5()
                .rounded(s.r_lg)
                .bg(p.raised)
                .cursor_pointer()
                .hover(move |st| st.bg(p.hover))
                .child(ProgressRing::new(sub.progress).size(px(52.)).color(p.series(i)))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(sub.name))
                        .child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(sub.exam)),
                )
        });
        let subjects = Card::new().child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child("Le tue materie"))
                        .child(Button::new("tutte", "Tutte")),
                )
                .child(div().flex().gap_2p5().children(rings)),
        );
        Page::new("Buonasera. Mancano 39 giorni all'esame di Fisica 1.")
            .eyebrow("Lunedì 9 novembre")
            .child(hero)
            .child(stats)
            .child(div().flex().gap_4().child(div().w(relative(0.555)).flex_none().child(plan)).child(div().flex().flex_1().min_w_0().child(doubts)))
            .child(subjects)
    }
}
