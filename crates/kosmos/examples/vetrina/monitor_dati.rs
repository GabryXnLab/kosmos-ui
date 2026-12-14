//! Dati inventati e deterministici della pagina «Monitor» (servizi, latenze, incidenti, endpoint) e `tr`, che sceglie il
//! testo della pagina secondo `KOSMOS_LANG` (i testi dei componenti li sceglie `set_labels`, non la pagina).

use std::sync::{Arc, OnceLock};

use kosmos::*;

pub fn english() -> bool {
    static EN: OnceLock<bool> = OnceLock::new();
    *EN.get_or_init(|| std::env::var("KOSMOS_LANG").is_ok_and(|v| v == "en"))
}

pub fn tr(it: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { it }
}

pub const TODAY: CalDate = CalDate::new(2026, 11, 12);

pub struct Service {
    pub id: &'static str,
    pub region: &'static str,
    pub uptime: f64,
    pub p95: f64,
    pub errors: f64,
    pub cpu: f64,
    pub mem: f64,
    pub budget: f64,
}

impl Service {
    pub fn tone(&self) -> Tone {
        if self.errors > 1.5 {
            Tone::Err
        } else if self.errors > 0.5 {
            Tone::Warn
        } else {
            Tone::Ok
        }
    }

    pub fn status(&self) -> &'static str {
        match self.tone() {
            Tone::Err => tr("critico", "critical"),
            Tone::Warn => tr("degradato", "degraded"),
            _ => tr("in salute", "healthy"),
        }
    }
}

pub const SERVICES: [Service; 6] = [
    Service { id: "api-gateway", region: "eu-west", uptime: 99.99, p95: 84., errors: 0.04, cpu: 46., mem: 58., budget: 92. },
    Service { id: "auth", region: "eu-west", uptime: 99.97, p95: 61., errors: 0.08, cpu: 38., mem: 44., budget: 85. },
    Service { id: "checkout", region: "us-east", uptime: 99.82, p95: 312., errors: 0.91, cpu: 78., mem: 71., budget: 41. },
    Service { id: "search", region: "us-east", uptime: 99.95, p95: 140., errors: 0.12, cpu: 64., mem: 82., budget: 76. },
    Service { id: "billing", region: "ap-south", uptime: 99.90, p95: 205., errors: 0.30, cpu: 52., mem: 49., budget: 63. },
    Service { id: "notifier", region: "sa-east", uptime: 99.60, p95: 520., errors: 2.4, cpu: 88., mem: 66., budget: 12. },
];

pub const REGIONS: [&str; 4] = ["eu-west", "us-east", "ap-south", "sa-east"];

/// `n` punti di una curva liscia attorno a `base`, per le sparkline e i grafici.
pub fn wave(n: usize, phase: f64, base: f64, amp: f64) -> Arc<[f64]> {
    (0..n).map(|i| base + amp * ((i as f64 * 0.7 + phase).sin() + (i as f64 * 0.23).cos() * 0.5)).collect()
}

/// Minuti di incidente per giorno negli ultimi 12 mesi: pochi giorni, scelti da un hash fisso.
pub fn incidents() -> Vec<((i32, u32, u32), f64)> {
    (0..365)
        .filter_map(|back| {
            let h = (back * 7919 + 13) % 97;
            (h % 9 == 0).then(|| {
                let d = TODAY.add_days(-(back as i64));
                ((d.y, u32::from(d.m), u32::from(d.d)), f64::from(h % 80 + 8))
            })
        })
        .collect()
}

/// Endpoint di un servizio: (metodo e percorso, p95 in ms, errori %, richieste/s), derivati dal servizio.
pub fn endpoints(s: &Service) -> Vec<(String, f64, f64, f64)> {
    const PATHS: [&str; 8] = ["GET /v1/items", "GET /v1/items/{id}", "POST /v1/session", "GET /v1/health", "POST /v1/events", "GET /v1/export", "POST /v1/webhook", "POST /v1/batch"];
    PATHS
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let k = k as f64;
            let slow = if k == 5. || k == 7. { 2.2 } else { 0.5 + k * 0.08 };
            (p.to_string(), (s.p95 * slow).round(), (s.errors * (0.3 + (k * 0.37) % 1.6) * 100.).round() / 100., (900. - k * 95.).max(40.))
        })
        .collect()
}
