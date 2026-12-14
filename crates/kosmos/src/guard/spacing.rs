//! Conteggio della spaziatura fuori scala: `px(N)`, utility numeriche (`.gap_2()`) e `.gap(px(..))`. Una definizione sola:
//! la regola `spaziatura` delle app e il cricchetto `spacing_ratchet` di Kosmos contano con queste funzioni.

/// Metodi di spaziatura di GPUI: `.gap_2()` (utility numerica) e `.gap(px(8.))` sono spaziature libere.
const SPACING_METHODS: [&str; 17] = ["gap", "gap_x", "gap_y", "p", "px", "py", "pt", "pb", "pl", "pr", "m", "mx", "my", "mt", "mb", "ml", "mr"];

/// Lunghezza di un `px(<numero>)` letterale che comincia a `i`, se c'è (come `\bpx\(-?[0-9.]+\)` di `scripts/kpi.py`).
fn px_literal_at(line: &str, i: usize) -> Option<usize> {
    let b = line.as_bytes();
    if !line[i..].starts_with("px(") || (i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) {
        return None;
    }
    let mut j = i + 3;
    if b.get(j) == Some(&b'-') {
        j += 1;
    }
    let start = j;
    while b.get(j).is_some_and(|c| c.is_ascii_digit() || *c == b'.') {
        j += 1;
    }
    (j > start && b.get(j) == Some(&b')')).then_some(j + 1 - i)
}

/// `.metodo_<cifra>` o `.metodo(` subito prima di `i`.
fn spacing_utility_at(line: &str, i: usize) -> bool {
    line[i..].starts_with('.')
        && SPACING_METHODS.iter().any(|m| {
            let rest = &line[i + 1..];
            rest.starts_with(m) && rest[m.len()..].starts_with('_') && rest.as_bytes().get(m.len() + 1).is_some_and(u8::is_ascii_digit)
        })
}

/// `px(` non letterale (costante o variabile) che comincia a `i`.
fn px_call_at(line: &str, i: usize) -> bool {
    line[i..].starts_with("px(") && (i == 0 || !(line.as_bytes()[i - 1].is_ascii_alphanumeric() || line.as_bytes()[i - 1] == b'_'))
}

fn spacing_call_before(line: &str, i: usize) -> bool {
    SPACING_METHODS.iter().any(|m| line[..i].ends_with(&format!(".{m}(")))
}

/// Resto della riga dopo `const NOME: ` se la riga dichiara una costante con nome maiuscolo (`pub`, `pub(crate)` ammessi),
/// come `^\s*(?:pub(?:\([a-z]+\))? )?const [A-Z][A-Z0-9_]*: ` di `scripts/kpi.py`.
fn const_decl(line: &str) -> Option<&str> {
    let mut t = line.trim_start();
    if let Some(r) = t.strip_prefix("pub") {
        t = match r.strip_prefix('(') {
            Some(r) => {
                let (vis, rest) = r.split_once(')')?;
                if vis.is_empty() || !vis.bytes().all(|c| c.is_ascii_lowercase()) {
                    return None;
                }
                rest.strip_prefix(' ')?
            }
            None => r.strip_prefix(' ')?,
        };
    }
    let (name, rest) = t.strip_prefix("const ")?.split_once(": ")?;
    let mut b = name.bytes();
    (b.next().is_some_and(|c| c.is_ascii_uppercase()) && b.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')).then_some(rest)
}

/// `const NOME: f32` o `const NOME: Pixels`: la terza colonna del cricchetto (una costante non è la scala del tema).
fn named_const(line: &str) -> bool {
    const_decl(line).is_some_and(|r| {
        ["f32", "Pixels"].iter().any(|t| r.strip_prefix(t).is_some_and(|after| !after.starts_with(|c: char| c.is_alphanumeric() || c == '_')))
    })
}

/// `const NOME_W: Pixels = px(N.);` con N > 48: larghezza di layout nominata (PIANO-SCALA §1.3), non si conta fra le misure.
fn layout_const(line: &str) -> bool {
    let Some(r) = const_decl(line).and_then(|r| r.strip_prefix("Pixels = px(")) else { return false };
    let digits = r.bytes().take_while(u8::is_ascii_digit).count();
    let rest = &r[digits..];
    digits > 0 && rest.strip_prefix('.').unwrap_or(rest).starts_with(");") && r[..digits].parse::<u32>().is_ok_and(|n| n > 48)
}

/// (spaziature libere, altre misure `px(N)`, costanti `f32`/`Pixels` nominate) di un sorgente, modulo di test e commenti
/// `//` esclusi (come `kpi.py`).
pub fn spacing_counts(text: &str) -> (u32, u32, u32) {
    counts_in(&super::rules::code_lines(text))
}

/// Come [`spacing_counts`] su righe di codice già filtrate.
pub fn counts_in(lines: &[&str]) -> (u32, u32, u32) {
    let (mut free, mut measures, mut consts) = (0, 0, 0);
    for line in lines {
        consts += u32::from(named_const(line));
        if layout_const(line) {
            continue;
        }
        for (i, _) in line.char_indices() {
            if spacing_utility_at(line, i) {
                free += 1;
            } else if px_literal_at(line, i).is_some() {
                if spacing_call_before(line, i) { free += 1 } else { measures += 1 }
            } else if px_call_at(line, i) && spacing_call_before(line, i) {
                free += 1; // `.gap(px(COSTANTE))`, `.pt(px(variabile))`: come un letterale, fuori dalla scala del tema
            }
        }
    }
    (free, measures, consts)
}
