//! Logica pura di [`super::CellGrid`]: movimento della selezione e completamento del nome in coda al testo.

/// Tasti che muovono la selezione (non in modifica). Ritorna la nuova `(riga, colonna)`, dentro la griglia.
pub fn move_selection(sel: (usize, usize), key: &str, shift: bool, rows: usize, cols: usize) -> (usize, usize) {
    let (r, c) = sel;
    let (lr, lc) = (rows.saturating_sub(1), cols.saturating_sub(1));
    match key {
        "up" => (r.saturating_sub(1), c),
        "down" | "enter" => ((r + 1).min(lr), c),
        "left" => (r, c.saturating_sub(1)),
        "right" => (r, (c + 1).min(lc)),
        "tab" if shift => if c > 0 { (r, c - 1) } else { (r.saturating_sub(1), lc) },
        "tab" => if c < lc { (r, c + 1) } else { ((r + 1).min(lr), 0) },
        "home" => (r, 0),
        "end" => (r, lc),
        _ => (r, c),
    }
}

/// Inizio (in byte) e testo del nome che si sta scrivendo in coda: lettere, cifre, `_` e `.`, cominciando da una lettera.
pub fn trailing_word(text: &str) -> Option<(usize, &str)> {
    let start = text.char_indices().rev().take_while(|(_, ch)| ch.is_alphanumeric() || *ch == '_' || *ch == '.').last().map(|(i, _)| i)?;
    let word = &text[start..];
    word.chars().next().is_some_and(|ch| ch.is_alphabetic()).then_some((start, word))
}

/// Nomi che cominciano per la parola in coda (senza badare alle maiuscole), esclusa la parola già intera, al più `limit`.
pub fn completions<'a>(names: &'a [gpui_kit::SharedString], text: &str, limit: usize) -> Vec<&'a gpui_kit::SharedString> {
    let Some((_, word)) = trailing_word(text) else { return Vec::new() };
    let w = word.to_lowercase();
    names.iter().filter(|n| n.to_lowercase().starts_with(&w) && n.len() != word.len()).take(limit).collect()
}

/// Il testo con la parola in coda sostituita da `name`.
pub fn apply_completion(text: &str, name: &str) -> String {
    let start = trailing_word(text).map_or(text.len(), |(i, _)| i);
    format!("{}{name}", &text[..start])
}

/// Indice scelto nella lista dei suggerimenti dopo un passo (`+1`/`-1`), circolare.
pub fn step_pick(pick: usize, n: usize, delta: isize) -> usize {
    if n == 0 { 0 } else { (pick as isize + delta).rem_euclid(n as isize) as usize }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::SharedString;

    #[test]
    fn selection_stays_inside_the_grid() {
        assert_eq!(move_selection((0, 0), "up", false, 3, 3), (0, 0));
        assert_eq!(move_selection((2, 2), "down", false, 3, 3), (2, 2));
        assert_eq!(move_selection((1, 1), "right", false, 3, 3), (1, 2));
        assert_eq!(move_selection((1, 2), "tab", false, 3, 3), (2, 0), "Tab a fine riga va alla successiva");
        assert_eq!(move_selection((1, 0), "tab", true, 3, 3), (0, 2));
        assert_eq!(move_selection((0, 0), "right", false, 0, 0), (0, 0), "griglia vuota");
    }

    #[test]
    fn completion_replaces_the_word_at_the_end() {
        let names: Vec<SharedString> = ["sqrt", "sin", "SUM", "sinh"].into_iter().map(Into::into).collect();
        assert_eq!(trailing_word("=2*si"), Some((3, "si")));
        assert_eq!(trailing_word("=2*"), None);
        assert_eq!(trailing_word("12"), None, "un numero non è un nome");
        let c: Vec<&str> = completions(&names, "=2*si", 5).into_iter().map(|n| n.as_ref()).collect();
        assert_eq!(c, ["sin", "sinh"]);
        assert!(completions(&names, "=sin", 5).iter().all(|n| n.as_ref() != "sin"), "il nome intero non si ripropone");
        assert_eq!(apply_completion("=2*si", "sinh"), "=2*sinh");
        assert_eq!(step_pick(0, 3, -1), 2);
    }
}
