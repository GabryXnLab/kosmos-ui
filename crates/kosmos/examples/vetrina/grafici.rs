//! Pagina «Grafici» della vetrina: grafico 2D con tre serie, tile metriche con sparkline, esportazione SVG.

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

#[path = "grafici_b.rs"]
mod grafici_b;
#[path = "grafici_c.rs"]
mod grafici_c;

pub struct GraficiPage {
    plot: Entity<PlotState>,
    area: Entity<AreaChart>,
    area_chips: Entity<AreaChart>,
    line: Entity<LineChart>,
    gaps: Entity<LineChart>,
    parts: Entity<BarChart>,
    empty: Entity<AreaChart>,
    trend: Arc<[f64]>,
    b: grafici_b::GraficiB,
    c: grafici_c::GraficiC,
}

impl GraficiPage {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let n = 100_000;
        let xs: Arc<[f64]> = (0..n).map(|i| i as f64 * 1e-3).collect();
        let dense: Arc<[f64]> = xs.iter().map(|t| (t * 0.6).sin() * 40. + (t * 17.).sin() * 3. + (t * 211.).sin()).collect();
        let step_x: Arc<[f64]> = (0..=20).map(|i| i as f64 * 5.).collect();
        let step_y: Arc<[f64]> = (0..=20).map(|i| ((i * 7) % 11) as f64 * 6. - 30.).collect();
        let sc_x: Arc<[f64]> = (0..60).map(|i| i as f64 * 1.6 + 0.4).collect();
        let sc_y: Arc<[f64]> = (0..60).map(|i| (i as f64 * 0.9).cos() * 25. + (i as f64 * 0.31).sin() * 8.).collect();
        let plot = cx.new(|_| {
            let mut s = PlotState::new();
            s.labels("tempo", "ampiezza");
            s.units(Some("s".into()), Some("mm".into()));
            s.set_series(vec![
                Series::new("segnale (1e5 punti)", xs, dense),
                Series::new("gradini", step_x, step_y).style(SeriesStyle::Step),
                Series::new("misure", sc_x, sc_y).style(SeriesStyle::Scatter),
            ]);
            s
        });
        let trend: Arc<[f64]> = (0..40).map(|i| 20. + (i as f64 * 0.4).sin() * 6. + i as f64 * 0.3).collect();
        let days: Arc<[f64]> = (0..=56).map(f64::from).collect();
        let mastery = |base: f64, slope: f64, phase: f64| -> Arc<[f64]> {
            (0..=56).map(|t| (base + slope * f64::from(t) + (f64::from(t) * 0.45 + phase).sin() * 3.).clamp(0., 100.)).collect()
        };
        let date = |d: f64| match d as i64 {
            56 => "oggi".to_string(),
            d if d + 17 <= 30 => format!("{} set", d + 17),
            d if d + 17 <= 61 => format!("{} ott", d + 17 - 30),
            d => format!("{} nov", d + 17 - 61),
        };
        let area = cx.new(|_| {
            AreaChart::new().y_domain(0., 100.).y_step(25.).x_step(14.).end_labels().x_end_label("oggi").x_format(date).y_format(|v| format!("{} %", v as i64)).series(vec![
                Series::new("Analisi 1", days.clone(), mastery(30., 0.7, 0.)),
                Series::new("Fisica 1", days.clone(), mastery(22., 0.55, 1.)),
                Series::new("Geometria", days.clone(), mastery(40., 0.38, 2.)),
                Series::new("Chimica", days.clone(), mastery(15., 0.3, 3.)),
            ])
        });
        let area_chips = cx.new(|_| {
            AreaChart::new().show_legend(false).y_domain(0., 100.).y_step(25.).x_step(14.).x_end_label("oggi").x_format(date).y_format(|v| format!("{} %", v as i64)).series(vec![
                Series::new("Analisi 1", days.clone(), mastery(30., 0.7, 0.)),
                Series::new("Fisica 1", days.clone(), mastery(22., 0.55, 1.)),
            ])
        });
        let line = cx.new(|_| {
            LineChart::new().series(vec![
                Series::new("Latenza p50", days.clone(), (0..=56).map(|t| 40. + (f64::from(t) * 0.3).sin() * 6.).collect::<Vec<_>>()),
                Series::new("Latenza p99", days.clone(), (0..=56).map(|t| 90. + (f64::from(t) * 0.2).cos() * 18. + f64::from(t) * 0.4).collect::<Vec<_>>()),
            ]).crosshair(30.)
        });
        let hours: Arc<[f64]> = (0..=96).map(|i| f64::from(i) * 900.).collect();
        let rate: Vec<f64> = (0..=96).map(|i| if (30..44).contains(&i) || i > 90 { f64::NAN } else { 40. + (f64::from(i) * 0.25).sin() * 15. }).collect();
        let gaps = cx.new(|_| LineChart::new().x_time().gaps().x_step(21600.).y_format(|v| format!("{} Mb/s", v as i64)).series(vec![Series::new("Traffico", hours, rate)]));
        let parts = cx.new(|_| {
            BarChart::new().categories(["Traffico"]).stacked().horizontal().unmeasured().value_format(|v| format!("{} %", v as i64)).series(vec![Bars::new("Web", vec![62.]), Bars::new("Video", vec![f64::NAN]), Bars::new("Altro", vec![38.])])
        });
        let empty = cx.new(|_| {
            AreaChart::new().empty_state("Nessun dato ancora", "Studia un concetto: l'andamento compare dopo la prima sessione.", "Inizia a studiare", |_, _| eprintln!("[grafici] azione dello stato vuoto"))
        });
        Self { plot, area, area_chips, line, gaps, parts, empty, trend, b: grafici_b::GraficiB::new(cx), c: grafici_c::GraficiC::new(cx) }
    }
}

impl Render for GraficiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let plot = self.plot.clone();
        let export = Button::new("export-svg", "Esporta SVG").icon(IconName::Download).on_click(cx.listener(move |t, _, _, cx| {
            let palette = *Kosmos::get(cx).palette();
            let svg = t.plot.read(cx).to_svg((960., 540.), &palette);
            eprintln!("[grafici] SVG esportato: {} byte", svg.len());
        }));
        let tiles = div().flex().flex_wrap().gap_3().children([
            MetricTile::new("Latenza", Some(42.), "ms").delta(Some(-3.2)).trend(self.trend.clone()),
            MetricTile::new("Throughput", Some(1284.6), "req/s").delta(Some(120.)).trend(self.trend.clone()),
            MetricTile::new("Errori", Some(0.31), "%").delta(Some(0.05)),
            MetricTile::new("Temperatura", None, "°C"),
        ]);
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(tiles)
            .child(state_timeline())
            .child(heatmap())
            .child(Card::new().fill().child(SectionHeader::new("AreaChart: padronanza nel tempo")).child(div().h(px(300.)).mt_3().child(self.area.clone())))
            .child(Card::new().fill().child(SectionHeader::new("AreaChart senza legenda interna: i chip stanno nell'intestazione").action(div().flex().gap_1p5().children([Pill::new("Analisi 1").dot(0), Pill::new("Fisica 1").dot(1)]))).child(div().h(px(220.)).mt_3().child(self.area_chips.clone())))
            .child(Card::new().fill().child(SectionHeader::new("LineChart: mirino e scheda al passaggio")).child(div().h(px(240.)).mt_3().child(self.line.clone())))
            .child(Card::new().fill().child(SectionHeader::new("LineChart: asse in tempo e misure mancanti in fascia")).child(div().h(px(220.)).mt_3().child(self.gaps.clone())))
            .child(Card::new().fill().child(SectionHeader::new("BarChart impilato: parte non misurata «—» fuori barra")).child(div().h(px(110.)).mt_3().child(self.parts.clone())))
            .child(self.b.cards())
            .child(self.c.cards())
            .child(Card::new().fill().child(SectionHeader::new("Stato vuoto")).child(div().h(px(200.)).mt_3().child(self.empty.clone())))
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("Grafico 2D"))
                    .child(div().h(px(420.)).mt_3().child(Plot::new(&plot)))
                    .child(div().flex().items_center().gap_3().pt_3().child(export)),
            )
            .child(
                Card::new().fill().child(SectionHeader::new("Primitive di pittura (plot::paint)")).child(
                    div().h(px(140.)).mt_3().child(
                        canvas(
                            |_, _, _| (),
                            move |b, _, w, cx| {
                                use kosmos::plot::paint;
                                let p = *Kosmos::get(cx).palette();
                                let at = |x: f32, y: f32| point(b.origin.x + px(x), b.origin.y + px(y));
                                paint::stroke(w, &[at(10., 120.), at(80., 40.), at(150., 90.), at(220., 20.)], p.series(0), 2.);
                                paint::stroke_styled(w, &[at(10., 100.), at(220., 70.)], p.series(1), 1.5, true);
                                paint::fill_polygon(w, &[at(250., 110.), at(300., 30.), at(350., 110.)], p.series(2).opacity(0.5));
                                paint::arrow(w, at(380., 110.), at(450., 30.), p.accent, 2.);
                                paint::dot(w, at(220., 20.), 8., p.accent);
                                paint::label(w, cx, "f(x)", at(230., 8.), px(13.), p.fg2, false);
                            },
                        )
                        .size_full(),
                    ),
                ).child(div().flex().items_center().gap_3().pt_3().child(kosmos::plot::paint::endpoint(12., false, cx)).child(kosmos::plot::paint::span_bar(6., cx).w(px(120.))).child(kosmos::plot::paint::endpoint(12., true, cx))),
            )
            .child(
                Card::new()
                    .fill()
                    .child(SectionHeader::new("Sparkline"))
                    .child(div().flex().gap_6().pt_3().children([
                        div().w(px(160.)).child(Sparkline::new(self.trend.clone())).into_any_element(),
                        div().w(px(160.)).child(Sparkline::new(self.trend.clone()).tone(Tone::Ok)).into_any_element(),
                        div().w(px(160.)).child(Sparkline::new(self.trend.clone()).tone(Tone::Err)).into_any_element(),
                        div().w(px(160.)).child(Sparkline::from_options((0..40).map(|i| (!(14..22).contains(&i)).then(|| 20. + (f64::from(i) * 0.4).sin() * 6.))).gaps()).into_any_element(),
                    ])),
            )
    }
}

/// Sezione «StateTimeline»: disponibilità di servizi nelle ultime 24 ore, tutti gli stati, e una riga sola senza etichetta.
fn state_timeline() -> Card {
    use StateKind::*;
    let row = |label: &'static str, segs: &[(StateKind, f32)]| StateRow::new(label, segs.iter().copied());
    let rows = [
        row("api-gateway", &[(Ok, 62.), (Err, 1.), (Ok, 20.), (Warn, 3.), (Ok, 14.)]),
        row("db-primario", &[(Ok, 30.), (Unknown, 4.), (Ok, 40.), (Run, 2.), (Ok, 24.)]),
        row("worker-02", &[(Ok, 70.), (Err, 2.), (Warn, 3.), (Err, 1.), (Warn, 24.)]),
        row("backup notturno", &[(Off, 30.), (Run, 6.), (Ok, 2.), (Off, 52.), (Info, 2.), (Off, 8.)]),
        row("edge-francoforte-01", &[(Ok, 55.), (Unknown, 45.)]),
        row("sonda senza dati", &[]),
    ];
    let ticks = [(0., "24 h fa"), (0.25, "18 h"), (0.5, "12 h"), (0.75, "6 h"), (1., "ora")];
    Card::new()
        .fill()
        .child(SectionHeader::new("StateTimeline: stati dei servizi nelle ultime 24 ore").action(Pill::new("ok · warn · err · off · ignoto · info · run")))
        .child(div().mt_3().child(StateTimeline::new(rows).ticks(ticks)))
        .child(div().mt_4().child(StateTimeline::new([row("", &[(Ok, 45.), (Unknown, 2.), (Ok, 34.), (Err, 1.), (Ok, 18.)])]).label_width(px(0.)).ticks([(0., "7 g fa"), (1., "ora")])))
}

/// Sezione «Heatmap»: carico per giorno e ora (7 × 24, ultime ore di domenica non lette) e host × metrica
/// (tacche al centro delle colonne).
fn heatmap() -> Card {
    let days = ["lun", "mar", "mer", "gio", "ven", "sab", "dom"];
    let load = |d: usize, h: usize| {
        let peak = (-((h as f32 - 14.).powi(2)) / 18.).exp();
        let jitter = ((d * 31 + h * 7) % 11) as f32 / 44.;
        if d == 6 && h > 19 { None } else { Some((0.15 + 0.5 * peak + jitter).min(1.)) }
    };
    let week = days.iter().enumerate().map(|(d, l)| HeatRow::new(*l, (0..24).map(move |h| load(d, h))));
    let hosts = [
        ("api-gateway", [Some(0.42), Some(0.61), Some(0.18), Some(0.05)]),
        ("db-primario", [Some(0.88), Some(0.93), Some(0.71), Some(0.)]),
        ("edge-francoforte-01", [None, None, Some(0.33), None]),
        ("worker-02", [Some(1.), Some(0.47), Some(0.52), Some(0.12)]),
    ];
    Card::new()
        .fill()
        .child(SectionHeader::new("Heatmap: carico per giorno e ora").action(Pill::new("0 → 1 · ignoto tratteggiato")))
        .child(div().mt_3().child(Heatmap::new(week).label_width(px(34.)).cell_height(px(14.)).ticks([(0., "00"), (0.25, "06"), (0.5, "12"), (0.75, "18"), (1., "24")])))
        .child(div().mt_4().child(Heatmap::new(hosts.map(|(l, v)| HeatRow::new(l, v))).ticks([(0.125, "cpu"), (0.375, "memoria"), (0.625, "rete"), (0.875, "disco")])))
}
