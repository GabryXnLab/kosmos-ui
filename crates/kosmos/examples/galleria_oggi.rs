//! Prova K-16: la schermata «Oggi» di `docs/mockup/athena-v2/oggi.html` composta solo da moduli e componenti di
//! Kosmos, con dati finti. `KOSMOS_THEME=mono`, `KOSMOS_LIGHT=1`, `KOSMOS_SMOKE_SECS=n`.

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

const MATERIE: [&str; 4] = ["Analisi 1", "Fisica 1", "Geometria", "Chimica"];
const ESAMI: [(&str, &str, f64, f64, &str); 4] = [
    ("Analisi 1", "mer 9 dicembre", 0.68, 0.76, "27 g"),
    ("Fisica 1", "ven 18 dicembre", 0.54, 0.71, "36 g"),
    ("Geometria", "gio 14 gennaio", 0.61, 0.78, "63 g"),
    ("Chimica", "mar 2 febbraio", 0.33, 0.62, "82 g"),
];

fn serie(n: usize, fase: f64, base: f64) -> Arc<[f64]> {
    (0..n).map(|i| base + (i as f64 * 0.7 + fase).sin() + (i as f64 * 0.23).cos() * 0.5).collect()
}

fn xs(n: usize) -> Arc<[f64]> {
    (0..n).map(|i| i as f64).collect()
}

struct Oggi {
    anelli: Entity<RadialBar>,
    padronanza: Entity<AreaChart>,
    mappa: Entity<CalendarHeatmap>,
    settimana: Entity<BarChart>,
    copertura: Entity<RadialBar>,
    radar: Entity<RadarChart>,
    ripassi: Entity<BarChart>,
    previsione: Entity<BandChart>,
    esame: usize,
    filtro: usize,
}

fn previsione_di(esame: usize) -> Vec<Band> {
    let (_, _, ora, fine, _) = ESAMI[esame];
    let x = xs(12);
    let mid: Arc<[f64]> = (0..12).map(|i| 100. * (ora + (fine - ora) * i as f64 / 11.)).collect();
    let lo: Arc<[f64]> = mid.iter().enumerate().map(|(i, v)| v - 2. - i as f64 * 0.8).collect();
    let hi: Arc<[f64]> = mid.iter().enumerate().map(|(i, v)| v + 2. + i as f64 * 0.8).collect();
    vec![Band::new("Prevista", x, mid, lo, hi)]
}

impl Oggi {
    fn new(cx: &mut Context<Self>) -> Self {
        let p = *Kosmos::get(cx).palette();
        let anelli = cx.new(|_| {
            RadialBar::new()
                .rings(vec![Ring::new("Tempo trascorso", 67., 100.).color(p.fg3), Ring::new("Padronanza", 68., 100.).color(p.series(0))])
                .labels("%", "obiettivo")
                .centre("27", "giorni")
        });
        let padronanza = cx.new(|_| {
            AreaChart::new().series(
                MATERIE
                    .iter()
                    .enumerate()
                    .map(|(i, m)| Series::new(*m, xs(8), serie(8, i as f64, 30. + i as f64 * 8.)))
                    .collect(),
            )
        });
        let oggi = CalDate { y: 2026, m: 11, d: 12 };
        let giorni = (0..182)
            .map(|i| {
                let d = oggi.add_days(i - 181);
                ((d.y, d.m as u32, d.d as u32), (((i * 37) % 11) as f64) * 14.)
            })
            .collect::<Vec<_>>();
        let mappa = cx.new(|_| CalendarHeatmap::new().days(giorni).highlight_today((2026, 11, 12)).label("Studio"));
        let settimana = cx.new(|_| {
            BarChart::new().categories(["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"]).stacked().series(
                MATERIE.iter().enumerate().map(|(i, m)| Bars::new(*m, serie(7, i as f64, 3.).iter().map(|v| v.abs() * 20.).collect::<Vec<_>>())).collect(),
            )
        });
        let copertura = cx.new(|_| {
            RadialBar::new()
                .rings(MATERIE.iter().zip([68., 54., 61., 33.]).map(|(m, v)| Ring::new(*m, v, 100.).soft(v + 14.)).collect())
                .labels("Consolidati", "Visti")
        });
        let radar = cx.new(|_| {
            RadarChart::new()
                .axes(MATERIE)
                .max(100.)
                .series(vec![Radar::new("Ora", vec![68., 54., 61., 33.]), Radar::new("Obiettivo", vec![80., 80., 80., 80.]).dashed()])
        });
        let ripassi = cx.new(|_| {
            BarChart::new()
                .categories(["12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25"])
                .highlight(0)
                .series(vec![Bars::new("Ripassi", serie(14, 1., 12.).iter().map(|v| v.abs().round()).collect::<Vec<_>>())])
        });
        let previsione = cx.new(|_| BandChart::new().series(previsione_di(0)).reference(80., "obiettivo"));
        Self { anelli, padronanza, mappa, settimana, copertura, radar, ripassi, previsione, esame: 0, filtro: 0 }
    }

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
                            .child(Cluster::new().children([Pill::new("Giovedì 12 novembre").icon(IconName::Calendar), Pill::new("Analisi 1 · esame 9 dicembre").tone(Tone::Accent).icon(IconName::Timer)]))
                            .child(Text::hero("Buon pomeriggio, Marco."))
                            .child(Text::lead("Sei in anticipo sul piano: Analisi 1 è al 68% con il 67% del tempo trascorso. Oggi ti restano 1 h 35 di studio per restarci.").ink(Ink::Fg2)),
                    )
                    .child(div().flex().flex_col().items_center().gap_2().child(div().w(px(156.)).h(px(156.)).child(self.anelli.clone()))),
            )
            .child(
                Card::new().level(Level::Raised).elevation(Elevation::Flat).child(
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
                                .child(Text::h2("Limiti notevoli e forme indeterminate"))
                                .child(Text::code("lim x→0 (1 − cos x) / x² = ½"))
                                .child(Pill::new("Bramanti-Pagani-Salsa, p. 212").tone(Tone::Highlight).icon(IconName::BookOpen))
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
                ),
            )
    }
}

fn kpis() -> Vec<MetricTile> {
    vec![
        MetricTile::new("Ripassi dovuti", Some(14.), "stasera").icon(IconTile::new(IconName::Layers).series(0)).delta(Some(3.)).caption("6 Analisi · 4 Fisica · 3 Geometria · 1 Chimica").trend(serie(14, 0., 3.)).series(0),
        MetricTile::new("Serie", Some(12.), "giorni").icon(IconTile::new(IconName::Flame).series(4)).caption("ultimi 14 giorni, una pausa il 31 ott · record 19").bar(Some(86)),
        MetricTile::new("Esercizi giusti", Some(87.), "%").icon(IconTile::new(IconName::Target).series(2)).delta(Some(4.)).caption("142 su 163 in 8 settimane").trend(serie(8, 1., 5.)).series(2),
        MetricTile::new("Studio in settimana", Some(8.2), "h").icon(IconTile::new(IconName::Timer).series(1)).delta(Some(1.2)).caption("su 14 h di obiettivo · lun–gio").trend(serie(7, 2., 4.)).series(1),
    ]
}

fn piano() -> DashSection {
    let voce = |id: &'static str, t: &'static str, ora: &'static str, min: i32, sub: &'static str, tinta: usize| {
        TimelineItem::new(id, t).time(ora).minute(min).subtitle(sub).tint(tinta)
    };
    let giorno = TimelineDay::new("Oggi", "gio 12 nov").today(true).items([
        voce("p1", "Ripasso del mattino", "08:45", 525, "Analisi 1 · 12 min · 9 schede", 0),
        voce("p2", "Lezione di Geometria", "10:30", 630, "Aula 3 · 90 min", 2),
        voce("p3", "Limiti notevoli: 3 esercizi", "14:30", 870, "Analisi 1 · 35 min", 0).action("Inizia ora", |_, _| {}),
        voce("p4", "Lezione di Chimica", "16:00", 960, "Aula 4 · 90 min", 3),
        voce("p5", "Cinematica del punto", "17:30", 1050, "Fisica 1 · 40 min · cap. 2", 1),
        voce("p6", "Ripasso serale", "21:00", 1260, "Analisi 1 · 20 min · 14 schede", 0),
    ]);
    DashSection::new("Piano di oggi")
        .action(Pill::new("2 di 6 fatte").tone(Tone::Ok))
        .child(ProgressBar::new(Some(0.33)).tone(Tone::Ok))
        .child(Timeline::new(vec![giorno]).id("piano").upcoming(852))
}

fn dubbio(id: &'static str, fonte: &'static str, pagina: &'static str, letto: &'static str, atteso: &'static str, conf: &'static str) -> impl IntoElement {
    Stack::new()
        .child(Callout::warning(format!("letto «{letto}», atteso «{atteso}» ({conf})")).title(format!("{fonte} · {pagina}")))
        .child(Cluster::new().children([
            Button::new((id, 0usize), format!("Conferma «{atteso}»")).size(ButtonSize::Sm),
            Button::new((id, 1usize), "Correggi").size(ButtonSize::Sm),
            Button::new((id, 2usize), "Ignora").ghost().size(ButtonSize::Sm),
        ]))
}

fn dubbi() -> DashSection {
    DashSection::new("Dubbi sulla lettura")
        .action(Pill::new("3 da controllare").tone(Tone::Warn))
        .child(dubbio("d1", "Appunti Analisi 1", "p. 14", "l", "1", "62%"))
        .child(dubbio("d2", "Dispense Fisica 1", "p. 7", "2", "²", "71%"))
        .child(Button::new("altro-dubbio", "Vedi l'altro dubbio").ghost().icon(IconName::ChevronRight))
}

fn lavori() -> DashSection {
    let job = |id: &'static str, t: &'static str, a: Option<f32>, l: &'static str, r: &'static str, i: usize, ic: IconName| {
        ListRow::new(id, t).detail(format!("{l} · {r}")).leading(IconTile::new(ic).series(i).size(TileSize::Sm)).trailing(div().w(px(80.)).child(ProgressBar::new(a)))
    };
    DashSection::new("Lavori in corso").action(Pill::new("3 attivi").tone(Tone::Accent)).children([
        job("j1", "Lettura OCR · Dispense Fisica 1", Some(0.64), "pagina 23 di 36", "circa 2 min", 1, IconName::Search),
        job("j2", "Verifica sul web · de l'Hôpital", Some(0.66), "fonte 2 di 3", "in corso", 0, IconName::Globe),
        job("j3", "38 schede da Appunti Geometria", None, "in coda", "dopo la lettura", 2, IconName::Layers),
    ])
}

fn esami() -> DashSection {
    DashSection::new("Esami").action(Pill::new("preparazione e previsione")).children(ESAMI.iter().enumerate().map(|(i, (m, data, ora, prev, g))| {
        ListRow::new(("esame", i), *m)
            .detail(format!("{data} · prevista {:.0}%", prev * 100.))
            .leading(IconTile::new(IconName::BookOpen).series(i).size(TileSize::Sm))
            .trailing(Cluster::new().children([Pill::new(*g), Pill::new(format!("{:.0}%", ora * 100.)).series(i)]))
    }))
}

fn consiglio() -> DashSection {
    DashSection::new("Il consiglio di Athena").action(IconTile::new(IconName::Sparkles).series(4).size(TileSize::Xs)).child(
        Stack::new()
            .child(Text::body("Fisica 1 è sotto l'obiettivo: la previsione per il 18 dicembre è 71%. Domani, dopo la lezione, dedica 40 minuti ai problemi di dinamica del punto: sono i concetti che pesano di più all'esame."))
            .child(Cluster::new().children([Button::new("agg", "Aggiungi al piano").size(ButtonSize::Sm), Button::new("no", "Non ora").ghost().size(ButtonSize::Sm)])),
    )
}

fn briefing(filtro: usize) -> Timeline {
    let tutte: [(&str, &str, &str, i32, &str, &str, usize); 8] = [
        ("Studio", "b1", "Limiti notevoli: 3 esercizi", 870, "14:30", "Analisi 1 · 35 min", 0),
        ("Lezione", "b2", "Lezione di Chimica", 960, "16:00", "Aula 4 · stechiometria", 3),
        ("Studio", "b3", "Cinematica del punto", 1050, "17:30", "40 min · cap. 2", 1),
        ("Studio", "b4", "Ripasso serale", 1260, "21:00", "14 schede", 0),
        ("Lezione", "b5", "Analisi 1", 540, "09:00", "Aula B2 · serie numeriche", 0),
        ("Lezione", "b6", "Fisica 1", 660, "11:00", "Aula A1 · dinamica", 1),
        ("Studio", "b7", "Criteri di convergenza", 900, "15:00", "45 min", 0),
        ("Prova", "b8", "Simulazione d'esame", 600, "10:00", "Analisi 1 · 90 min", 0),
    ];
    let tipo = ["", "Lezione", "Studio", "Evento", "Prova"][filtro];
    let voci = |da: usize, a: usize| {
        tutte[da..a].iter().filter(|v| tipo.is_empty() || v.0 == tipo).map(|(t, id, titolo, min, ora, sub, tinta)| {
            TimelineItem::new(*id, *titolo).time(*ora).minute(*min).subtitle(*sub).label(*t).tint(*tinta)
        }).collect::<Vec<_>>()
    };
    Timeline::new(vec![
        TimelineDay::new("Oggi", "gio 12 nov").today(true).items(voci(0, 4)),
        TimelineDay::new("Domani", "ven 13 nov").items(voci(4, 7)),
        TimelineDay::new("Sabato", "sab 14 nov").items(voci(7, 8)),
    ])
    .id("briefing")
    .max_days(3)
    .empty("Niente in programma")
}

impl Render for Oggi {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let legenda = Cluster::new().children(MATERIE.iter().zip([68, 54, 61, 33]).enumerate().map(|(i, (m, v))| Pill::new(format!("{m} {v}")).series(i)));
        let alto = |c: AnyView, h: f32| div().h(px(h)).child(c);
        let sel_esame = {
            let this = this.clone();
            Segmented::new("esame", MATERIE, self.esame).on_select(move |i, _, cx| {
                this.update(cx, |o, cx| {
                    o.esame = i;
                    o.previsione.update(cx, |c, cx| c.set_series(previsione_di(i), cx));
                    cx.notify();
                })
            })
        };
        let sel_filtro = {
            let this = this.clone();
            Segmented::new("filtro", ["Tutto", "Lezioni", "Studio", "Eventi", "Prove"], self.filtro).on_select(move |i, _, cx| {
                this.update(cx, |o, cx| {
                    o.filtro = i;
                    cx.notify();
                })
            })
        };
        let (_, data, ora, prev, _) = ESAMI[self.esame];
        let main = vec![
            DashSection::new("Padronanza nel tempo").action(legenda).full().child(alto(self.padronanza.clone().into(), 220.)).child(Text::caption("Ultime 8 settimane, in percentuale dei concetti.").ink(Ink::Fg3)),
            DashSection::new("Attività degli ultimi 6 mesi")
                .action(Cluster::new().children([Pill::new("112 h di studio"), Pill::new("141 giorni attivi"), Pill::new("record 4 h 10")]))
                .full()
                .child(alto(self.mappa.clone().into(), 160.)),
            DashSection::new("Studio per giorno della settimana").action(Pill::new("media di 8 settimane")).child(alto(self.settimana.clone().into(), 200.)),
            DashSection::new("Copertura dei concetti").action(Pill::new("per materia")).child(
                Cluster::new().child(div().w(px(180.)).h(px(180.)).child(self.copertura.clone())).child(div().w(px(220.)).h(px(180.)).child(self.radar.clone())),
            ).child(Text::caption("Tinta piena: consolidati. Tinta chiara: visti almeno una volta.").ink(Ink::Fg3)),
            DashSection::new("Ripassi dei prossimi 14 giorni").action(Pill::new("158")).child(alto(self.ripassi.clone().into(), 180.)).child(Text::caption("I weekend sono più leggeri: il piano sposta i ripassi in anticipo.").ink(Ink::Fg3)),
            DashSection::new("Preparazione all'esame").action(sel_esame).child(
                Stack::new()
                    .child(Cluster::new().children([Pill::new(format!("prevista {:.0}%", prev * 100.)).tone(Tone::Accent), Pill::new(format!("{data} · ora {:.0}%", ora * 100.))]))
                    .child(alto(self.previsione.clone().into(), 160.)),
            ),
            DashSection::new("Briefing · i prossimi 7 giorni").action(sel_filtro).full().child(briefing(self.filtro)),
        ];
        let pagina = Page::new("Oggi").eyebrow("Giovedì 12 novembre").child(
            Dashboard::new("galleria-oggi").hero(self.hero()).kpis(kpis()).main(main).aside([piano(), dubbi(), lavori(), esami(), consiglio()]),
        );
        AppShell::new("Athena", "oggi")
            .sections([
                Section::new("oggi", "Oggi", IconName::Sun),
                Section::new("materie", "Materie", IconName::Library),
                Section::new("studio", "Studio", IconName::GraduationCap),
                Section::new("ripasso", "Ripasso", IconName::Layers).badge("23"),
                Section::new("calendario", "Calendario", IconName::Calendar),
                Section::new("strumenti", "Strumenti", IconName::Wrench),
            ])
            .search_hint("Cerca o chiedi ad Athena")
            .rail_footer(Text::caption("Sincronizzato alle 14:09").ink(Ink::Fg3))
            .content(pagina)
    }
}

fn main() {
    let smoke = std::env::var("KOSMOS_SMOKE_SECS").ok().and_then(|v| v.parse::<u64>().ok());
    let theme = if std::env::var("KOSMOS_THEME").is_ok_and(|v| v == "mono") { presets::riftgate_mono() } else { presets::athena() };
    let dark = std::env::var("KOSMOS_LIGHT").is_err();
    application().with_assets(AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(theme, dark, cx);
        overlays::bind_keys(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1440.), px(900.))), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opened = open_window(options, cx, |window, cx| {
            let oggi = cx.new(Oggi::new);
            overlays::root(oggi, window, cx)
        });
        cx.spawn(async move |cx| {
            if opened.await.is_err() {
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if let Some(n) = smoke {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_secs(n)).await;
                cx.update(|cx| cx.quit());
            })
            .detach();
        }
    });
}
