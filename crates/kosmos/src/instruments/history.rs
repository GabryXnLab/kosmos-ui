//! Storico dei comandi con navigazione a frecce, senza GPUI: si prova da solo.

/// Righe inviate, più recente in coda; il cursore `None` sta sulla bozza in corso.
#[derive(Debug, Default)]
pub struct History {
    entries: Vec<String>,
    cursor: Option<usize>,
    draft: String,
    cap: usize,
}

impl History {
    pub fn new(cap: usize) -> Self {
        Self { cap: cap.max(1), ..Self::default() }
    }

    /// Registra una riga inviata: le vuote e la ripetizione della precedente non contano. Riporta il cursore alla bozza.
    pub fn push(&mut self, line: &str) {
        self.cursor = None;
        self.draft.clear();
        if line.trim().is_empty() || self.entries.last().is_some_and(|l| l == line) {
            return;
        }
        if self.entries.len() == self.cap {
            self.entries.remove(0);
        }
        self.entries.push(line.to_string());
    }

    /// Freccia su: la riga precedente (la prima volta salva `current` come bozza). Al bordo resta sulla più vecchia.
    pub fn older(&mut self, current: &str) -> Option<&str> {
        if self.entries.is_empty() {
            return None;
        }
        let i = match self.cursor {
            None => {
                self.draft = current.to_string();
                self.entries.len() - 1
            }
            Some(i) => i.saturating_sub(1),
        };
        self.cursor = Some(i);
        Some(&self.entries[i])
    }

    /// Freccia giù: la riga successiva; oltre l'ultima torna la bozza. Sulla bozza non fa nulla.
    pub fn newer(&mut self) -> Option<&str> {
        let i = self.cursor?;
        if i + 1 < self.entries.len() {
            self.cursor = Some(i + 1);
            Some(&self.entries[i + 1])
        } else {
            self.cursor = None;
            Some(&self.draft)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> History {
        let mut h = History::new(10);
        for l in ["a", "b", "c"] {
            h.push(l);
        }
        h
    }

    #[test]
    fn consecutive_duplicates_and_blanks_are_skipped() {
        let mut h = History::new(10);
        h.push("x");
        h.push("x");
        h.push("  ");
        h.push("y");
        h.push("x");
        assert_eq!(h.entries, ["x", "y", "x"]);
    }

    #[test]
    fn prev_walks_back_and_stops_at_oldest() {
        let mut h = filled();
        assert_eq!(h.older(""), Some("c"));
        assert_eq!(h.older(""), Some("b"));
        assert_eq!(h.older(""), Some("a"));
        assert_eq!(h.older(""), Some("a"));
    }

    #[test]
    fn next_past_last_restores_draft() {
        let mut h = filled();
        assert_eq!(h.older("bozza"), Some("c"));
        assert_eq!(h.older("ignorata"), Some("b"));
        assert_eq!(h.newer(), Some("c"));
        assert_eq!(h.newer(), Some("bozza"));
        assert_eq!(h.newer(), None);
    }

    #[test]
    fn empty_history_navigates_nowhere() {
        let mut h = History::new(3);
        assert_eq!(h.older("x"), None);
        assert_eq!(h.newer(), None);
    }

    #[test]
    fn push_resets_cursor_and_cap_drops_oldest() {
        let mut h = History::new(2);
        for l in ["a", "b", "c"] {
            h.push(l);
        }
        assert_eq!(h.older(""), Some("c"));
        h.push("d");
        assert_eq!(h.older(""), Some("d"));
        assert_eq!(h.older(""), Some("c"));
        assert_eq!(h.older(""), Some("c"));
    }
}
