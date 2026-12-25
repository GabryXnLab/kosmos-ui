//! Logica pura della tastiera: quali tasti si vedono e cosa fa ciascuno. Niente GPUI oltre a `SharedString`.

use std::time::Duration;

use gpui_kit::SharedString;

use super::layouts::{KeyLayout, MORE_SYMBOLS, SYMBOLS};

// Soglie del gesto, non durate di movimento: il movimento ridotto non le deve azzerare, per questo non sono in `Motion`.
/// Dopo quanto una pressione ferma è «lunga» (varianti, inizio della ripetizione).
pub const LONG_PRESS: Duration = Duration::new(0, 400_000_000);
/// Intervallo della ripetizione di «cancella».
pub const REPEAT_EVERY: Duration = Duration::new(0, 60_000_000);

/// Larghezza di una riga in mezze lettere (una lettera ne vale 2).
pub const ROW_UNITS: u8 = 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layer {
    #[default]
    Letters,
    Symbols,
    MoreSymbols,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shift {
    #[default]
    Off,
    /// Maiuscola per il solo carattere seguente.
    Once,
    Locked,
}

/// Cosa c'è su un tasto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    /// Spazio vuoto che centra una riga.
    Gap,
    /// Il carattere già nella cassa che si vede.
    Char(char),
    Shift(Shift),
    Backspace,
    Enter,
    Space,
    /// Passa a questo livello.
    Layer(Layer),
    Language,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeySpec {
    pub cap: Cap,
    /// Larghezza in mezze lettere.
    pub units: u8,
}

/// Ciò che l'app riceve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyboardEvent {
    Text(SharedString),
    Backspace,
    Enter,
    /// La lingua scelta ([`KeyLayout::id`]).
    Language(&'static str),
}

/// Effetto di un tasto: l'evento da emettere e se le facce dei tasti sono cambiate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub event: Option<KeyboardEvent>,
    pub changed: bool,
}

#[derive(Clone, Debug)]
pub struct KeyboardState {
    languages: Vec<&'static KeyLayout>,
    current: usize,
    layer: Layer,
    shift: Shift,
}

impl KeyboardState {
    /// `languages` in ordine di rotazione; vuoto = solo italiano.
    pub fn new(languages: impl IntoIterator<Item = &'static KeyLayout>) -> Self {
        let mut languages: Vec<_> = languages.into_iter().collect();
        if languages.is_empty() {
            languages.push(&super::layouts::ITALIAN);
        }
        Self { languages, current: 0, layer: Layer::Letters, shift: Shift::Off }
    }

    pub fn layout(&self) -> &'static KeyLayout {
        self.languages[self.current]
    }

    pub fn layer(&self) -> Layer {
        self.layer
    }

    pub fn shift(&self) -> Shift {
        self.shift
    }

    fn cased(&self, c: char) -> char {
        if self.shift == Shift::Off { c } else { upper(c) }
    }

    /// Varianti da offrire a pressione lunga sul carattere `c` (nella cassa di `c`).
    pub fn alternates(&self, c: char) -> Vec<char> {
        if self.layer != Layer::Letters {
            return Vec::new();
        }
        let shifted = self.shift != Shift::Off;
        self.layout()
            .accents
            .iter()
            .find(|(base, _)| *base == c || (shifted && upper(*base) == c))
            .map(|(_, alts)| alts.chars().map(|a| if shifted { upper(a) } else { a }).collect())
            .unwrap_or_default()
    }

    /// Le quattro righe visibili; ognuna somma [`ROW_UNITS`].
    pub fn rows(&self) -> Vec<Vec<KeySpec>> {
        let key = |cap, units| KeySpec { cap, units };
        let text = match self.layer {
            Layer::Letters => self.layout().letters,
            Layer::Symbols => SYMBOLS,
            Layer::MoreSymbols => MORE_SYMBOLS,
        };
        let chars = |s: &str| s.chars().map(|c| key(Cap::Char(if self.layer == Layer::Letters { self.cased(c) } else { c }), 2)).collect::<Vec<_>>();
        let centred = |s: &str| {
            let mut row = chars(s);
            let gap = ROW_UNITS.saturating_sub(row.len() as u8 * 2) / 2;
            if gap > 0 {
                row.insert(0, key(Cap::Gap, gap));
                row.push(key(Cap::Gap, gap));
            }
            row
        };
        let lead = match self.layer {
            Layer::Letters => Cap::Shift(self.shift),
            Layer::Symbols => Cap::Layer(Layer::MoreSymbols),
            Layer::MoreSymbols => Cap::Layer(Layer::Symbols),
        };
        let side = (ROW_UNITS - text[2].chars().count() as u8 * 2) / 2;
        let mut third = vec![key(lead, side)];
        third.extend(chars(text[2]));
        third.push(key(Cap::Backspace, side));

        let other = if self.layer == Layer::Letters { Layer::Symbols } else { Layer::Letters };
        let mut fourth = vec![key(Cap::Layer(other), 3)];
        if self.languages.len() > 1 {
            fourth.push(key(Cap::Language, 2));
        }
        fourth.push(key(Cap::Char(','), 2));
        let tail = [key(Cap::Char('.'), 2), key(Cap::Enter, 3)];
        let used: u8 = fourth.iter().chain(&tail).map(|k| k.units).sum();
        fourth.push(key(Cap::Space, ROW_UNITS - used));
        fourth.extend(tail);

        vec![centred(text[0]), centred(text[1]), third, fourth]
    }

    /// Preme un tasto (per una variante scelta: `Cap::Char` della variante).
    pub fn press(&mut self, cap: Cap) -> Outcome {
        let mut changed = false;
        let event = match cap {
            Cap::Gap => None,
            Cap::Char(c) => {
                if self.shift == Shift::Once {
                    self.shift = Shift::Off;
                    changed = true;
                }
                Some(KeyboardEvent::Text(c.to_string().into()))
            }
            Cap::Space => Some(KeyboardEvent::Text(" ".into())),
            Cap::Backspace => Some(KeyboardEvent::Backspace),
            Cap::Enter => Some(KeyboardEvent::Enter),
            Cap::Shift(_) => {
                self.shift = match self.shift {
                    Shift::Off => Shift::Once,
                    Shift::Once => Shift::Locked,
                    Shift::Locked => Shift::Off,
                };
                changed = true;
                None
            }
            Cap::Layer(l) => {
                changed = self.layer != l;
                self.layer = l;
                None
            }
            Cap::Language => {
                self.current = (self.current + 1) % self.languages.len();
                changed = true;
                Some(KeyboardEvent::Language(self.layout().id))
            }
        };
        Outcome { event, changed }
    }
}

/// Maiuscola di un carattere solo; chi ne avrebbe più d'una (`ß`) resta com'è.
fn upper(c: char) -> char {
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

/// Le due metà di una riga per la tastiera divisa: lo spazio si sdoppia, uno per pollice.
pub fn split_row(row: &[KeySpec]) -> (Vec<KeySpec>, Vec<KeySpec>) {
    let half = u16::from(ROW_UNITS) / 2;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let mut at = 0u16;
    for &k in row {
        let end = at + u16::from(k.units);
        if k.cap == Cap::Space && at < half && end > half {
            left.push(KeySpec { units: (half - at) as u8, ..k });
            right.push(KeySpec { units: (end - half) as u8, ..k });
        } else if at + u16::from(k.units) / 2 < half {
            left.push(k);
        } else {
            right.push(k);
        }
        at = end;
    }
    (left, right)
}

#[cfg(test)]
mod tests {
    use super::super::layouts::{ENGLISH, ITALIAN};
    use super::*;

    fn caps(s: &KeyboardState) -> Vec<Cap> {
        s.rows().into_iter().flatten().map(|k| k.cap).collect()
    }

    #[test]
    fn every_row_of_every_layer_fills_the_width() {
        for langs in [vec![&ITALIAN], vec![&ITALIAN, &ENGLISH]] {
            let mut s = KeyboardState::new(langs);
            for layer in [Layer::Letters, Layer::Symbols, Layer::MoreSymbols] {
                s.press(Cap::Layer(layer));
                for row in s.rows() {
                    assert_eq!(row.iter().map(|k| k.units).sum::<u8>(), ROW_UNITS, "{layer:?} {row:?}");
                }
            }
        }
    }

    #[test]
    fn shift_once_lasts_one_character_and_locked_stays() {
        let mut s = KeyboardState::new([&ITALIAN]);
        s.press(Cap::Shift(Shift::Off));
        assert!(caps(&s).contains(&Cap::Char('Q')));
        let out = s.press(Cap::Char('Q'));
        assert_eq!(out, Outcome { event: Some(KeyboardEvent::Text("Q".into())), changed: true });
        assert!(caps(&s).contains(&Cap::Char('q')));
        s.press(Cap::Shift(Shift::Off));
        s.press(Cap::Shift(Shift::Once));
        assert!(!s.press(Cap::Char('A')).changed, "col blocco le facce non cambiano");
        assert_eq!(s.shift(), Shift::Locked);
    }

    #[test]
    fn a_plain_character_does_not_change_the_faces() {
        let mut s = KeyboardState::new([&ITALIAN]);
        assert!(!s.press(Cap::Char('q')).changed);
        assert!(!s.press(Cap::Backspace).changed);
    }

    #[test]
    fn alternates_follow_case_language_and_layer() {
        let mut s = KeyboardState::new([&ITALIAN, &ENGLISH]);
        assert_eq!(s.alternates('e'), ['è', 'é', 'ê']);
        assert!(s.alternates('n').is_empty());
        s.press(Cap::Shift(Shift::Off));
        assert_eq!(s.alternates('E'), ['È', 'É', 'Ê']);
        assert_eq!(s.press(Cap::Language).event, Some(KeyboardEvent::Language("en")));
        assert_eq!(s.alternates('N'), ['Ñ']);
        assert_eq!(s.alternates('S'), ['ß']);
        s.press(Cap::Layer(Layer::Symbols));
        assert!(s.alternates('E').is_empty());
    }

    #[test]
    fn language_key_only_with_more_than_one_language() {
        assert!(!caps(&KeyboardState::new([&ITALIAN])).contains(&Cap::Language));
        assert!(caps(&KeyboardState::new([&ITALIAN, &ENGLISH])).contains(&Cap::Language));
    }

    #[test]
    fn split_keeps_every_key_and_gives_space_to_both_thumbs() {
        let s = KeyboardState::new([&ITALIAN, &ENGLISH]);
        for row in s.rows() {
            let (l, r) = split_row(&row);
            let units = |v: &[KeySpec]| v.iter().map(|k| k.units).sum::<u8>();
            assert_eq!(units(&l) + units(&r), ROW_UNITS);
            assert!(!l.is_empty() && !r.is_empty());
        }
        let (l, r) = split_row(&s.rows()[3]);
        assert!(l.iter().any(|k| k.cap == Cap::Space) && r.iter().any(|k| k.cap == Cap::Space));
        let (l, _) = split_row(&s.rows()[0]);
        assert_eq!(l.last().map(|k| k.cap), Some(Cap::Char('t')));
    }
}
