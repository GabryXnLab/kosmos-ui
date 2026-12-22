//! I testi per l'utente vivono solo in `src/labels.rs` (più `CalLabels`/`TourLabels`, che `Labels` contiene): un
//! componente li legge da `Labels::get(cx)`, così ogni app mette la sua lingua e il suo lessico (K-17 di ui-v2).
//!
//! Il controllo è lessicale: un letterale di stringa del codice non di test che comincia con una parola maiuscola
//! («Chiudi») o contiene due parole minuscole separate da spazio («tocca la stella») è un testo cablato.

use std::fs;
use std::path::{Path, PathBuf};

/// File che definiscono i default dei testi.
const LABEL_FILES: [&str; 4] = ["labels.rs", "modules/calendar/types.rs", "modules/tour/mod.rs", "modules/settings_schema/labels.rs"];

/// Righe che non mostrano il letterale all'utente: errori di programmazione, attributi, log, nomi di font e tasti.
const LINE_ALLOW: [&str; 12] = ["expect(", "panic!(", "unreachable!(", "assert!(", "assert_eq!(", "debug_assert", "#[", "log::", "eprintln!(", "println!(", "KeyBinding::new(", "env::var"];

/// Eccezioni singole: (file, frammento della riga, motivo).
const ALLOW: [(&str, &str, &str); 7] = [
    ("modules/three_pane_drawer.rs", "KEY_CONTEXT: &str", "contesto dei tasti di gpui-base"),
    ("components/number_input.rs", "KEY_CONTEXT", "contesto dei tasti"),
    ("math_edit/latex.rs", "=> \"", "nomi dei comandi LaTeX delle lettere greche (Gamma, Delta…), non testo visibile"),
    ("plot/svg.rs", "", "markup SVG dell'esportazione, non testo dell'interfaccia"),
    ("modules/tour/view.rs", "KosmosTour", "contesto dei tasti"),
    ("panels/popover.rs", "Popover", "contesto dei tasti"),
    ("overlays/palette.rs", "KosmosPalette", "contesto dei tasti"),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("src leggibile") {
        let p = e.expect("voce di cartella").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// I letterali `"…"` di una riga di codice (senza i commenti di fine riga).
fn literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    let mut prev = ' ';
    while let Some(c) = chars.next() {
        if c == '/' && chars.peek() == Some(&'/') {
            break;
        }
        // `'"'` è un carattere, non l'inizio di un letterale.
        if c == '"' && prev != '\'' {
            let mut s = String::new();
            while let Some(d) = chars.next() {
                match d {
                    '\\' => {
                        chars.next();
                    }
                    '"' => break,
                    _ => s.push(d),
                }
            }
            out.push(s);
        }
        prev = c;
    }
    out
}

fn word(s: &str) -> usize {
    s.chars().take_while(|c| c.is_alphabetic() && c.is_lowercase()).count()
}

/// Testo per l'utente: comincia con Maiuscola + due minuscole, o ha una parola minuscola (≥ 3 lettere) seguita da spazio e da un'altra.
fn user_text(s: &str) -> bool {
    let mut c = s.chars();
    let capitalized = c.next().is_some_and(|f| f.is_alphabetic() && f.is_uppercase()) && word(c.as_str()) >= 2;
    let sentence = s.split(' ').collect::<Vec<_>>().windows(2).any(|w| {
        let tail = w[0].chars().rev().take_while(|c| c.is_alphabetic() && c.is_lowercase()).count();
        tail >= 3 && word(w[1]) >= 2
    });
    capitalized || sentence
}

#[test]
fn literals_are_found_and_classified() {
    assert_eq!(literals(r#"a("Chiudi").b("x-y") // "commento""#), ["Chiudi", "x-y"]);
    assert!(user_text("Chiudi") && user_text("tocca la stella") && user_text("Nessun risultato per «{q}»"));
    assert!(!user_text("wb-guide-example") && !user_text("corner-down-left") && !user_text("KOSMOS_TOKENS") && !user_text("{a} · {b}") && !user_text("px"));
}

#[test]
fn no_user_text_outside_labels() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    files.sort();
    let mut bad = Vec::new();
    for f in files {
        let rel = f.strip_prefix(&src).expect("sotto src");
        let name = rel.to_string_lossy().replace('\\', "/");
        let base = name.rsplit('/').next().unwrap_or(&name);
        let test_file = name.ends_with("tests.rs") || name.ends_with("_tests.rs") || base.starts_with("tests_");
        if test_file || rel.starts_with("presets") || rel.starts_with("guard") || name == "dev_tokens.rs" || LABEL_FILES.contains(&name.as_str()) {
            continue;
        }
        let text = fs::read_to_string(&f).expect("sorgente leggibile");
        for (n, line) in text.lines().enumerate() {
            // Per convenzione il modulo dei test chiude il file.
            if line.trim_start().starts_with("#[cfg(test)]") {
                break;
            }
            let code = line.trim_start();
            if code.starts_with("//") || LINE_ALLOW.iter().any(|a| code.contains(a)) || ALLOW.iter().any(|(file, frag, _)| name == *file && line.contains(frag)) {
                continue;
            }
            for lit in literals(line).into_iter().filter(|l| user_text(l)) {
                bad.push(format!("{name}:{}: «{lit}»", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{} testi cablati fuori da labels.rs (leggili da `Labels::get(cx)`):\n{}", bad.len(), bad.join("\n"));
}
