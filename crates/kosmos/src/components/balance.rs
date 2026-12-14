//! A capo bilanciato dei titoli (P-11): logica pura sopra le posizioni x delle parole su una riga sola (`shape_line`),
//! senza GPUI. Stesso numero di righe dell'a capo normale, ma alla larghezza minima che le tiene: righe quasi pari
//! invece di una riga piena e una parola orfana.

/// Una parola sulla riga intera: x del primo carattere e x dopo l'ultimo (lo spazio che segue escluso).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Word {
    pub start: f32,
    pub end: f32,
}

/// Indice della prima parola di ogni riga, con l'a capo goloso a larghezza `max`. Una parola più larga di `max` sta da
/// sola sulla sua riga.
pub fn greedy(words: &[Word], max: f32) -> Vec<usize> {
    let mut starts = vec![0];
    let Some(first) = words.first() else { return starts };
    let mut line_start = first.start;
    for (i, w) in words.iter().enumerate().skip(1) {
        if w.end - line_start > max {
            starts.push(i);
            line_start = w.start;
        }
    }
    starts
}

/// Righe bilanciate: la larghezza più stretta (a mezzo pixel) che dà le stesse righe del goloso a `max`.
/// Una ricerca binaria di ~10 passi, ognuno lineare nelle parole.
pub fn balance(words: &[Word], max: f32) -> Vec<usize> {
    let n = greedy(words, max).len();
    if n < 2 {
        return vec![0];
    }
    let total = words[words.len() - 1].end - words[0].start;
    let widest = words.iter().map(|w| w.end - w.start).fold(0., f32::max);
    let (mut lo, mut hi) = ((total / n as f32).max(widest) - 1., max);
    while hi - lo > 0.5 {
        let mid = (lo + hi) / 2.;
        if greedy(words, mid).len() <= n { hi = mid } else { lo = mid }
    }
    greedy(words, hi)
}

/// Larghezza di ogni riga data dagli inizi di riga.
pub fn line_widths(words: &[Word], starts: &[usize]) -> Vec<f32> {
    starts
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let e = starts.get(i + 1).copied().unwrap_or(words.len());
            words[e - 1].end - words[s].start
        })
        .collect()
}

/// Intervalli di byte delle parole di `text` (separate da spazi), per prendere le x da una riga modellata.
pub fn word_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c == ' ', start) {
            (true, Some(s)) => {
                out.push((s, i));
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, text.len()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parole di larghezza `w` (in unità) separate da uno spazio di 1.
    fn words(ws: &[f32]) -> Vec<Word> {
        let mut x = 0.;
        ws.iter()
            .map(|&w| {
                let r = Word { start: x, end: x + w };
                x += w + 1.;
                r
            })
            .collect()
    }

    #[test]
    fn greedy_fills_lines() {
        let w = words(&[5., 5., 5., 5.]);
        assert_eq!(greedy(&w, 11.), vec![0, 2]);
        assert_eq!(greedy(&w, 100.), vec![0]);
        assert_eq!(greedy(&w, 2.), vec![0, 1, 2, 3]);
    }

    #[test]
    fn balance_evens_out_an_orphan() {
        // Goloso a 40: 6 parole e una orfana; bilanciato: 4 e 3.
        let w = words(&[5.; 7]);
        assert_eq!(greedy(&w, 40.), vec![0, 6]);
        assert_eq!(balance(&w, 40.), vec![0, 4]);
    }

    #[test]
    fn balance_keeps_the_line_count() {
        let w = words(&[7., 3., 11., 4., 9., 2., 6., 8., 5., 10., 3.]);
        for max in [20., 25., 33., 47., 60., 90.] {
            assert_eq!(balance(&w, max).len(), greedy(&w, max).len(), "max {max}");
        }
    }

    #[test]
    fn word_ranges_skip_repeated_spaces() {
        assert_eq!(word_ranges("ab  cd e"), vec![(0, 2), (4, 6), (7, 8)]);
        assert_eq!(word_ranges(""), Vec::<(usize, usize)>::new());
    }
}
