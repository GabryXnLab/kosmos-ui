//! Pagina «Dashboard»: il modulo `Dashboard` con dati finti. Hero, quattro KPI, sezioni principali (una larga, due a
//! coppia) e due sezioni laterali; le colonne seguono la larghezza della finestra (3 larga, 2 media, 1 stretta).

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct DashboardPage {
    anelli: Entity<RadialBar>,
}

impl DashboardPage {
    pub fn new(cx: &mut App) -> Self {
        let anelli = cx.new(|cx| {
            let p = *Kosmos::get(cx).palette();
            RadialBar::new()
                .rings(vec![Ring::new("Tempo trascorso", 67., 100.).color(p.fg3), Ring::new("Padronanza", 68., 100.).color(p.series(0))])
                .labels("%", "obiettivo")
                .centre("27", "giorni")
                .show_legend(false)
        });
        Self { anelli }
    }
}

fn serie(n: usize, fase: f64, base: f64) -> Arc<[f64]> {
    (0..n).map(|i| base + (i as f64 * 0.7 + fase).sin() + (i as f64 * 0.23).cos() * 0.5).collect()
}

fn resume() -> impl IntoElement {
    Card::new()
        .level(Level::Raised)
        .elevation(Elevation::Flat)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .min_w(px(260.))
                        .flex_1()
                        .child(Text::overline("Riprendi da ieri, 18:40"))
                        .child(Text::h1("Limiti notevoli e forme indeterminate"))
                        .child(Text::code("lim x→0 (1 − cos x) / x² = ½"))
                        .child(Cluster::new().children([Pill::new("Bramanti-Pagani-Salsa, p. 212").tone(Tone::Highlight).icon(IconName::BookOpen)]))
                        .child(Text::caption("Prossimo passo: 3 esercizi con forma 0/0, circa 25 min.").ink(Ink::Fg3))
                        .child(Cluster::new().children([Button::new("riprendi", "Riprendi").primary().icon(IconName::Play), Button::new("altro", "Scegli un altro concetto").ghost()])),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .child(ProgressRing::new(0.62).size(px(88.)).label(true))
                        .child(Text::caption("padronanza del concetto").ink(Ink::Fg3))
                        .child(Pill::new("+7 in 3 giorni").tone(Tone::Ok)),
                ),
        )
}

impl DashboardPage {
    fn hero(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .min_w(px(260.))
                            .flex_1()
                            .child(Cluster::new().children([Pill::new("Giovedì 12 novembre").icon(IconName::Calendar), Pill::new("Analisi 1 · esame 9 dicembre").tone(Tone::Accent)]))
                            .child(Text::hero("Buon pomeriggio, Marco."))
                            .child(Text::lead("Sei in anticipo sul piano: Analisi 1 è al 68% con il 67% del tempo trascorso. Oggi ti restano 1 h 35 di studio per restarci.").ink(Ink::Fg2)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .child(div().w(px(176.)).h(px(176.)).child(self.anelli.clone()))
                            .child(Cluster::new().children([Pill::new("Tempo trascorso 67%"), Pill::new("Padronanza 68%").series(0)])),
                    ),
            )
            .child(resume())
    }
}

fn kpis() -> Vec<MetricTile> {
    vec![
        MetricTile::new("Ripassi dovuti", Some(14.), "stasera").icon(IconTile::new(IconName::Layers).series(0)).delta(Some(3.)).caption("6 Analisi · 4 Fisica · 3 Geometria").trend(serie(14, 0., 3.)).series(0),
        MetricTile::new("Serie", Some(12.), "giorni").icon(IconTile::new(IconName::Calendar).series(4)).caption("ultimi 14 giorni, una pausa il 31 ott").bar(Some(86)),
        MetricTile::new("Esercizi giusti", Some(87.), "%").icon(IconTile::new(IconName::BookOpen).series(2)).delta(Some(4.)).caption("142 su 163 in 8 settimane").trend(serie(14, 1., 5.)).series(2),
        MetricTile::new("Studio in settimana", Some(8.2), "h").icon(IconTile::new(IconName::Timer).series(1)).delta(Some(1.2)).caption("su 14 h di obiettivo · lun–gio").trend(serie(7, 2., 4.)).series(1),
    ]
}

fn piano() -> DashSection {
    let rows = [("08:45", "Ripasso del mattino", "Analisi 1 · 12 schede"), ("10:30", "Lezione di Geometria", "Aula 3 · 90 min"), ("14:30", "Limiti notevoli", "3 esercizi · 35 min"), ("17:30", "Cinematica del punto", "Fisica 1 · cap. 2")];
    DashSection::new("Piano di oggi").action(Pill::new("2 di 4 fatte").tone(Tone::Ok)).children(rows.map(|(ora, t, d)| {
        ListRow::new(format!("piano-{ora}"), t).detail(d).leading(Text::code(ora).ink(Ink::Fg3)).chevron(true)
    }))
}

fn dubbi() -> DashSection {
    DashSection::new("Dubbi sulla lettura").action(Pill::new("3 da controllare").tone(Tone::Warn)).children([
        Callout::warning("lim sin x / x = 1: letto «±», atteso «1» (62%)").title("Appunti Analisi 1 · p. 14").into_any_element(),
        Callout::info("x = x₀ + v₀t + ½at²: coincide con l'atteso (71%)").title("Dispense Fisica 1 · p. 7").into_any_element(),
    ])
}

fn principali() -> Vec<DashSection> {
    let legenda = Cluster::new().children([LegendChip::new("Analisi 1").series(0).value("68"), LegendChip::new("Fisica 1").series(1).value("54"), LegendChip::new("Geometria").series(2).value("61").on(false)]);
    vec![
        DashSection::new("Padronanza nel tempo").action(legenda).full().child(Sparkline::new(serie(60, 0., 4.)).height(px(120.))),
        DashSection::new("Esercizi per materia").action(Cluster::new().children([LegendChip::new("Giusti").tone(Tone::Ok).value("87"), LegendChip::new("Sbagliati").tone(Tone::Err).value("13")])).child(Sparkline::new(serie(20, 2., 3.)).tone(Tone::Ok).height(px(90.))),
        DashSection::new("Fonti recenti").action(Pill::new("5 nuove").tone(Tone::Accent)).child(Text::body("Bramanti-Pagani-Salsa, p. 212").ink(Ink::Fg2)),
    ]
}

impl Render for DashboardPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Page::new("Dashboard").eyebrow("Modulo").subtitle("Hero, KPI, regioni principale e laterale: 3, 2 o 1 colonne secondo il contenitore").child(
            Dashboard::new("vetrina-dashboard").hero(self.hero()).kpis(kpis()).main(principali()).aside([piano(), dubbi()]),
        )
    }
}
