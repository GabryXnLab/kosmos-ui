//! Pagina «Novità 1.1.4 (a)»: sparkline liscia, a barre e a strisce, `Card::aura`/`dashed`, `ProgressRing` (ignoto, 25/54/83 %),
//! `RadialBar` come conto alla rovescia e con 5 anelli, `Timeline::week_grid`, piano del giorno piano, tono sui numeri.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct Novita114aPage {
    conto: Entity<RadialBar>,
    cinque: Entity<RadialBar>,
}

fn serie(v: &[f64]) -> Arc<[f64]> {
    v.iter().copied().collect()
}

fn titolo(t: &'static str) -> SectionHeader {
    SectionHeader::new(t)
}

fn giorno(num: &'static str, sub: &'static str, oggi: bool, voci: impl IntoIterator<Item = TimelineItem>) -> TimelineDay {
    TimelineDay::new(num, sub).today(oggi).items(voci)
}

fn settimana() -> Vec<TimelineDay> {
    let v = |id: &'static str, t: &'static str, ora: &'static str, min: i32, tipo: &'static str, meta: &'static str, tinta: usize| {
        TimelineItem::new(id, t).time(ora).minute(min).label(tipo).subtitle(meta).tint(tinta).icon(IconName::BookOpen)
    };
    vec![
        giorno("12", "gio", true, [v("a", "Limiti notevoli", "14:30", 870, "studio", "Analisi 1 · 35 min", 0).action("Inizia", |_, _| {}), v("b", "Lezione di Chimica", "16:00", 960, "lezione", "Aula 4 · 90 min", 3)]),
        giorno("13", "ven", false, [v("c", "Ripasso derivate", "09:00", 540, "ripasso", "Analisi 1 · 12 schede", 0).action("Apri", |_, _| {})]),
        giorno("14", "sab", false, []),
        giorno("15", "dom", false, [v("d", "Cinematica del punto", "10:00", 600, "studio", "Fisica 1 · 40 min", 1)]),
        giorno("16", "lun", false, [v("e", "Esame Geometria", "09:00", 540, "esame", "Aula 12", 2).kind(EventKind::Outline)]),
        giorno("17", "mar", false, []),
        giorno("18", "mer", false, [v("f", "Ripasso integrali", "15:00", 900, "ripasso", "Analisi 1 · 8 schede", 0), v("g", "Esercizi di termodinamica", "17:00", 1020, "studio", "Fisica 1 · 50 min", 1)]),
    ]
}

fn piano() -> Vec<TimelineDay> {
    let voce = |id: &'static str, titolo: &'static str, ora: &'static str, minuto: i32, dettaglio: &'static str, tinta: usize| {
        TimelineItem::new(id, titolo).time(ora).minute(minuto).subtitle(dettaglio).tint(tinta)
    };
    vec![TimelineDay::new("Oggi", "gio 12 nov").today(true).items([
        voce("p0", "Ripasso del mattino", "08:45–08:57", 525, "Analisi 1 · 12 min · 9 schede", 0).done(true),
        voce("p1", "Lezione di Geometria", "10:30–12:00", 630, "Geometria · 90 min · Aula 3", 2).done(true),
        voce("p2", "Limiti notevoli: 3 esercizi", "14:30–15:05", 870, "Analisi 1 · 35 min", 0).action("Inizia ora", |_, _| {}),
        voce("p3", "Lezione di Chimica", "16:00–17:30", 960, "Chimica · 90 min · Aula 4", 3),
        voce("p4", "Cinematica del punto", "17:30–18:10", 1050, "Fisica 1 · 40 min · cap. 2", 1),
    ])]
}

impl Novita114aPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let p = *Kosmos::get(cx).palette();
        let conto = cx.new(|_| {
            RadialBar::new()
                .rings(vec![Ring::new("Tempo trascorso", 67., 100.).color(p.fg3).value_text("67%"), Ring::new("Padronanza", 68., 100.).color(p.series(0)).value_text("68%")])
                .centre("27", "giorni")
                .centre_large()
                .ring_thickness(9.)
                .legend_beside(px(156.))
        });
        let cinque = cx.new(|_| {
            RadialBar::new()
                .rings(
                    ["Analisi 1", "Fisica 1", "Geometria", "Chimica", "Algebra"]
                        .iter()
                        .zip([68., 54., 61., 33., 45.])
                        .map(|(m, v)| Ring::new(*m, v, 100.).soft(v + 14.))
                        .collect(),
                )
                .labels("Consolidati", "Visti")
                .centre("52", "concetti")
                .show_legend(false)
        });
        Self { conto, cinque }
    }
}

impl Render for Novita114aPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let riga = |t: &'static str, c: AnyElement| Card::new().child(titolo(t)).child(div().pt_3().child(c));
        let tile = |l: &'static str, v: f64| MetricTile::new(l, Some(v), "").level(Level::Raised);
        Page::new("Novità 1.1.4 (a)")
            .headless()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        Card::new().child(titolo("Sparkline: liscia, barre, strisce (anche in MetricTile)")).child(
                            div()
                                .pt_3()
                                .flex()
                                .gap_3()
                                .child(div().w(px(250.)).child(
                                    tile("Ripassi dovuti", 14.).trend(serie(&[4., 5., 4., 7., 6., 9., 8., 12., 10., 14.])).series(0),
                                ))
                                .child(div().w(px(250.)).child(tile("Studio in settimana", 6.5).trend_bars(serie(&[1.2, 0.5, 2., 1.5, 0.8, f64::NAN, f64::NAN])).trend_tone(Tone::Accent)))
                                .child(div().w(px(250.)).child(tile("Giorni di fila", 9.).trend_strip(serie(&[1., 1., 1., 0., 1., 1., 1., 1., 1., 1., 0.6, 1., 1., 1.])).trend_tone(Tone::Ok)))
                                .child(
                                    div().w(px(220.)).child(
                                        div()
                                            .p_3()
                                            .rounded(Kosmos::get(cx).theme.shape.r_lg)
                                            .bg(p.raised)
                                            .child(Sparkline::new(serie(&[30., 41., 38., 45., 52., 49., 60., 68.])).series(1).area().end_dot().height(px(46.))),
                                    ),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .items_start()
                            .child(
                                div().w(px(280.)).child(
                                    Card::new().aura(CardAura::Series(2)).child(titolo("Geometria analitica e proiettiva")).child(
                                        div().pt_2().child(Text::caption("Sottotitolo lungo che va su più righe e non deve sbordare dal bagliore della card.")),
                                    ),
                                ),
                            )
                            .child(div().w(px(280.)).child(Card::new().aura(CardAura::Accent).child(titolo("Aura accent")).child(div().pt_2().child(Text::caption("Il bagliore sfuma su tutta la larghezza.")))))
                            .child(div().w(px(280.)).child(Card::new().dashed().child(titolo("Nuova materia")).child(div().pt_2().child(Text::caption("Card tratteggiata, segnaposto.")))))
                            .child(
                                div().w(px(240.)).child(riga(
                                    "Tono sui numeri",
                                    div()
                                        .flex()
                                        .gap_4()
                                        .child(Text::display("+12").tone(Tone::Ok))
                                        .child(Text::display("−4").tone(Tone::Err))
                                        .child(Text::display("7").tone(Tone::Warn))
                                        .child(Text::display("—").tone(Tone::Unknown))
                                        .into_any_element(),
                                )),
                            ),
                    )
                    .child(riga(
                        "ProgressRing: 25 / 54 / 83 %, ignoto, 84 px",
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(ProgressRing::new(0.25).size(px(52.)).color(p.series(0)))
                            .child(ProgressRing::new(0.54).size(px(52.)).color(p.series(1)))
                            .child(ProgressRing::new(0.83).size(px(52.)).color(p.series(2)))
                            .child(ProgressRing::maybe(None).size(px(52.)))
                            .child(ProgressRing::new(0.68).size(px(84.)).color(p.series(0)))
                            .child(ProgressRing::maybe(None).size(px(84.)))
                            .into_any_element(),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .items_start()
                            .child(div().w(px(380.)).child(riga("RadialBar: conto alla rovescia", div().child(self.conto.clone()).into_any_element())))
                            .child(div().w(px(240.)).child(riga("RadialBar: 5 anelli con centro", div().h(px(150.)).child(self.cinque.clone()).into_any_element())))
                            .child(div().w(px(380.)).child(riga("Piano di oggi (forma piana)", Timeline::new(piano()).id("piano114").no_day_headers().plain().upcoming(870).into_any_element()))),
                    )
                    .child(riga("Timeline::week_grid", Timeline::new(settimana()).id("sett114").week_grid().into_any_element())),
            )
    }
}
