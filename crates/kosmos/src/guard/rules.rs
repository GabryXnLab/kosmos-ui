//! Le regole: ognuna ha un id, un conteggio sulle righe di codice di un file e un messaggio «usa X».

/// Costruttori di colore a mano: nelle viste il colore viene da `Palette`.
const COLOR: [&str; 6] = ["rgb(", "rgba(", "hsla(", "hsl(", "white()", "black()"];
/// Durata scritta a mano (il movimento viene da `Motion`).
const DURATION_LITERAL: &str = "Duration::from_millis(";
const CHAINS: [&str; 3] = ["div()", "h_flex()", "v_flex()"];

/// Regola.
pub struct Rule {
    pub id: &'static str,
    /// Occorrenze nelle righe di codice di un file (commenti e modulo di test già tolti).
    pub count: fn(&[&str]) -> u32,
    /// Cosa fare invece: la primitiva o il token e il comando che ne mostra la firma.
    pub message: &'static str,
}

pub const RULES: [Rule; 7] = [
    Rule {
        id: "colore",
        count: |l| tokens(l, &COLOR),
        message: "colore scritto a mano: usa un token (`Kosmos::get(cx).palette`, es. `p.fg2`, `p.accent`) o un componente; `scripts/api.sh Palette`",
    },
    Rule {
        id: "raggio",
        count: |l| tokens(l, &[".rounded"]),
        message: "raggio scritto a mano: usa `Shape` (`Kosmos::get(cx).shape`, `Shape::inner` per l'annidato) o un componente con superficie (`Card`); `scripts/api.sh Shape`",
    },
    Rule {
        id: "durata",
        count: |l| tokens(l, &[DURATION_LITERAL, "Animation::new("]),
        message: "durata o animazione scritta a mano: usa `Motion` (`Kosmos::get(cx).motion.animation(..)`, `.appear()`) o `Enter`; `scripts/api.sh Motion`",
    },
    Rule {
        id: "spaziatura",
        count: |l| {
            let (free, measures, _) = super::spacing::counts_in(l);
            free + measures
        },
        message: "spaziatura numerica: usa la scala `Space` (`.gap(sp.s2)`) o le primitive `Stack`, `Row`, `Cluster`, `Inset` con `Spacing::S2`; `scripts/api.sh Space`, `scripts/api.sh Stack`",
    },
    Rule {
        id: "catena",
        count: |l| tokens(l, &CHAINS),
        message: "catena di layout `div()`/`h_flex()`/`v_flex()`: usa `Stack`, `Row`, `Cluster`, `Inset`, `Frame`, `Scroll`, `Layer` (`use kosmos::prelude::*`); `scripts/api.sh Stack`",
    },
    Rule {
        id: "renderer",
        count: |l| l.iter().filter(|s| gpui_kit_import(s)).count() as u32,
        message: "import diretto del renderer: usa `kosmos::prelude::*` e i tipi di `kosmos`, non `gpui_kit`; `scripts/api.sh prelude`",
    },
    Rule {
        id: "tocco",
        count: |l| super::touch::touch_lines(&l.join("\n")).len() as u32,
        message: "tocco a mano che l'ispettore non vede: usa un componente Kosmos (`Button`, `ListRow`, `Card`…), dichiara il nodo con `.probe(..)` nella stessa catena o motiva con `// tocco: <motivo>`; `scripts/api.sh Probe`",
    },
];

pub(super) fn rule(id: &str) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.id == id)
}

/// Occorrenze della regola `id` in un sorgente (le stesse che il cricchetto conta per file).
pub fn count(id: &str, text: &str) -> u32 {
    (rule(id).unwrap_or_else(|| panic!("regola sconosciuta `{id}`")).count)(&code_lines(text))
}

/// Il primo colore o la prima durata scritti a mano in una riga: la lista che `tests/it/style_guard.rs` di Kosmos applica
/// ai propri sorgenti.
pub fn style_literal(line: &str) -> Option<&'static str> {
    COLOR.iter().chain([&DURATION_LITERAL]).find(|w| tokens(&[line], &[w]) > 0).copied()
}

/// Righe di codice di un sorgente come `scripts/kpi.py` (`code_lines`): senza righe vuote e commenti `//`, e fino al
/// modulo di test (un `#[cfg(test)]` seguito da `mod`; su una funzione o un campo non chiude il file).
pub(super) fn code_lines(text: &str) -> Vec<&str> {
    let raw: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (n, line) in raw.iter().enumerate() {
        let s = line.trim();
        if s.starts_with("#[cfg(test)]") && opens_module(raw.get(n + 1).copied().unwrap_or_default()) {
            break;
        }
        if !s.is_empty() && (!s.starts_with("//") || s.starts_with(super::touch::EXCUSE)) {
            out.push(*line);
        }
    }
    out
}

pub(super) fn opens_module(next: &str) -> bool {
    let next = next.trim();
    let next = ["pub(crate) ", "pub(super) ", "pub "].iter().find_map(|p| next.strip_prefix(p)).unwrap_or(next);
    next.strip_prefix("mod").is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Occorrenze dei pattern: un pattern che comincia con una lettera non può seguire un identificatore (`is_rgb(` non è
/// `rgb(`), e uno che finisce con una lettera non può precedere una lettera (`.rounded` sì in `.rounded_md()`, no in `.roundedX`).
fn tokens(lines: &[&str], patterns: &[&str]) -> u32 {
    let mut n = 0;
    for line in lines {
        let b = line.as_bytes();
        for p in patterns {
            n += line.match_indices(p).filter(|(i, _)| {
                let before = *i > 0 && is_ident(b[*i - 1]) && is_ident(p.as_bytes()[0]);
                let after = b.get(i + p.len()).is_some_and(u8::is_ascii_alphanumeric) && is_ident(p.as_bytes()[p.len() - 1]);
                !before && !after
            }).count() as u32;
        }
    }
    n
}

/// `use gpui_kit` o `pub use gpui_kit` (come `^\s*(?:pub )?use gpui_kit\b` di `scripts/kpi.py`).
fn gpui_kit_import(line: &str) -> bool {
    let t = line.trim_start();
    let t = t.strip_prefix("pub ").unwrap_or(t);
    t.strip_prefix("use gpui_kit").is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}
