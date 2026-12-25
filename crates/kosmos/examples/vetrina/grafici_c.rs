//! Grafici C della pagina «Grafici»: heatmap di calendario, radar, istogramma, banda di incertezza, sparkline v2 e doppio anello.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::plot::chart::heat_geom::{civil_from_days, days_from_civil};
use kosmos::*;

pub struct GraficiC {
    heat: Entity<CalendarHeatmap>,
    radar: Entity<RadarChart>,
    radar_long: Entity<RadarChart>,
    bars_long: Entity<BarChart>,
    latenza: Entity<BarChart>,
    band: Entity<BandChart>,
    anelli: Entity<RadialBar>,
    anelli5: Entity<RadialBar>,
    sotto: Entity<RadialBar>,
    spark: [Arc<[f64]>; 3],
}

use std::sync::Arc;

impl GraficiC {
    pub fn new(cx: &mut App) -> Self {
        let (first, last) = (days_from_civil((2025, 11, 13)), days_from_civil((2026, 11, 12)));
        let days: Vec<_> = (first..=last)
            .map(|d| {
                let wd = (d + 3).rem_euclid(7);
                let minutes = if wd >= 5 { 20. } else { 50. } + ((d * 37) % 11) as f64 * 9.;
                (civil_from_days(d), if (d * 13) % 9 == 0 { 0. } else { minutes })
            })
            .collect();
        let heat = cx.new(|_| {
            CalendarHeatmap::new()
                .fit_width()
                .days(days)
                .range((2025, 11, 13), (2026, 11, 12))
                .levels([45., 90., 150.])
                .highlight_today((2026, 11, 12))
                .label("Studio")
                .value_format(|m| format!("{} h {:02}", m as i64 / 60, m as i64 % 60))
        });
        let radar = cx.new(|_| {
            RadarChart::new().axes(["Analisi 1", "Fisica 1", "Geometria", "Chimica", "Algebra", "Programmazione"]).max(100.).series(vec![
                Radar::new("Ora", vec![72., 58., 64., 35., 80., 55.]),
                Radar::new("Obiettivo", vec![85., 80., 75., 70., 85., 75.]).dashed(),
            ])
        });
        let radar_long = cx.new(|_| {
            RadarChart::new()
                .axes(["Probabilità e Statistica", "Geometria e Algebra lineare", "Analisi matematica 2", "Fisica generale e sperimentale", "Chimica organica"])
                .max(100.)
                .series(vec![Radar::new("Ora", vec![72., 58., 64., 35., 80.]), Radar::new("Obiettivo", vec![85., 80., 75., 70., 85.]).dashed()])
        });
        let bars_long = cx.new(|_| {
            BarChart::new()
                .categories((1..=14).map(|d| format!("{} nov", d + 11)))
                .series(vec![Bars::new("Ripassi", vec![14., 9., 11., 17., 21., 12., 6., 10., 13., 15., 8., 5., 11., 14.])])
        });
        let latenza = cx.new(|_| {
            BarChart::new()
                .histogram()
                .categories(["40", "60", "80", "100", "120", "140", "160", "200", "300", "400", "600"])
                .series(vec![Bars::new("Richieste", vec![2., 18., 42., 31., 14., 6., 3., 1., 1., 0., 1.])])
                .tone_from(8, Tone::Warn)
                .marker(6.2, "p95")
        });
        let xs: Arc<[f64]> = (0..=30).map(f64::from).collect();
        let mid: Arc<[f64]> = (0..=30).map(|t| 55. + f64::from(t) * 1.1).collect();
        let half: Vec<f64> = (0..=30).map(|t| 2. + f64::from(t) * 0.45).collect();
        let band = cx.new(|_| {
            BandChart::new()
                .y_domain(0., 100.)
                .y_format(|v| format!("{} %", v as i64))
                .x_format(|d| if d == 0. { "oggi".to_string() } else { format!("+{} g", d as i64) })
                .reference(85., "obiettivo")
                .series(vec![Band::symmetric("Analisi 1", xs, mid, &half)])
        });
        let ring = |n: &str, v, m| Ring::new(n, v, m);
        let anelli = cx.new(|_| {
            RadialBar::new().rings(vec![ring("Studio di oggi", 104., 150.), ring("Ripassi", 11., 14.)]).labels("fatti", "obiettivo").centre("69 %", "di oggi")
        });
        let anelli5 = cx.new(|_| {
            let r = |n: &str, v, m, soft, d: &str| Ring::new(n, v, m).soft(soft).detail(d.to_string());
            RadialBar::new()
                .rings(vec![
                    r("Analisi 1", 52., 94., 81., "52/94 consolidati · 86 % visti"),
                    r("Fisica 1", 28., 78., 49., "28/78 consolidati · 63 % visti"),
                    r("Geometria", 33., 66., 47., "33/66 consolidati · 71 % visti"),
                    r("Chimica", 11., 72., 22., "11/72 consolidati · 31 % visti"),
                    r("Informatica", 40., 55., 50., "40/55 consolidati · 91 % visti"),
                ])
                .labels("consolidati", "visti")
                .centre("40 %", "solidi")
                .legend_beside(px(168.))
        });
        let sotto = cx.new(|_| {
            RadialBar::new()
                .rings(vec![Ring::new("Analisi matematica e geometria 1", 52., 94.).soft(81.).detail("52/94 consolidati"), Ring::new("Fisica 1", 28., 78.).soft(49.).detail("28/78 consolidati")])
                .labels("consolidati", "visti")
                .centre("38 %", "solidi")
                .legend_below(px(150.))
        });
        let series = |base: f64, slope: f64| -> Arc<[f64]> { (0..30).map(|i| base + slope * f64::from(i) + (f64::from(i) * 0.8).sin() * 3.).collect() };
        Self { heat, radar, radar_long, bars_long, latenza, band, anelli, anelli5, sotto, spark: [series(40., 0.8), series(60., -0.3), series(20., 0.2)] }
    }

    pub fn cards(&self) -> impl IntoElement {
        let chart = |title: &'static str, h: f32, v: AnyElement| Card::new().fill().child(SectionHeader::new(title)).child(div().h(px(h)).mt_3().child(v));
        let row = |a: Card, b: Card| div().flex().gap_4().child(div().flex_1().child(a)).child(div().flex_1().child(b));
        let tile = |label: &'static str, v: f64, unit: &'static str, delta: f64, tone: Tone, s: &Arc<[f64]>| {
            MetricTile::new(label, Some(v), unit).delta(Some(delta)).slot(Sparkline::new(s.clone()).tone(tone).area().end_dot().height(px(44.))).w_full()
        };
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Card::new().fill().child(SectionHeader::new("CalendarHeatmap: un anno di studio, la griglia riempie la larghezza").action(StatRow::new().stat(Stat::new("12", "giorni di fila")).stat(Stat::new("71 h", "questo mese")).stat(Stat::new("4,2 h", "media al giorno")))).child(div().mt_3().child(self.heat.clone())))
            .child(row(
                chart("RadarChart: padronanza ora e obiettivo", 300., self.radar.clone().into_any_element()),
                chart("RadialBar a due anelli (ProgressRing doppio): oggi", 300., self.anelli.clone().into_any_element()),
            ))
            .child(div().flex().flex_wrap().gap_4().children([
                Card::new().w(px(380.)).child(SectionHeader::new("Probabilità e Statistica per il secondo appello").eyebrow("Contenuti lunghi").action(Pill::new("12 nov – 25 nov").tone(Tone::Accent)))
                    .child(div().h(px(300.)).mt_3().child(self.radar_long.clone()))
                    .into_any_element(),
                Card::new().w(px(380.)).child(SectionHeader::new("Ripassi dei prossimi quattordici giorni").action(Pill::new("14 giorni")))
                    .child(div().h(px(260.)).mt_3().child(self.bars_long.clone()))
                    .into_any_element(),
                Card::new().w(px(380.)).child(SectionHeader::new("Istogramma della latenza").action(Pill::new("ms")))
                    .child(div().h(px(200.)).mt_3().child(self.latenza.clone()))
                    .into_any_element(),
                Card::new().w(px(380.)).child(SectionHeader::new("RadialBar a cinque anelli, legenda a lato"))
                    .child(div().mt_3().child(self.anelli5.clone()))
                    .into_any_element(),
                Card::new().w(px(240.)).child(SectionHeader::new("RadialBar, legenda sotto"))
                    .child(div().mt_3().child(self.sotto.clone()))
                    .into_any_element(),
                Card::new().w(px(380.)).child(SectionHeader::new("Andamento per materia").action(div().flex().gap_1p5().children([Pill::new("Analisi 1 68").dot(0), Pill::new("Fisica 1 54").dot(1), Pill::new("Chimica 41").dot(2)])))
                    .child(div().h(px(120.)).mt_3().child(self.band.clone()))
                    .into_any_element(),
            ]))
            .child(chart("BandChart: previsione di padronanza a 30 giorni", 260., self.band.clone().into_any_element()))
            .child(div().flex().gap_4().children([
                div().flex_1().child(tile("Padronanza", 72., "%", 4.2, Tone::Accent, &self.spark[0])).into_any_element(),
                div().flex_1().child(tile("Errori per sessione", 3.1, "", -0.6, Tone::Err, &self.spark[1])).into_any_element(),
                div().flex_1().child(tile("Serie di giorni", 12., "g", 1., Tone::Ok, &self.spark[2])).into_any_element(),
            ]))
    }
}
