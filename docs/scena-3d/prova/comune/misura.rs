//! Percentili, memoria e tempo GPU del processo (fdinfo di amdgpu), una riga `chiave=valore` per caso.
use std::{collections::HashMap, fs};

pub fn pct(v: &[f64], p: f64) -> f64 {
    if v.is_empty() { return f64::NAN }
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * p).round() as usize]
}
pub fn riga(nome: &str, v: &[f64]) -> String {
    format!("{nome}: p50={:.2} p95={:.2} p99={:.2} max={:.2} n={}", pct(v, 0.5), pct(v, 0.95), pct(v, 0.99), pct(v, 1.), v.len())
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Processo { pub pss_mb: f64, pub rss_mb: f64, pub vram_mb: f64, pub gtt_mb: f64, pub gfx_ms: f64 }

pub fn processo() -> Processo {
    let mut r = Processo::default();
    let num = |l: &str| l.split_whitespace().nth(1).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.);
    for l in fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default().lines() {
        if l.starts_with("Pss:") { r.pss_mb = num(l) / 1024. }
        if l.starts_with("Rss:") { r.rss_mb = num(l) / 1024. }
    }
    // Più descrittori dello stesso client DRM: si conta una volta sola.
    let mut clienti: HashMap<String, [f64; 3]> = HashMap::new();
    for f in fs::read_dir("/proc/self/fdinfo").into_iter().flatten().flatten() {
        let s = fs::read_to_string(f.path()).unwrap_or_default();
        let Some(id) = s.lines().find(|l| l.starts_with("drm-client-id")) else { continue };
        let c = clienti.entry(id.into()).or_default();
        for l in s.lines() {
            if l.starts_with("drm-memory-vram") { c[0] = num(l) / 1024. }
            if l.starts_with("drm-memory-gtt") { c[1] = num(l) / 1024. }
            if l.starts_with("drm-engine-gfx") { c[2] = num(l) / 1e6 }
        }
    }
    for c in clienti.values() { r.vram_mb += c[0]; r.gtt_mb += c[1]; r.gfx_ms += c[2]; }
    r
}
/// Carico della CPU, occupazione e frequenza della GPU: dicono se la macchina era libera.
pub fn carico() -> String {
    let gpu: String = (0..4).filter_map(|k| {
        let d = format!("/sys/class/drm/card{k}/device");
        let uso = fs::read_to_string(format!("{d}/gpu_busy_percent")).ok()?;
        let mhz = fs::read_to_string(format!("{d}/pp_dpm_sclk")).unwrap_or_default();
        Some(format!(" gpu {}% {}", uso.trim(), mhz.lines().find(|l| l.contains('*')).unwrap_or("")))
    }).collect();
    fs::read_to_string("/proc/loadavg").unwrap_or_default().trim().to_owned() + &gpu
}
