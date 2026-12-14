//! Logica pura della tastiera a schermo: tasti con due forme (testo con cursore e `Insert` strutturato per
//! `math_edit`) e la funzione che applica un tasto a un testo semplice. Niente GPUI qui.

use std::ops::Range;

use gpui_kit::SharedString;

use crate::math_edit::{Insert, ShapeKind, Wrap};

/// Segnaposto vuoto di un template: `"(▢)/(▢)"` è una frazione con due buchi. Non finisce nel testo inserito.
pub const HOLE: char = '▢';

/// Un template di testo: il testo senza segnaposto e dove va il cursore (il primo buco, o la fine).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    pub text: SharedString,
    /// Byte dall'inizio di `text`.
    pub cursor: usize,
}

impl Template {
    pub fn parse(src: &str) -> Self {
        let mut text = String::with_capacity(src.len());
        let mut cursor = None;
        for c in src.chars() {
            if c == HOLE {
                cursor.get_or_insert(text.len());
            } else {
                text.push(c);
            }
        }
        let cursor = cursor.unwrap_or(text.len());
        Self { text: text.into(), cursor }
    }
}

/// Cosa succede premendo un tasto. È anche l'evento che la tastiera emette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// `text`/`cursor` per un campo di testo; `structured` per l'editor `math_edit`.
    Insert { text: SharedString, cursor: usize, structured: Insert },
    /// Passa al buco seguente.
    NextField,
    Backspace,
    Left,
    Right,
    Close,
    Submit,
}

/// Aspetto del tasto: il significato (variabile, operatore, struttura) cambia il carattere, non il colore di stato.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyKind {
    #[default]
    Symbol,
    /// Corsivo (x, y, t).
    Variable,
    Operator,
    /// Template con buchi: i `▢` dell'etichetta si disegnano come caselle tratteggiate.
    Template,
    /// Mono, allineato a sinistra (comandi a firma lunga).
    Code,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub label: SharedString,
    pub tooltip: Option<SharedString>,
    pub kind: KeyKind,
    pub action: KeyAction,
    pub enabled: bool,
}

impl Key {
    /// Tasto di solo testo: `src` può avere buchi (`"sqrt(▢)"`, `"(▢)/(▢)"`); la forma strutturata è `Insert::Text`.
    pub fn text(label: impl Into<SharedString>, src: &str) -> Self {
        let t = Template::parse(src);
        let plain: String = src.chars().filter(|c| *c != HOLE).collect();
        let kind = if src.contains(HOLE) { KeyKind::Template } else { KeyKind::Symbol };
        Self::new(label, kind, KeyAction::Insert { text: t.text, cursor: t.cursor, structured: Insert::Text(plain.into()) })
    }

    /// Tasto con le due forme esplicite: testo da `src` e sagoma strutturata di `math_edit`.
    pub fn shape(label: impl Into<SharedString>, src: &str, kind: ShapeKind, wrap: Wrap) -> Self {
        let t = Template::parse(src);
        Self::new(label, KeyKind::Template, KeyAction::Insert { text: t.text, cursor: t.cursor, structured: Insert::Shape { kind, wrap } })
    }

    pub fn new(label: impl Into<SharedString>, kind: KeyKind, action: KeyAction) -> Self {
        Self { label: label.into(), tooltip: None, kind, action, enabled: true }
    }

    pub fn kind(mut self, kind: KeyKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }

    /// Tasto non accettato dal profilo del campo (es. il parser del motore): resta visibile, spento, col motivo nel tooltip.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Una scheda: etichetta, colonne della griglia e tasti in ordine di lettura.
#[derive(Clone, Debug)]
pub struct KeyTab {
    pub label: SharedString,
    pub columns: usize,
    pub keys: Vec<Key>,
}

impl KeyTab {
    pub fn new(label: impl Into<SharedString>, columns: usize, keys: impl IntoIterator<Item = Key>) -> Self {
        Self { label: label.into(), columns: columns.max(1), keys: keys.into_iter().collect() }
    }
}

/// Testo e cursore dopo un tasto.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub text: String,
    pub cursor: usize,
}

/// Il buco seguente dopo `from`: la prima coppia vuota `()` `[]` `{}` strettamente a destra, altrimenti la fine.
/// Offset in byte; le parentesi sono ASCII, quindi ogni posizione trovata è un confine di carattere.
pub fn next_hole(text: &str, from: usize) -> usize {
    let b = text.as_bytes();
    (from.saturating_add(1)..b.len())
        .find(|&i| matches!((b[i - 1], b[i]), (b'(', b')') | (b'[', b']') | (b'{', b'}')))
        .unwrap_or(b.len())
}

fn prev_boundary(text: &str, at: usize) -> usize {
    text[..at].char_indices().next_back().map_or(0, |(i, _)| i)
}

fn next_boundary(text: &str, at: usize) -> usize {
    text[at..].chars().next().map_or(text.len(), |c| at + c.len_utf8())
}

/// Applica `action` a un testo con selezione `sel` (byte; vuota = cursore). `None` per i tasti che non toccano il
/// testo (`Close`, `Submit`): li gestisce l'app.
pub fn apply_key(text: &str, sel: Range<usize>, action: &KeyAction) -> Option<TextEdit> {
    let (lo, hi) = (sel.start.min(sel.end).min(text.len()), sel.start.max(sel.end).min(text.len()));
    let edit = |s: String, cursor| Some(TextEdit { text: s, cursor });
    match action {
        KeyAction::Insert { text: ins, cursor, .. } => edit(format!("{}{}{}", &text[..lo], ins, &text[hi..]), lo + (*cursor).min(ins.len())),
        KeyAction::Backspace if lo != hi => edit(format!("{}{}", &text[..lo], &text[hi..]), lo),
        KeyAction::Backspace => {
            let at = prev_boundary(text, lo);
            edit(format!("{}{}", &text[..at], &text[lo..]), at)
        }
        KeyAction::Left => edit(text.to_string(), if lo != hi { lo } else { prev_boundary(text, lo) }),
        KeyAction::Right => edit(text.to_string(), if lo != hi { hi } else { next_boundary(text, hi) }),
        KeyAction::NextField => edit(text.to_string(), next_hole(text, hi)),
        KeyAction::Close | KeyAction::Submit => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str, sel: Range<usize>, a: &KeyAction) -> (String, usize) {
        let e = apply_key(text, sel, a).expect("tasto di testo");
        (e.text, e.cursor)
    }

    fn key(label: &str, src: &str) -> KeyAction {
        Key::text(label, src).action
    }

    #[test]
    fn template_puts_cursor_in_first_hole() {
        assert_eq!(Template::parse("sqrt(▢)"), Template { text: "sqrt()".into(), cursor: 5 });
        assert_eq!(Template::parse("(▢)/(▢)").cursor, 1);
        assert_eq!(Template::parse("π").cursor, "π".len());
    }

    #[test]
    fn key_carries_both_forms() {
        let k = Key::text("√", "sqrt(▢)");
        assert_eq!(k.kind, KeyKind::Template);
        assert_eq!(k.action, KeyAction::Insert { text: "sqrt()".into(), cursor: 5, structured: Insert::Text("sqrt()".into()) });
        let s = Key::shape("a/b", "(▢)/(▢)", ShapeKind::Frac, Wrap::LeftTerm);
        match s.action {
            KeyAction::Insert { text, cursor, structured } => {
                assert_eq!((text.as_ref(), cursor), ("()/()", 1));
                assert_eq!(structured, Insert::Shape { kind: ShapeKind::Frac, wrap: Wrap::LeftTerm });
            }
            other => panic!("atteso Insert, trovato {other:?}"),
        }
    }

    #[test]
    fn insert_replaces_selection_and_places_cursor() {
        assert_eq!(run("2+x", 2..2, &key("√", "sqrt(▢)")), ("2+sqrt()x".into(), 7));
        assert_eq!(run("2+x", 2..3, &key("y", "y")), ("2+y".into(), 3));
        assert_eq!(run("", 0..0, &key("f", "(▢)/(▢)")), ("()/()".into(), 1));
    }

    #[test]
    fn next_field_jumps_to_following_hole_then_end() {
        let (t, c) = run("", 0..0, &key("f", "(▢)/(▢)"));
        assert_eq!(c, 1);
        let (t, c) = run(&t, c..c, &KeyAction::NextField);
        assert_eq!((t.as_str(), c), ("()/()", 4));
        let (t, c) = run(&t, c..c, &KeyAction::NextField);
        assert_eq!((t.as_str(), c), ("()/()", 5));
        assert_eq!(next_hole("ab", 0), 2);
    }

    #[test]
    fn multibyte_text_moves_by_characters() {
        let t = "π²√x";
        let end = t.len();
        let (_, c) = run(t, end..end, &KeyAction::Left);
        assert_eq!(c, end - 1);
        let (_, c) = run(t, 0..0, &KeyAction::Right);
        assert_eq!(c, "π".len());
        let (s, c) = run(t, "π²√".len().."π²√".len(), &KeyAction::Backspace);
        assert_eq!((s.as_str(), c), ("π²x", "π²".len()));
        assert_eq!(run("π", 0..0, &KeyAction::Backspace), ("π".into(), 0));
        assert_eq!(run("π", 2..2, &KeyAction::Right), ("π".into(), 2));
        let (s, c) = run("a∑b", 1..4, &key("π", "π"));
        assert_eq!((s.as_str(), c), ("aπb", 3));
        // buco dopo caratteri multibyte
        assert_eq!(next_hole("π()", 0), "π(".len());
    }

    #[test]
    fn selection_collapses_on_arrows_and_backspace_deletes_it() {
        assert_eq!(run("abcd", 1..3, &KeyAction::Left).1, 1);
        assert_eq!(run("abcd", 1..3, &KeyAction::Right).1, 3);
        assert_eq!(run("abcd", 1..3, &KeyAction::Backspace), ("ad".into(), 1));
    }

    #[test]
    fn close_and_submit_do_not_touch_text() {
        assert_eq!(apply_key("x", 0..0, &KeyAction::Close), None);
        assert_eq!(apply_key("x", 0..0, &KeyAction::Submit), None);
    }
}
