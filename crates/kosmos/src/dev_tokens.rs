//! Ricarica dei token a caldo (feature `dev-tokens`, solo esempi): `KOSMOS_TOKENS=<file.toml>` rilegge il tema
//! dal file quando cambia e ridisegna; `KOSMOS_TOKENS_DUMP=<file.toml>` scrive il preset corrente e chiude.
//!
//! Flusso: `KOSMOS_TOKENS=/tmp/t.toml cargo run --features examples --example vetrina` (se il file non esiste lo crea dai valori veri del
//! preset), si modifica il file, entro ~0,5 s la finestra cambia. Il valore scelto si riporta a mano nel `.rs` del
//! preset (`presets/`): il file non è un formato di produzione. I campi assenti restano quelli del preset.
//! Coperti: colori dei due aspetti (`[light]`, `[dark]`, `series`), `[shape]` (raggi, misure,
//! booleani), `[space]` (passi della scala di spaziatura), `[motion]` in millisecondi. Famiglie dei font e `Controls` no.
//! Il dump scrive anche `[fonts]` e `[type.<ruolo>]` in sola lettura (`apply` li ignora): li usa
//! `scripts/tokens-web.py`, che ne ricava i token CSS e JSON per le dashboard web delle app.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gpui_kit::{App, Hsla, Pixels, Rgba, px};

use crate::theme::{Kosmos, Theme, replace_theme};
use crate::tokens::{Motion, Palette, Shape};

fn color_slots(p: &mut Palette) -> Vec<(&'static str, &mut Hsla)> {
    vec![
        ("desk", &mut p.desk), ("bg", &mut p.bg), ("surface", &mut p.surface), ("raised", &mut p.raised), ("float", &mut p.float),
        ("hover", &mut p.hover), ("press", &mut p.press), ("line", &mut p.line), ("line_strong", &mut p.line_strong),
        ("fg", &mut p.fg), ("fg2", &mut p.fg2), ("fg3", &mut p.fg3), ("primary", &mut p.primary), ("on_primary", &mut p.on_primary),
        ("accent", &mut p.accent), ("on_accent", &mut p.on_accent), ("highlight", &mut p.highlight), ("ok", &mut p.ok),
        ("warn", &mut p.warn), ("err", &mut p.err), ("info", &mut p.info), ("scrim", &mut p.scrim),
    ]
}

fn size_slots(s: &mut Shape) -> Vec<(&'static str, &mut Pixels)> {
    vec![
        ("r_xs", &mut s.r_xs), ("r_sm", &mut s.r_sm), ("r_md", &mut s.r_md), ("r_lg", &mut s.r_lg), ("r_xl", &mut s.r_xl),
        ("r_win", &mut s.r_win), ("control_h", &mut s.control_h), ("control_h_sm", &mut s.control_h_sm),
        ("control_h_lg", &mut s.control_h_lg), ("row_h", &mut s.row_h), ("rail_w", &mut s.rail_w), ("rail_w_compact", &mut s.rail_w_compact),
        ("dock_below", &mut s.dock_below), ("compact_below", &mut s.compact_below), ("content_max_w", &mut s.content_max_w),
        ("inspector_w", &mut s.inspector_w), ("card_min_w", &mut s.card_min_w), ("page_pad", &mut s.page_pad),
        ("gutter", &mut s.gutter), ("bp_sm", &mut s.bp_sm), ("bp_md", &mut s.bp_md), ("bp_lg", &mut s.bp_lg), ("bp_xl", &mut s.bp_xl),
        ("icon", &mut s.icon), ("icon_xs", &mut s.icon_xs), ("icon_sm", &mut s.icon_sm), ("hairline", &mut s.hairline),
        ("stroke", &mut s.stroke), ("bar", &mut s.bar), ("control_h_xs", &mut s.control_h_xs),
    ]
}

fn flag_slots(s: &mut Shape) -> Vec<(&'static str, &mut bool)> {
    vec![("pill_controls", &mut s.pill_controls), ("card_shadow", &mut s.card_shadow)]
}

fn time_slots(m: &mut Motion) -> Vec<(&'static str, &mut Duration)> {
    vec![("fast", &mut m.fast), ("base", &mut m.base), ("slow", &mut m.slow), ("toast", &mut m.toast), ("hover_open", &mut m.hover_open), ("hover_close", &mut m.hover_close), ("spin", &mut m.spin), ("shimmer", &mut m.shimmer), ("stagger", &mut m.stagger)]
}

fn to_hex(c: Hsla) -> String {
    let r: Rgba = c.into();
    let b = |v: f32| (v * 255.).round() as u8;
    if r.a >= 1. { format!("#{:02x}{:02x}{:02x}", b(r.r), b(r.g), b(r.b)) } else { format!("#{:02x}{:02x}{:02x}{:02x}", b(r.r), b(r.g), b(r.b), b(r.a)) }
}

fn from_hex(v: &toml::Value, key: &str) -> Result<Hsla, String> {
    let s = v.as_str().ok_or_else(|| format!("{key}: serve una stringa \"#rrggbb\""))?;
    Rgba::try_from(s).map(Hsla::from).map_err(|e| format!("{key}: {e}"))
}

fn number(v: &toml::Value, key: &str) -> Result<f64, String> {
    v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).ok_or_else(|| format!("{key}: serve un numero"))
}

/// Il tema come TOML, con i valori veri (punto di partenza del file da modificare).
pub fn dump(theme: &Theme) -> String {
    let mut t = *theme;
    let mut out = format!("# Token di «{}» (Kosmos dev-tokens): modifica e salva, la finestra si ridisegna.\n", t.name);
    for (name, pal) in [("light", &mut t.light), ("dark", &mut t.dark)] {
        let _ = writeln!(out, "\n[{name}]");
        for (k, c) in color_slots(pal) {
            let _ = writeln!(out, "{k} = \"{}\"", to_hex(*c));
        }
        let series: Vec<String> = pal.series.iter().map(|c| format!("\"{}\"", to_hex(*c))).collect();
        let _ = writeln!(out, "series = [{}]", series.join(", "));
    }
    out.push_str("\n[shape]\n");
    for (k, v) in size_slots(&mut t.shape) {
        let _ = writeln!(out, "{k} = {:?}", f32::from(*v));
    }
    for (k, v) in flag_slots(&mut t.shape) {
        let _ = writeln!(out, "{k} = {v}");
    }
    out.push_str("\n[space]\n");
    for (k, v) in t.space.slots() {
        let _ = writeln!(out, "{k} = {:?}", f32::from(*v));
    }
    out.push_str("\n[motion] # millisecondi\n");
    for (k, d) in time_slots(&mut t.motion) {
        let _ = writeln!(out, "{k} = {}", d.as_millis());
    }
    let _ = write!(out, "\n[fonts] # sola lettura\nui = {:?}\nmono = {:?}\n", t.fonts.ui, t.fonts.mono);
    let ts = t.type_scale;
    for (k, s) in [("eyebrow", ts.eyebrow), ("small", ts.small), ("body", ts.body), ("lead", ts.lead), ("title", ts.title), ("heading", ts.heading), ("display", ts.display), ("hero", ts.hero)] {
        let _ = write!(
            out,
            "\n[type.{k}] # sola lettura\nsize = {:?}\nline_height = {:?}\nweight = {:?}\ntracking = {:?}\n",
            f32::from(s.size), f32::from(s.line_height), s.weight.0, s.tracking
        );
    }
    out
}

fn apply_palette(p: &mut Palette, tbl: &toml::Table) -> Result<(), String> {
    for (k, c) in color_slots(p) {
        if let Some(v) = tbl.get(k) {
            *c = from_hex(v, k)?;
        }
    }
    if let Some(v) = tbl.get("series") {
        let arr = v.as_array().filter(|a| a.len() == 8).ok_or("series: servono 8 colori")?;
        for (slot, v) in p.series.iter_mut().zip(arr) {
            *slot = from_hex(v, "series")?;
        }
    }
    Ok(())
}

/// Sovrascrive i campi presenti in `src` (TOML nel formato di [`dump`]) e lascia gli altri.
pub fn apply(theme: &mut Theme, src: &str) -> Result<(), String> {
    let doc: toml::Table = src.parse().map_err(|e| format!("TOML non valido: {e}"))?;
    let mut t = *theme;
    if let Some(tbl) = doc.get("light").and_then(|v| v.as_table()) {
        apply_palette(&mut t.light, tbl)?;
    }
    if let Some(tbl) = doc.get("dark").and_then(|v| v.as_table()) {
        apply_palette(&mut t.dark, tbl)?;
    }
    if let Some(tbl) = doc.get("shape").and_then(|v| v.as_table()) {
        for (k, v) in size_slots(&mut t.shape) {
            if let Some(x) = tbl.get(k) {
                *v = px(number(x, k)? as f32);
            }
        }
        for (k, v) in flag_slots(&mut t.shape) {
            if let Some(x) = tbl.get(k) {
                *v = x.as_bool().ok_or_else(|| format!("{k}: serve true/false"))?;
            }
        }
    }
    if let Some(tbl) = doc.get("space").and_then(|v| v.as_table()) {
        for (k, v) in t.space.slots() {
            if let Some(x) = tbl.get(k) {
                *v = px(number(x, k)? as f32);
            }
        }
    }
    if let Some(tbl) = doc.get("motion").and_then(|v| v.as_table()) {
        for (k, d) in time_slots(&mut t.motion) {
            if let Some(x) = tbl.get(k) {
                *d = Duration::from_secs_f64(number(x, k)?.max(0.) / 1000.);
            }
        }
    }
    *theme = t;
    Ok(())
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn reload(path: &Path, mtime: SystemTime, first: bool, cx: &mut App) {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => return eprintln!("[kosmos] {}: {e}", path.display()),
    };
    // Dal tema dell'app, non da quello in uso: contrasto e scala del testo si riapplicano dopo, una volta sola.
    let mut theme = Kosmos::get(cx).base;
    match apply(&mut theme, &text) {
        Ok(()) => {
            replace_theme(theme, cx);
            if first {
                eprintln!("[kosmos] token letti da {}", path.display());
            } else {
                let ms = SystemTime::now().duration_since(mtime).map_or(0, |d| d.as_millis());
                eprintln!("[kosmos] token ricaricati in {ms} ms (dalla modifica del file)");
            }
        }
        Err(e) => eprintln!("[kosmos] token ignorati: {e}"),
    }
}

/// Da chiamare dopo `install`. `KOSMOS_TOKENS_DUMP` scrive il preset e chiude; `KOSMOS_TOKENS` crea il file se manca,
/// lo applica e poi ne controlla la data ogni 500 ms. Senza variabili non fa nulla.
pub fn watch_from_env(cx: &mut App) {
    if let Ok(out) = std::env::var("KOSMOS_TOKENS_DUMP") {
        match std::fs::write(&out, dump(&Kosmos::get(cx).base)) {
            Ok(()) => eprintln!("[kosmos] preset scritto in {out}"),
            Err(e) => eprintln!("[kosmos] {out}: {e}"),
        }
        cx.quit();
        return;
    }
    let Ok(path) = std::env::var("KOSMOS_TOKENS").map(PathBuf::from) else { return };
    if !path.exists() {
        match std::fs::write(&path, dump(&Kosmos::get(cx).base)) {
            Ok(()) => eprintln!("[kosmos] creato {} dal preset", path.display()),
            Err(e) => return eprintln!("[kosmos] {}: {e}", path.display()),
        }
    }
    let (mut seen, mut first) = (None, true);
    cx.spawn(async move |cx| {
        loop {
            let now = modified(&path);
            if now.is_some() && now != seen {
                seen = now;
                if let Some(m) = now {
                    cx.update(|cx| reload(&path, m, first, cx));
                    first = false;
                }
            }
            cx.background_executor().timer(Duration::from_secs_f32(0.5)).await;
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    #[test]
    fn dump_then_apply_is_identity_on_exported_fields() {
        let base = presets::athena();
        let mut t = base;
        apply(&mut t, &dump(&base)).expect("il dump si rilegge");
        assert_eq!(t.shape, base.shape);
        assert_eq!(t.space, base.space);
        assert_eq!(t.motion, base.motion);
        assert_eq!(to_hex(t.dark.primary), to_hex(base.dark.primary));
        assert_eq!(to_hex(t.light.scrim), to_hex(base.light.scrim));
    }

    #[test]
    fn dump_exports_fonts_and_type_scale_as_toml() {
        let base = presets::athena();
        let doc: toml::Table = dump(&base).parse().expect("TOML valido");
        assert_eq!(doc["fonts"]["ui"].as_str(), Some(base.fonts.ui));
        let body = &doc["type"]["body"];
        assert_eq!(body["size"].as_float(), Some(f64::from(f32::from(base.type_scale.body.size))));
        assert_eq!(body["weight"].as_float(), Some(f64::from(base.type_scale.body.weight.0)));
        assert_eq!(doc["type"].as_table().map(|t| t.len()), Some(8));
    }

    #[test]
    fn apply_overrides_only_present_fields() {
        let base = presets::athena();
        let mut t = base;
        apply(&mut t, "[dark]\nprimary = \"#112233\"\n[shape]\nr_md = 3\ncard_shadow = false\n[space]\ns2 = 9\n").expect("valido");
        assert_eq!(f32::from(t.space.s2), 9.);
        assert_eq!(t.space.s3, base.space.s3);
        assert_eq!(to_hex(t.dark.primary), "#112233");
        assert_eq!(f32::from(t.shape.r_md), 3.);
        assert!(!t.shape.card_shadow);
        assert_eq!(t.dark.bg, base.dark.bg);
        assert_eq!(t.shape.r_lg, base.shape.r_lg);
        assert!(apply(&mut t, "[dark]\nbg = \"rosso\"").is_err());
        assert!(apply(&mut t, "non toml [").is_err());
    }

    #[gpui_kit::test]
    fn reloading_does_not_pile_up_the_text_scale(cx: &mut gpui_kit::TestAppContext) {
        let path = std::env::temp_dir().join(format!("kosmos-tokens-{}.toml", std::process::id()));
        std::fs::write(&path, "[space]\ns2 = 9\n").expect("scrittura");
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::install(presets::athena(), true, cx);
            crate::set_accessibility(false, 1.5, cx);
            let before = Kosmos::get(cx).theme.type_scale.body.size;
            for _ in 0..3 {
                reload(&path, SystemTime::now(), false, cx);
            }
            assert_eq!(Kosmos::get(cx).theme.type_scale.body.size, before);
        });
        let _ = std::fs::remove_file(&path);
    }
}
