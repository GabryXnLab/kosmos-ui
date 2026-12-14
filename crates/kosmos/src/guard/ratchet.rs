//! Il file del cricchetto (`tests/kosmos_guard.toml` nell'app): conteggio per file e per regola, più le eccezioni con
//! il motivo. Sottoinsieme di TOML letto a mano (solo `std`):
//!
//! ```toml
//! [file."src/screens/home.rs"]
//! catena = 12
//! spaziatura = 3
//!
//! [eccezione."src/screens/canvas.rs"]
//! regole = "colore raggio"
//! motivo = "paint a mano"
//! ```

use std::collections::BTreeMap;

use super::rules::rule;

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Ratchet {
    /// file → regola → conteggio ammesso
    pub files: BTreeMap<String, BTreeMap<String, u32>>,
    /// file → (regole esentate, motivo)
    pub exceptions: BTreeMap<String, (Vec<String>, String)>,
}

impl Ratchet {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut r = Ratchet::default();
        let mut section: Option<(bool, String)> = None; // (è un file, percorso)
        for (n, raw) in text.lines().enumerate() {
            let line = raw.trim();
            let at = |m: &str| format!("riga {}: {m}", n + 1);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                let (kind, path) = h.split_once('.').ok_or_else(|| at("intestazione attesa `[file.\"percorso\"]`"))?;
                let path = path.trim_matches('"').to_string();
                match kind {
                    "file" => drop(r.files.entry(path.clone()).or_default()),
                    "eccezione" => drop(r.exceptions.entry(path.clone()).or_default()),
                    _ => return Err(at("sezione sconosciuta (`file` o `eccezione`)")),
                }
                section = Some((kind == "file", path));
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(|| at("`chiave = valore` attesa"))?;
            let (key, value) = (key.trim(), value.trim());
            let (is_file, path) = section.clone().ok_or_else(|| at("valore fuori da una sezione"))?;
            if is_file {
                if rule(key).is_none() {
                    return Err(at(&format!("regola sconosciuta `{key}`")));
                }
                let n = value.parse().map_err(|_| at("conteggio non numerico"))?;
                r.files.entry(path).or_default().insert(key.to_string(), n);
            } else {
                let value = value.trim_matches('"').to_string();
                let e = r.exceptions.entry(path).or_default();
                match key {
                    "regole" => {
                        e.0 = value.split_whitespace().map(String::from).collect();
                        if let Some(bad) = e.0.iter().find(|x| rule(x).is_none()) {
                            return Err(at(&format!("regola sconosciuta `{bad}`")));
                        }
                    }
                    "motivo" => e.1 = value,
                    _ => return Err(at("in `eccezione` ci sono solo `regole` e `motivo`")),
                }
            }
        }
        Ok(r)
    }

    pub fn render(&self) -> String {
        let mut s = String::from("# Cricchetto di kosmos::guard: i conteggi possono solo scendere. Aggiornalo con\n# `KOSMOS_GUARD_AGGIORNA=1 cargo test kosmos_guard` (scrive solo verso il basso).\n");
        for (path, counts) in self.files.iter().filter(|(_, c)| !c.is_empty()) {
            s += &format!("\n[file.\"{path}\"]\n");
            for (rule, n) in counts {
                s += &format!("{rule} = {n}\n");
            }
        }
        for (path, (rules, why)) in &self.exceptions {
            s += &format!("\n[eccezione.\"{path}\"]\nregole = \"{}\"\nmotivo = \"{why}\"\n", rules.join(" "));
        }
        s
    }
}
