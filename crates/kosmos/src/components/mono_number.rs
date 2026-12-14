//! Numeri in mono con la punteggiatura nella UI font.
//!
//! In un font monospazio la virgola occupa una cella intera: Geist Mono dà 600/1000 a `0`, `,` e `.`, mentre Geist dà
//! 201/1000 alla virgola. Il risultato era «8 , 2». Le cifre restano nella cella fissa del mono (colonne allineate),
//! la sola virgola o il punto fra due cifre resta nel font UI del contenitore.

use gpui_kit::prelude::*;
use gpui_kit::*;

/// Spezza `text` in pezzi `(testo, punteggiatura)`: `true` per `,` e `.` fra due cifre.
pub(crate) fn runs(text: &str) -> Vec<(&str, bool)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..b.len().saturating_sub(1) {
        if matches!(b[i], b',' | b'.') && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit() {
            if i > start {
                out.push((&text[start..i], false));
            }
            out.push((&text[i..=i], true));
            start = i + 1;
        }
    }
    if start < text.len() {
        out.push((&text[start..], false));
    }
    out
}

/// Riga di pezzi: cifre e segni nel font `mono`, virgola e punto decimali nel font ereditato (la UI).
/// Il chiamante non imposta `mono` sul contenitore.
pub(crate) fn mono_number(text: &str, mono: &'static str) -> Div {
    div().flex().items_baseline().children(runs(text).into_iter().map(|(t, punct)| {
        let d = div().child(t.to_string());
        if punct { d } else { d.font_family(mono) }
    }))
}

#[cfg(test)]
mod tests {
    use super::runs;

    #[test]
    fn only_decimal_and_thousands_marks_between_digits_split() {
        assert_eq!(runs("8,2"), [("8", false), (",", true), ("2", false)]);
        assert_eq!(runs("1.284,6"), [("1", false), (".", true), ("284", false), (",", true), ("6", false)]);
        assert_eq!(runs("+1,2"), [("+1", false), (",", true), ("2", false)]);
        assert_eq!(runs("-5"), [("-5", false)]);
        assert_eq!(runs("a, b"), [("a, b", false)]);
        assert!(runs("").is_empty());
    }
}
