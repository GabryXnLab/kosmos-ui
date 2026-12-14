//! Tab «Servizi» del monitor: `MasterDetail` (elenco servizi → dettaglio con `Gauge` e `DataView`). Sta dentro una tab,
//! quindi passa a lista/dettaglio dalla larghezza del contenitore, non da quella della finestra.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

use super::dati::{SERVICES, Service, endpoints, tr};

struct Endpoints(Vec<(String, f64, f64, f64)>);

impl TableSource for Endpoints {
    fn rows(&self) -> usize {
        self.0.len()
    }

    fn cell(&self, r: usize, c: usize) -> Cell {
        let (path, p95, err, rps) = &self.0[r];
        match c {
            0 => Cell::text(path.clone()),
            1 => Cell::Number { value: Some(*p95), unit: Some("ms".into()) },
            2 => Cell::Status(if *err > 1.5 { Tone::Err } else if *err > 0.5 { Tone::Warn } else { Tone::Ok }, format!("{err:.2} %").into()),
            _ => Cell::Number { value: Some(*rps), unit: Some("/s".into()) },
        }
    }
}

struct ServiceDetail {
    svc: &'static Service,
    gauges: [Entity<Gauge>; 3],
    table: Entity<DataView>,
}

impl ServiceDetail {
    fn new(svc: &'static Service, window: &mut Window, cx: &mut App) -> Self {
        let pct = |v: f64| format!("{} %", v.round() as i64);
        let tone = |v: f64| if v > 80. { Tone::Err } else if v > 65. { Tone::Warn } else { Tone::Ok };
        let gauges = [
            cx.new(|_| Gauge::new(svc.cpu).caption("CPU").tone(tone(svc.cpu)).value_format(pct)),
            cx.new(|_| Gauge::new(svc.mem).caption(tr("Memoria", "Memory")).tone(tone(svc.mem)).value_format(pct)),
            cx.new(|_| Gauge::new(svc.budget).caption(tr("Budget errori", "Error budget")).target(50.).value_format(pct)),
        ];
        let rows = endpoints(svc);
        let cols = vec![Column::text("Endpoint").width(px(300.)), Column::number("p95", 0).width(px(96.)), Column::status(tr("Errori", "Errors")).width(px(110.)), Column::number(tr("Carico", "Load"), 0).width(px(96.))];
        let slow = rows.iter().map(|r| r.1).collect::<Vec<_>>();
        let table = cx.new(|cx| {
            DataView::new(format!("ep-{}", svc.id), cols, Endpoints(rows), window, cx)
                .chips(vec![FilterChip::new("slow", tr("Lenti", "Slow"))])
                .filter(move |r, q, chips| (q.is_empty() || ENDPOINTS_NAMES[r].to_lowercase().contains(&q.to_lowercase())) && (chips.is_empty() || slow[r] > 250.))
        });
        Self { svc, gauges, table }
    }
}

/// Nomi usati dal filtro di ricerca (stessi di `endpoints`, nello stesso ordine).
const ENDPOINTS_NAMES: [&str; 8] = ["GET /v1/items", "GET /v1/items/{id}", "POST /v1/session", "GET /v1/health", "POST /v1/events", "GET /v1/export", "POST /v1/webhook", "POST /v1/batch"];

impl Render for ServiceDetail {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let s = self.svc;
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(SectionHeader::new(s.id).eyebrow(s.region))
                    .child(Pill::new(s.status()).tone(s.tone())),
            )
            .child(div().flex().gap_3().children(self.gauges.iter().map(|g| div().flex_1().min_w_0().h(px(140.)).child(g.clone()))))
            .child(div().h(px(280.)).child(self.table.clone()))
    }
}

pub fn build(window: &mut Window, cx: &mut App) -> Entity<MasterDetail> {
    let items = SERVICES
        .iter()
        .map(|s| {
            let uptime = Labels::get(cx).decimal(format!("{:.2} %", s.uptime));
            ListItem::new(s.id, s.id).subtitle(s.region).trailing(uptime, s.tone()).icon(IconName::Layers)
        })
        .collect();
    let details: Vec<Entity<ServiceDetail>> = SERVICES.iter().map(|s| cx.new(|cx| ServiceDetail::new(s, window, cx))).collect();
    let detail = move |it: &ListItem, _: &mut Window, _: &mut App| {
        let i = SERVICES.iter().position(|s| s.id == it.id.as_ref()).unwrap_or(0);
        details[i].clone().into_any_element()
    };
    let md = cx.new(|cx| MasterDetail::new("monitor-servizi", items, Some(tr("Cerca un servizio", "Search a service")), detail, window, cx));
    md.update(cx, |m, cx| m.select("checkout", cx));
    md
}
