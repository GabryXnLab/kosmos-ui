//! Le disposizioni come dati: aggiungere una lingua è aggiungere un [`KeyLayout`].

use crate::labels::{LANGUAGE_ENGLISH, LANGUAGE_ITALIAN};

/// Una disposizione: tre righe di lettere e le varianti di ciascuna (pressione lunga).
#[derive(Debug, PartialEq, Eq)]
pub struct KeyLayout {
    /// Codice di lingua, riportato negli eventi.
    pub id: &'static str,
    /// Nome della lingua nella lingua stessa (barra spaziatrice, nome accessibile).
    pub name: &'static str,
    pub letters: [&'static str; 3],
    pub accents: &'static [(char, &'static str)],
}

pub static ITALIAN: KeyLayout = KeyLayout {
    id: "it",
    name: LANGUAGE_ITALIAN,
    letters: ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
    accents: &[('a', "àáâ"), ('e', "èéê"), ('i', "ìíî"), ('o', "òóô"), ('u', "ùúû")],
};

pub static ENGLISH: KeyLayout = KeyLayout {
    id: "en",
    name: LANGUAGE_ENGLISH,
    letters: ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
    accents: &[('a', "àáâäæãå"), ('c', "ç"), ('e', "éèêë"), ('i', "íìîï"), ('n', "ñ"), ('o', "óòôöøõœ"), ('s', "ß"), ('u', "úùûü")],
};

pub(super) const SYMBOLS: [&str; 3] = ["1234567890", "@#€_&-+()/", "*\"':;!?"];
pub(super) const MORE_SYMBOLS: [&str; 3] = ["~`|•√π÷×{}", "£$¥^°=[]<>", "\\%©®…¿¡"];
