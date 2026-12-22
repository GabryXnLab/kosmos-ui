//! Clic, hover, cursore, ordine di tabulazione e ruolo vivono solo nel nucleo `components/interact/` (CONTRATTI §C3):
//! fuori, ogni file ha al più i siti dell'elenco a cricchetto, che scende fino alle eccezioni motivate.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "interact_guard/ratchet.rs"]
mod ratchet;

const PATTERNS: [&str; 9] =
    [".on_click(", ".hover(", ".cursor_pointer(", "tab_index", ".role(", "aria_", ".on_mouse_down(", ".on_mouse_up(", ".on_key_down("];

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

/// Nomi dei `pub struct`/`pub trait` definiti in `src/`: i soli destinatari ammessi da `// componente: <Tipo>`.
fn kosmos_types(files: &[PathBuf]) -> HashSet<String> {
    let mut out = HashSet::new();
    for f in files {
        for l in fs::read_to_string(f).expect("sorgente leggibile").lines() {
            let l = l.trim_start().strip_prefix("pub ").unwrap_or("");
            if let Some(r) = l.strip_prefix("struct ").or_else(|| l.strip_prefix("trait ")) {
                out.insert(r.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect());
            }
        }
    }
    out
}

/// Il tipo dichiarato da `// componente: <Tipo>` se la riga lo porta, è un tipo di Kosmos e il file lo nomina.
fn declared_component<'a>(line: &'a str, text: &str, types: &HashSet<String>) -> Option<&'a str> {
    let rest = line.split("// componente").nth(1)?.trim_start_matches(':').trim_start();
    let t = rest.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().filter(|t| !t.is_empty())?;
    (types.contains(t) && text.matches(t).count() > 1).then_some(t)
}

/// Siti per schema nelle righe che non sono commenti. Una riga che finisce con `// componente: <Tipo>` chiama il metodo di
/// un componente Kosmos (`Button::on_click`, `IconButton::on_click`…): il clic lo gestisce già il nucleo dentro il
/// componente, non è un sito da portare (P-04c). `<Tipo>` deve essere un tipo pub di Kosmos (`kosmos_types`) che il file
/// nomina oltre che nel commento: un commento senza tipo, o con un tipo altrui (`PopupMenuItem`), non esenta.
fn counts(text: &str, types: &HashSet<String>) -> [u32; 9] {
    let mut n = [0; 9];
    for line in text.lines().filter(|l| !l.trim_start().starts_with("//") && declared_component(l, text, types).is_none()) {
        for (i, p) in PATTERNS.iter().enumerate() {
            n[i] += line.matches(p).count() as u32;
        }
    }
    n
}

fn types_of_test() -> HashSet<String> {
    ["Button"].map(String::from).into()
}

#[test]
fn counter_skips_comments() {
    let t = types_of_test();
    assert_eq!(counts("d.on_click(f).hover(g)\n// .cursor_pointer()\nb.tab_index(0).aria_label(x)", &t), [1, 1, 0, 1, 0, 1, 0, 0, 0]);
    assert_eq!(counts("Button::new(a, b).on_click(f) // componente: Button\nd.on_click(f)", &t), [1, 0, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn counter_sees_pointer_and_key_handlers() {
    let t = types_of_test();
    assert_eq!(counts("d.on_mouse_down(L, f).on_mouse_up(L, g).on_key_down(h).on_mouse_down_out(i)", &t), [0, 0, 0, 0, 0, 0, 1, 1, 1]);
}

#[test]
fn component_exemption_needs_a_kosmos_type() {
    let t = types_of_test();
    let click = [1, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(counts("d.on_click(f) // componente", &t), click, "senza tipo");
    assert_eq!(counts("d.on_click(f) // componente: PopupMenuItem", &t), click, "tipo non di Kosmos");
    assert_eq!(counts("d.on_click(f) // componente: Button", &t), click, "tipo non nominato nel file");
    assert_eq!(counts("Button::new(a).on_click(f) // componente: Button", &t), [0; 9]);
}

#[test]
fn interaction_ratchet() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let types = kosmos_types(&files);
    let mut seen = Vec::new();
    let mut wrong = Vec::new();
    for f in files {
        let rel = f.strip_prefix(&src).expect("sotto src").to_string_lossy().replace('\\', "/");
        let name = rel.rsplit('/').next().unwrap_or_default();
        if rel.starts_with("components/interact/") || name == "tests.rs" || name.ends_with("_tests.rs") || rel.contains("/tests/") {
            continue;
        }
        let n = counts(&fs::read_to_string(&f).expect("sorgente leggibile"), &types);
        let got: u32 = n.iter().sum();
        let want = ratchet::RATCHET.iter().find(|(a, _)| *a == rel).map_or(0, |(_, w)| *w);
        if got != want {
            let detail: Vec<String> = PATTERNS.iter().zip(n).filter(|(_, c)| *c > 0).map(|(p, c)| format!("`{p}` {c}")).collect();
            wrong.push(format!("{rel}: {got} (elenco {want}): {}", detail.join(", ")));
        }
        seen.push(rel);
    }
    for (a, _) in ratchet::RATCHET {
        if !seen.iter().any(|s| s == a) {
            wrong.push(format!("{a}: nell'elenco ma non esiste più"));
        }
    }
    assert!(
        wrong.is_empty(),
        "interazione fuori dal nucleo (`components/interact`, `Control`); se hai portato un file sul nucleo, abbassa la sua riga in tests/it/interact_guard/ratchet.rs:\n{}",
        wrong.join("\n")
    );
}
