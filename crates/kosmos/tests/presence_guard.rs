//! Negli overlay l'ingresso e l'uscita passano da `overlays/presence.rs`: niente `with_animation` e niente
//! rimozione immediata alla chiusura (`open.then(`) altrove. Coperti tutti i file di `overlays/` e `panels/` (salvo
//! `presence.rs`) più `modules/shell.rs` e `modules/tour/view.rs`; le eccezioni sono nell'elenco, con il motivo.
use std::fs;
use std::path::{Path, PathBuf};

const EXTRA: [&str; 2] = ["modules/shell.rs", "modules/tour/view.rs"];

/// (file, occorrenze ammesse, motivo): solo ingressi, nessuna uscita da animare o non è un overlay.
const ALLOW: [(&str, usize, &str); 3] = [
    ("panels/floating.rs", 1, "ingresso del pannello fluttuante: sparisce al `Dismiss` senza uscita (da portare su Presence)"),
    ("modules/tour/view.rs", 1, "ingresso del passo del tour, già escluso con il movimento ridotto; nessuna uscita per passo"),
    ("modules/shell.rs", 1, "transizione di contenuto al cambio di sezione: non è un overlay"),
];

fn files(src: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for d in ["overlays", "panels"] {
        for e in fs::read_dir(src.join(d)).expect("cartella leggibile") {
            let p: PathBuf = e.expect("voce").path();
            if p.extension().is_some_and(|x| x == "rs") {
                out.push(format!("{d}/{}", p.file_name().expect("nome").to_string_lossy()));
            }
        }
    }
    out.extend(EXTRA.map(String::from));
    out.retain(|f| f != "overlays/presence.rs" && !f.ends_with("_tests.rs") && !f.ends_with("/tests.rs"));
    out
}

/// Righe con un'animazione diretta o una rimozione immediata, commenti esclusi.
fn offending(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with("//") && (l.contains("with_animation(") || l.contains("open.then(")))
        .map(|(n, _)| n + 1)
        .collect()
}

#[test]
fn offending_sees_both_forms() {
    assert_eq!(offending("a\nd.with_animation(id, t, f)\n// d.with_animation(\nlet x = open.then(|| y);"), [2, 4]);
}

#[test]
fn gli_overlay_animano_solo_con_presence() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut bad = Vec::new();
    for f in files(&src) {
        let hits = offending(&fs::read_to_string(src.join(&f)).expect("sorgente leggibile"));
        let want = ALLOW.iter().find(|(a, _, _)| *a == f).map_or(0, |(_, n, _)| *n);
        if hits.len() != want {
            bad.push(format!("{f}: righe {hits:?} (ammesse {want})"));
        }
    }
    assert!(bad.is_empty(), "animazione o rimozione immediata fuori da overlays/presence.rs:\n{}", bad.join("\n"));
}
