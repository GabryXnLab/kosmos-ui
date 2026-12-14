//! Navigazione da tastiera sulle righe visibili: puro.

use super::Row;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
}

/// Riga dopo il passo (senza riga corrente: Giù e Fine partono dall'alto/basso, Su dal basso). `None` se non ci sono righe.
pub fn step(len: usize, cur: Option<usize>, s: Step, page: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    let page = page.max(1);
    Some(match (s, cur) {
        (Step::Home, _) => 0,
        (Step::End, _) => last,
        (Step::Down, None) | (Step::PageDown, None) => 0,
        (Step::Up, None) | (Step::PageUp, None) => last,
        (Step::Down, Some(c)) => (c + 1).min(last),
        (Step::Up, Some(c)) => c.saturating_sub(1),
        (Step::PageDown, Some(c)) => (c + page).min(last),
        (Step::PageUp, Some(c)) => c.saturating_sub(page),
    })
}

/// Riga del genitore: la prima sopra con profondità minore.
pub fn parent_row(rows: &[Row], at: usize) -> Option<usize> {
    let d = rows.get(at)?.depth;
    rows[..at].iter().rposition(|r| r.depth < d)
}

/// Prima riga figlia (la successiva, se più profonda).
pub fn first_child(rows: &[Row], at: usize) -> Option<usize> {
    let (r, n) = (rows.get(at)?, rows.get(at + 1)?);
    (n.depth > r.depth).then_some(at + 1)
}

/// Tipo-per-cercare: prima riga dopo `from` (con giro) la cui etichetta comincia per `prefix`, senza distinguere
/// maiuscole. Con un prefisso che la riga corrente già soddisfa resta lì (si digita «ab» su «abaco»).
pub fn find_prefix<'a>(rows: &[Row], label: impl Fn(u32) -> &'a str, from: Option<usize>, prefix: &str) -> Option<usize> {
    let n = rows.len();
    if n == 0 || prefix.is_empty() {
        return None;
    }
    let p = prefix.to_lowercase();
    let begin = match from {
        None => 0,
        Some(f) if p.chars().count() > 1 => f,
        Some(f) => f + 1,
    };
    (0..n).map(|k| (begin + k) % n).find(|&i| label(rows[i].item).to_lowercase().starts_with(&p))
}
