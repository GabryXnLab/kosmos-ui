//! `kosmos::guard` (C4): le regole di stile di Kosmos come test che un'app lancia sulle sue viste. Solo `std`.
//!
//! ```ignore
//! #[test]
//! fn kosmos_guard() {
//!     kosmos::guard::Guard::new(env!("CARGO_MANIFEST_DIR"))
//!         .views(["src/app", "src/screens"])
//!         .ratchet("tests/kosmos_guard.toml")
//!         .check();
//! }
//! ```
//!
//! Regole (`colore`, `raggio`, `durata`, `spaziatura`, `catena`, `renderer`, `tocco`, vedi [`RULES`]): ognuna conta le occorrenze
//! per file e il messaggio dice cosa usare. Il **cricchetto** è un file nell'app con il conteggio per file e per regola:
//! un conteggio che sale fa fallire il test; uno che scende senza che il file sia aggiornato anche (il messaggio dà il
//! comando: `KOSMOS_GUARD_AGGIORNA=1 cargo test kosmos_guard`, che scrive solo verso il basso). Un file che non è nel
//! cricchetto parte da zero su tutto, con una tolleranza di 1 catena ogni 100 righe di codice. Le eccezioni (canvas,
//! paint a mano) stanno nel file del cricchetto con il motivo; niente `#[allow]` nel sorgente. Unica eccezione di riga:
//! `// tocco: <motivo>` per la regola `tocco`, che elenca file:riga e dice cosa non vede ([`touch_lines`]).

mod contrast;
mod ratchet;
mod rules;
mod spacing;
mod touch;

use std::fs;
use std::path::{Path, PathBuf};

pub use contrast::theme_contrast;
pub use ratchet::Ratchet;
use rules::code_lines;
pub use rules::{RULES, Rule, count, style_literal};
pub use spacing::spacing_counts;
pub use touch::{TOUCH_COMPONENTS, touch_lines};

const UPDATE_VAR: &str = "KOSMOS_GUARD_AGGIORNA";
const UPDATE_CMD: &str = "KOSMOS_GUARD_AGGIORNA=1 cargo test kosmos_guard";

pub struct Guard {
    root: PathBuf,
    views: Vec<String>,
    ratchet: Option<String>,
    update: Option<bool>,
}

impl Guard {
    /// `root`: la radice del pacchetto dell'app (`env!("CARGO_MANIFEST_DIR")`).
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Guard { root: root.into(), views: Vec::new(), ratchet: None, update: None }
    }

    /// Cartelle di viste (relative alla radice), `.rs` di test esclusi.
    pub fn views<I, S>(mut self, dirs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.views = dirs.into_iter().map(Into::into).collect();
        self
    }

    /// File del cricchetto (relativo alla radice); se manca è vuoto.
    pub fn ratchet(mut self, path: impl Into<String>) -> Self {
        self.ratchet = Some(path.into());
        self
    }

    /// Forza la modalità di aggiornamento invece di leggere `KOSMOS_GUARD_AGGIORNA`.
    pub fn update(mut self, on: bool) -> Self {
        self.update = Some(on);
        self
    }

    /// Per il test dell'app: va in panico con l'elenco delle violazioni.
    pub fn check(&self) {
        if let Err(v) = self.run() {
            panic!("kosmos::guard: {} violazioni\n{}", v.len(), v.join("\n"));
        }
    }

    /// Le violazioni, una per riga; in modalità di aggiornamento scrive il cricchetto con i conteggi scesi.
    pub fn run(&self) -> Result<(), Vec<String>> {
        let update = self.update.unwrap_or_else(|| std::env::var(UPDATE_VAR).is_ok_and(|v| v == "1"));
        let ratchet_path = self.ratchet.as_ref().map(|p| self.root.join(p));
        let old = match ratchet_path.as_ref().filter(|p| p.exists()) {
            Some(p) => Ratchet::parse(&fs::read_to_string(p).map_err(|e| vec![format!("{}: {e}", p.display())])?)
                .map_err(|e| vec![format!("{}: {e}", self.ratchet.as_deref().unwrap_or_default())])?,
            None => Ratchet::default(),
        };
        let mut new = Ratchet { files: Default::default(), exceptions: old.exceptions.clone() };
        let mut errors = Vec::new();
        for (path, (_, why)) in &old.exceptions {
            if why.trim().is_empty() {
                errors.push(format!("{path}: eccezione senza motivo"));
            }
        }
        let mut files = Vec::new();
        for d in &self.views {
            if let Err(e) = walk(&self.root.join(d), &mut files) {
                errors.push(format!("{d}: {e}"));
            }
        }
        files.sort();
        let mut seen = Vec::new();
        for f in files {
            let rel = f.strip_prefix(&self.root).unwrap_or(&f).to_string_lossy().replace('\\', "/");
            if is_test_file(&rel) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&f) else { continue };
            let lines = code_lines(&text);
            let listed = old.files.get(&rel);
            let exempt = old.exceptions.get(&rel).map(|e| &e.0);
            let mut kept = std::collections::BTreeMap::new();
            for r in RULES.iter().filter(|r| !exempt.is_some_and(|e| e.iter().any(|x| x == r.id))) {
                let got = (r.count)(&lines);
                let allowed = match listed {
                    Some(l) => l.get(r.id).copied().unwrap_or(0),
                    None if r.id == "catena" => lines.len() as u32 / 100,
                    None => 0,
                };
                if got > allowed {
                    let mut at = String::new();
                    if r.id == "tocco" {
                        at = touch_lines(&text).iter().map(|n| format!("\n  {rel}:{n}")).collect();
                    }
                    errors.push(format!("{rel}: {} sale a {got} (cricchetto {allowed}): {}{at}", r.id, r.message));
                } else if got < allowed && listed.is_some() && !update {
                    errors.push(format!("{rel}: {} scende a {got} (cricchetto {allowed}): aggiorna il cricchetto con `{UPDATE_CMD}`", r.id));
                }
                let keep = if listed.is_some() { got.min(allowed) } else { 0 };
                if keep > 0 {
                    kept.insert(r.id.to_string(), keep);
                }
            }
            if !kept.is_empty() {
                new.files.insert(rel.clone(), kept);
            }
            seen.push(rel);
        }
        for path in old.files.keys().chain(old.exceptions.keys()) {
            if !seen.contains(path) && !update {
                errors.push(format!("{path}: nel cricchetto ma non esiste più o non è in una cartella di viste: aggiorna con `{UPDATE_CMD}`"));
            }
        }
        new.exceptions.retain(|path, _| seen.contains(path));
        if update
            && let Some(p) = ratchet_path.filter(|_| new != old)
            && let Err(e) = fs::write(&p, new.render())
        {
            errors.push(format!("{}: {e}", p.display()));
        }
        if errors.is_empty() { Ok(()) } else { Err(errors) }
    }
}

fn is_test_file(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or_default();
    name.ends_with("_tests.rs") || name == "tests.rs" || name.starts_with("tests_") || format!("/{rel}").contains("/tests/")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            walk(&p, out)?;
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    Ok(())
}
