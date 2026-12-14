//! Scelta della pagina da `KOSMOS_PAGE` (galleria): indice, titolo o slug; senza dipendenze, così la prova la include con `#[path]`.

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Indice della pagina chiesta; vuoto = la prima. Un valore che non corrisponde a nulla è un errore che elenca i nomi validi.
pub fn resolve(titles: &[&str], want: &str) -> Result<usize, String> {
    let want = want.trim();
    if want.is_empty() {
        return Ok(0);
    }
    if let Ok(i) = want.parse::<usize>() {
        return if i < titles.len() { Ok(i) } else { Err(format!("indice {i} fuori dalle {} pagine; validi: {}", titles.len(), titles.join(", "))) };
    }
    let w = slug(want);
    titles.iter().position(|t| slug(t) == w).ok_or_else(|| format!("nessuna pagina «{want}»; validi: {}", titles.join(", ")))
}
