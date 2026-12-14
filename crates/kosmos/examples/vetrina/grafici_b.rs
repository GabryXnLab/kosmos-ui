//! Grafici B della pagina «Grafici»: barre (affiancate, impilate, orizzontali), ciambella, barre radiali, quadrante.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct GraficiB {
    week: Entity<BarChart>,
    ripassi: Entity<BarChart>,
    esercizi: Entity<BarChart>,
    copertura: Entity<RadialBar>,
    donut: Entity<Donut>,
    gauge: Entity<Gauge>,
    gauge_low: Entity<Gauge>,
    gauge_none: Entity<Gauge>,
    empty: Entity<BarChart>,
}

impl GraficiB {
    pub fn new(cx: &mut App) -> Self {
        let hours = |m: f64| match m as i64 {
            0 => "0".into(),
            m if m < 60 => format!("{m} min"),
            m => format!("{}h {:02}", m / 60, m % 60),
        };
        let week = cx.new(|_| {
            BarChart::new()
                .categories(["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"])
                .stacked()
                .value_labels()
                .highlight(3)
                .sub_labels(["9", "10", "11", "12", "13", "14", "15"])
                .value_format(hours)
                .series(vec![
                    Bars::new("Analisi", vec![55., 60., 45., 70., 40., 65., 30.]),
                    Bars::new("Fisica", vec![30., 35., 40., 25., 25., 50., 20.]),
                    Bars::new("Geometria", vec![25., 20., 30., 35., 20., 30., 15.]),
                    Bars::new("Chimica", vec![10., 15., 20., 10., 25., 20., 10.]),
                ])
        });
        let days = ["Gio", "Ven", "Sab", "Dom", "Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom", "Lun", "Mar", "Mer"];
        let rip = vec![14., 9., 11., 17., 21., 12., 0., 10., 13., 15., 0., 5., 11., 14.];
        let mean = rip.iter().sum::<f64>() / rip.len() as f64;
        let ripassi = cx.new(|_| BarChart::new().categories(days).highlight(0).value_labels().reference(mean, "media").sub_labels(["12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25"]).zero_stub().value_format(|v| format!("{}", v.round() as i64)).series(vec![Bars::new("Ripassi", rip)]));
        let (ok, err) = (cx.global::<Kosmos>().palette().ok, cx.global::<Kosmos>().palette().err);
        let esercizi = cx.new(|_| {
            BarChart::new().categories(["Analisi 1", "Fisica 1", "Geometria", "Chimica"]).horizontal().series(vec![
                Bars::new("Giusti", vec![42., 31., 27., 12.]).color(ok),
                Bars::new("Sbagliati", vec![9., 14., 6., 8.]).color(err),
            ])
        });
        let ring = |n: &str, v, m, s| Ring::new(n, v, m).soft(s);
        let copertura = cx.new(|_| {
            RadialBar::new()
                .rings(vec![ring("Analisi 1", 52., 94., 81.), ring("Fisica 1", 28., 78., 49.), ring("Geometria", 33., 66., 47.), ring("Chimica", 11., 72., 22.)])
                .labels("Consolidati", "Visti")
                .centre("33 %", "solidi")
        });
        let donut = cx.new(|_| {
            Donut::new()
                .slices(vec![Slice::new("Teoria", 46.), Slice::new("Esercizi", 31.), Slice::new("Ripasso", 18.), Slice::new("Esami", 9.)])
                .value_format(|v| format!("{} min", v as i64))
                .centre("104", "minuti oggi")
        });
        let pct = |v: f64| format!("{} %", v.round() as i64);
        let gauge = cx.new(|_| Gauge::new(72.).caption("Padronanza").target(85.).value_format(pct));
        let gauge_low = cx.new(|_| Gauge::new(23.).caption("A rischio").tone(Tone::Err).value_format(pct));
        let gauge_none = cx.new(|_| Gauge::new(f64::NAN).caption("Non misurato"));
        let empty = cx.new(|_| BarChart::new().empty_state("Nessuna sessione", "Le barre compaiono dopo il primo giorno di studio.", "Inizia a studiare", |_, _| {}));
        Self { week, ripassi, esercizi, copertura, donut, gauge, gauge_low, gauge_none, empty }
    }

    pub fn cards(&self) -> impl IntoElement {
        let chart = |title: &'static str, h: f32, v: AnyElement| Card::new().fill().child(SectionHeader::new(title)).child(div().h(px(h)).mt_3().child(v));
        let row = |a: Card, b: Card| div().flex().gap_4().child(div().flex_1().child(a)).child(div().flex_1().child(b));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(row(
                chart("BarChart impilato: studio per giorno", 260., self.week.clone().into_any_element()),
                chart("RadialBar: copertura dei concetti", 260., self.copertura.clone().into_any_element()),
            ))
            .child(chart("BarChart con media tratteggiata: ripassi dei prossimi 14 giorni", 260., self.ripassi.clone().into_any_element()))
            .child(row(
                chart("BarChart orizzontale affiancato: esercizi", 200., self.esercizi.clone().into_any_element()),
                chart("Donut: dove va il tempo", 200., self.donut.clone().into_any_element()),
            ))
            .child(
                Card::new().fill().child(SectionHeader::new("Gauge")).child(
                    div().flex().gap_4().mt_3().h(px(170.)).children([self.gauge.clone().into_any_element(), self.gauge_low.clone().into_any_element(), self.gauge_none.clone().into_any_element()].map(|g| div().flex_1().child(g))),
                ),
            )
            .child(chart("BarChart: stato vuoto", 180., self.empty.clone().into_any_element()))
    }
}
