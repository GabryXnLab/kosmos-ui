//! Lint di comportamento sul tema dell'app (C4, A-06): le soglie di contrasto dei test dei preset, applicabili a ogni `Theme`.

use crate::Theme;
use crate::tokens::{Palette, contrast};

/// Contrasto AA degli stati sul tema `theme`, nei due modi chiaro e scuro; una riga per difetto.
///
/// Soglie (le stesse di `presets/tests.rs`): `fg` e `fg2` 4,5 e `fg3` 3 su ogni livello; testo sul primario e
/// sull'accento 4,5, e 4 in hover e pressione; `ok warn err info accent` 3 su ogni livello (AA per grafica e testo grande: Athena chiaro li ha fra 3,1 e 4,1, solo Mono regge 4,5 come testo); testo di un
/// controllo disabilitato 3 sul suo fondo. Da chiamare in un test dell'app sul tema che installa.
pub fn theme_contrast(theme: &Theme) -> Result<(), Vec<String>> {
    let mut bad = Vec::new();
    for p in [&theme.light, &theme.dark] {
        check(theme.name, p, &mut bad);
    }
    if bad.is_empty() { Ok(()) } else { Err(bad) }
}

fn check(name: &str, p: &Palette, bad: &mut Vec<String>) {
    let mode = if p.dark { "scuro" } else { "chiaro" };
    let mut min = |what: String, got: f32, need: f32| {
        if got < need {
            bad.push(format!("{name} {mode}: {what} {got:.2}:1, minimo {need}"));
        }
    };
    let levels = [("bg", p.bg), ("surface", p.surface), ("raised", p.raised), ("float", p.float), ("hover", p.hover)];
    for (l, s) in levels {
        for (n, c, need) in [("fg", p.fg, 4.5), ("fg2", p.fg2, 4.5), ("fg3", p.fg3, 3.0)] {
            min(format!("{n} su {l}"), contrast(c, s), need);
        }
        for (n, c) in [("ok", p.ok), ("warn", p.warn), ("err", p.err), ("info", p.info), ("accent", p.accent)] {
            min(format!("stato {n} su {l}"), contrast(c, s), 3.0);
        }
    }
    for (n, c, on) in [("primario", p.primary, p.on_primary), ("accento", p.accent, p.on_accent)] {
        min(format!("testo sul {n}"), contrast(on, c), 4.5);
        min(format!("testo sul {n} in hover"), contrast(on, p.hover_of(c, p.surface)), 4.0);
        min(format!("testo sul {n} premuto"), contrast(on, p.press_of(c, p.surface)), 4.0);
    }
    for (fondo, fg, n) in [(p.disabled_of(p.primary, p.surface), p.on_primary, "primario"), (p.disabled_of(p.raised, p.surface), p.fg, "secondario")] {
        min(format!("testo disabilitato {n}"), contrast(p.disabled_text(fg, fondo), fondo), 3.0);
    }
}
