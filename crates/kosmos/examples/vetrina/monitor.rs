//! Pagina «Monitor»: un monitor di servizi (dati inventati, nessun termine di studio) che compone in tab i componenti nati
//! per Athena: Dashboard con KPI e grafici, MasterDetail, ToolGrid come launcher di azioni, Workbench, Calendar.
//! `KOSMOS_TAB=<nome|indice>` apre una tab, `KOSMOS_OPEN=1` apre l'azione del runbook, `KOSMOS_NARROW=1` stringe la tab
//! Servizi a 560 px, `KOSMOS_LANG=en` mette in inglese testi della pagina e dei componenti (`set_labels`, in `main.rs`).

#[path = "monitor_dati.rs"]
mod dati;
#[path = "monitor_runbook.rs"]
mod runbook;
#[path = "monitor_servizi.rs"]
mod servizi;

use std::sync::Arc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

use dati::{REGIONS, TODAY, incidents, tr, wave};

const TABS: [(&str, &str, &str); 4] = [("panoramica", "Panoramica", "Overview"), ("servizi", "Servizi", "Services"), ("runbook", "Runbook", "Runbook"), ("calendario", "Calendario", "Calendar")];

pub struct MonitorPage {
    tab: usize,
    overview: Overview,
    services: Entity<MasterDetail>,
    runbook: Entity<runbook::Runbook>,
    calendar: Entity<Calendar>,
}

struct Overview {
    latency: Entity<LineChart>,
    regions: Entity<BarChart>,
    heat: Entity<CalendarHeatmap>,
    health: Entity<RadarChart>,
}

impl Overview {
    fn new(cx: &mut App) -> Self {
        let hours: Arc<[f64]> = (0..=47).map(|i| f64::from(i) / 2.).collect();
        let curve = |base: f64, amp: f64, ph: f64| (0..=47).map(|i| base + amp * (i as f64 * 0.31 + ph).sin() + if (30..34).contains(&i) { amp * 3. } else { 0. }).collect::<Vec<_>>();
        let latency = cx.new(|_| {
            LineChart::new().x_format(|h| format!("{:02}:{:02}", h as i64, (h.fract() * 60.) as i64)).y_format(|v| format!("{} ms", v.round() as i64)).series(vec![
                Series::new("p50", hours.clone(), curve(42., 5., 0.)),
                Series::new("p95", hours.clone(), curve(150., 16., 1.)),
                Series::new("p99", hours.clone(), curve(280., 30., 2.)),
            ])
        });
        let regions = cx.new(|cx| {
            let p = *Kosmos::get(cx).palette();
            BarChart::new().categories(REGIONS).horizontal().value_format(|v| format!("{}", v.round() as i64)).series(vec![
                Bars::new(tr("Errori 5xx", "5xx errors"), vec![14., 96., 38., 210.]).color(p.err),
                Bars::new(tr("Errori 4xx", "4xx errors"), vec![120., 240., 90., 150.]).color(p.warn),
            ])
        });
        let heat = cx.new(|_| {
            CalendarHeatmap::new()
                .days(incidents())
                .range((2025, 11, 13), (2026, 11, 12))
                .levels([15., 40., 90.])
                .highlight_today((2026, 11, 12))
                .label(tr("Incidenti", "Incidents"))
                .value_format(|m| format!("{} min", m as i64))
        });
        let health = cx.new(|_| {
            RadarChart::new().axes(["CPU", tr("Memoria", "Memory"), tr("Disco", "Disk"), tr("Rete", "Network"), tr("Coda", "Queue")]).max(100.).series(vec![
                Radar::new(tr("Adesso", "Now"), vec![64., 71., 38., 52., 46.]),
                Radar::new(tr("Soglia", "Limit"), vec![80., 80., 80., 80., 80.]).dashed(),
            ])
        });
        Self { latency, regions, heat, health }
    }

    fn kpis() -> Vec<MetricTile> {
        vec![
            MetricTile::new(tr("Richieste", "Requests"), Some(12.4), "k/s").icon(IconTile::new(IconName::Layers).series(0)).delta(Some(0.8)).caption(tr("picco 15,1 alle 11:30", "peak 15.1 at 11:30")).trend(wave(24, 0., 12., 2.)).series(0),
            MetricTile::new(tr("Latenza p95", "p95 latency"), Some(184.), "ms").icon(IconTile::new(IconName::Timer).series(1)).delta(Some(-12.)).caption(tr("obiettivo 250 ms", "target 250 ms")).trend(wave(24, 1., 180., 20.)).series(1),
            MetricTile::new(tr("Errori", "Errors"), Some(0.42), "%").icon(IconTile::new(IconName::TriangleAlert).series(3)).delta(Some(0.08)).caption(tr("soglia di allarme 1 %", "alert threshold 1 %")).trend(wave(24, 2., 0.4, 0.1)).series(3),
            MetricTile::new(tr("Disponibilità", "Uptime"), Some(99.94), "%").icon(IconTile::new(IconName::Check).series(2)).caption(tr("30 giorni, 3 incidenti", "30 days, 3 incidents")).bar(Some(99)),
            MetricTile::new(tr("Rilasci oggi", "Releases today"), Some(7.), "").icon(IconTile::new(IconSource::lucide("rocket")).series(4)).caption(tr("1 annullato", "1 rolled back")).trend(wave(12, 3., 4., 1.5)).series(4),
        ]
    }

    fn deploys() -> Vec<TimelineDay> {
        let dep = |id: &'static str, titolo: &'static str, ora: &'static str, minuto: i32, sotto: &'static str, tinta: usize, kind: EventKind| {
            TimelineItem::new(id, titolo).time(ora).minute(minuto).subtitle(sotto).label("Deploy").tint(tinta).kind(kind).icon(IconSource::lucide("rocket"))
        };
        vec![
            TimelineDay::new(tr("Oggi", "Today"), tr("gio 12 nov", "Thu 12 Nov")).today(true).items([
                dep("d1", "api-gateway 2.14.0", "09:12", 552, tr("progressivo · 12 min", "rolling · 12 min"), 0, EventKind::Block),
                dep("d2", "checkout 5.3.1", "11:40", 700, tr("annullato dopo 4 min", "rolled back after 4 min"), 3, EventKind::Outline),
                dep("d3", "search 3.0.2", "14:05", 845, tr("canary 5%", "canary 5%"), 1, EventKind::Block),
                dep("d4", "auth 1.9.0", "16:30", 990, tr("in programma", "scheduled"), 2, EventKind::Outline),
            ]),
            TimelineDay::new(tr("Domani", "Tomorrow"), tr("ven 13 nov", "Fri 13 Nov")).items([dep("d5", "billing 2.2.0", "10:00", 600, tr("finestra di manutenzione", "maintenance window"), 4, EventKind::Block)]),
            TimelineDay::new(tr("Sabato", "Saturday"), tr("sab 14 nov", "Sat 14 Nov")).items([dep("d6", "notifier 0.8.4", "03:00", 180, tr("correzione della coda", "queue fix"), 5, EventKind::Block)]),
        ]
    }

    fn view(&self) -> impl IntoElement {
        let chart = |h: f32, v: AnyElement| div().h(px(h)).child(v);
        Dashboard::new("monitor-overview")
            .split(9)
            .kpi_max(5)
            .kpis(Self::kpis())
            .main([
                DashSection::new(tr("Latenze nelle ultime 24 ore", "Latency over the last 24 hours")).action(Pill::new("p50 · p95 · p99")).full().child(chart(240., self.latency.clone().into_any_element())),
                DashSection::new(tr("Errori per regione", "Errors by region")).action(Pill::new(tr("oggi", "today"))).child(chart(220., self.regions.clone().into_any_element())),
                DashSection::new(tr("Risorse del cluster", "Cluster resources")).action(Pill::new("%")).child(chart(220., self.health.clone().into_any_element())),
                DashSection::new(tr("Incidenti in 12 mesi", "Incidents in 12 months")).action(Pill::new(tr("minuti per giorno", "minutes per day")).tone(Tone::Warn)).full().child(chart(170., self.heat.clone().into_any_element())),
            ])
            .aside([DashSection::new(tr("Rilasci", "Releases")).action(Pill::new("7").tone(Tone::Accent)).child(Timeline::new(Self::deploys()).id("monitor-deploys").upcoming(14 * 60).max_days(2))])
    }
}

fn shifts() -> Vec<CalEvent> {
    let people = ["Ana", "Bo", "Cai"];
    let mut v = Vec::new();
    for week in -1..=2i64 {
        let mon = TODAY.week_start().add_days(week * 7);
        for dow in 0..7i64 {
            let day = mon.add_days(dow);
            let who = |n: i64| people[((week * 7 + dow + n).rem_euclid(3)) as usize];
            let (a, b) = (who(0), who(1));
            v.push(CalEvent::new(format!("m{week}-{dow}"), format!("{}: {a}", tr("Mattina", "Morning")), CalRange::on_day(day, 6 * 60, 14 * 60)).subtitle(tr("reperibile", "on call")).tint(((week * 7 + dow).rem_euclid(3)) as usize).movable(false));
            v.push(CalEvent::new(format!("p{week}-{dow}"), format!("{}: {b}", tr("Pomeriggio", "Afternoon")), CalRange::on_day(day, 14 * 60, 22 * 60)).subtitle(tr("reperibile", "on call")).tint(((week * 7 + dow + 1).rem_euclid(3)) as usize).movable(false));
        }
        v.push(CalEvent::new(format!("w{week}-a"), tr("Manutenzione database", "Database maintenance"), CalRange::on_day(mon.add_days(2), 9 * 60, 11 * 60)).subtitle("db-main").tint(3).kind(EventKind::Outline).icon(IconSource::lucide("database")));
        v.push(CalEvent::new(format!("w{week}-b"), tr("Rotazione dei certificati", "Certificate rotation"), CalRange::on_day(mon.add_days(4), 16 * 60, 17 * 60 + 30)).tint(3).kind(EventKind::Outline).icon(IconSource::lucide("shield-check")));
    }
    v.push(CalEvent::new("freeze", tr("Congelamento dei rilasci", "Release freeze"), CalRange::on_day(TODAY.add_days(6), 0, 0)).all_day(true).tint(5).kind(EventKind::Emphasis).movable(false));
    v
}

impl MonitorPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let want = std::env::var("KOSMOS_TAB").unwrap_or_default();
        let tab = want.parse::<usize>().ok().or_else(|| TABS.iter().position(|t| t.0 == want)).unwrap_or(0).min(TABS.len() - 1);
        let calendar = cx.new(|cx| Calendar::new(window, cx));
        calendar.update(cx, |c, cx| {
            c.set_anchor(TODAY, cx);
            c.set_today(TODAY, 10 * 60 + 42, cx);
            c.set_hours(6, 22, cx);
            c.set_events(shifts(), cx);
            c.set_categories(vec![CalCategory::new("Ana", 0), CalCategory::new("Bo", 1), CalCategory::new("Cai", 2)], cx);
            c.set_legend(vec![CalLegendItem::new(tr("Reperibilità", "On call"), EventKind::Block), CalLegendItem::new(tr("Manutenzione", "Maintenance"), EventKind::Outline), CalLegendItem::new(tr("Congelamento", "Freeze"), EventKind::Emphasis)], cx);
        });
        Self { tab, overview: Overview::new(cx), services: servizi::build(window, cx), runbook: cx.new(|cx| runbook::Runbook::new(window, cx)), calendar }
    }
}

impl Render for MonitorPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let tabs = Tabs::new("monitor-tabs", TABS.iter().map(|t| tr(t.1, t.2)), self.tab).on_select(move |i, _, cx| {
            this.update(cx, |p, cx| {
                p.tab = i;
                cx.notify();
            })
        });
        let narrow = std::env::var("KOSMOS_NARROW").is_ok();
        let body = match self.tab {
            0 => self.overview.view().into_any_element(),
            1 => {
                let md = Card::new().child(div().h(px(620.)).child(self.services.clone()));
                if narrow { div().w(px(560.)).child(md).into_any_element() } else { md.into_any_element() }
            }
            2 => self.runbook.clone().into_any_element(),
            _ => Card::new().padding(px(0.)).child(div().h(px(640.)).rounded(Kosmos::get(cx).theme.shape.r_lg).overflow_hidden().child(self.calendar.clone())).into_any_element(),
        };
        Page::new(tr("Monitor di servizi", "Service monitor"))
            .eyebrow(tr("Vetrina · non di studio", "Showcase · not study"))
            .subtitle(tr("Gli stessi componenti nati per Athena, in un cruscotto operativo", "The same components built for Athena, in an operations dashboard"))
            .child(div().flex().flex_col().gap_4().child(tabs).child(body))
    }
}
