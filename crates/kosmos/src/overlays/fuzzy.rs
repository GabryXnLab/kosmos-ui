//! Ricerca sfocata della palette: funzioni pure, senza GPUI.

use super::Command;

fn fold(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ä' | 'À' | 'Á' => 'a',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' => 'i',
        'ò' | 'ó' | 'ô' | 'ö' | 'Ò' | 'Ó' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' => 'u',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

fn folded(s: &str) -> Vec<char> {
    s.chars().map(fold).collect()
}

fn word_start(text: &[char], i: usize) -> bool {
    i == 0 || !text[i - 1].is_alphanumeric()
}

/// Punteggio di `query` come sottosequenza di `text` (maiuscole e accenti ignorati); `None` se non lo è.
/// Premia l'inizio del testo, l'inizio di una parola e i caratteri consecutivi; penalizza i salti.
pub fn fuzzy_score(query: &str, text: &str) -> Option<u32> {
    let q = folded(query.trim());
    if q.is_empty() {
        return Some(0);
    }
    let t = folded(text);
    let mut best: Option<u32> = None;
    for start in (0..t.len()).filter(|&i| t[i] == q[0]) {
        let (mut score, mut pos, mut prev): (i32, usize, Option<usize>) = (0, start, None);
        let mut ok = true;
        for &qc in &q {
            let Some(found) = (pos..t.len()).find(|&i| t[i] == qc) else {
                ok = false;
                break;
            };
            score += 10;
            if word_start(&t, found) {
                score += 12;
            }
            match prev {
                Some(p) if found == p + 1 => score += 15,
                Some(p) => score -= (found - p - 1).min(8) as i32,
                None => score -= found.min(8) as i32,
            }
            prev = Some(found);
            pos = found + 1;
        }
        if ok {
            let s = score.max(1) as u32;
            best = Some(best.map_or(s, |b| b.max(s)));
        }
    }
    best
}

fn find(t: &[char], w: &[char]) -> Option<usize> {
    (0..=t.len().checked_sub(w.len())?).find(|&i| t[i..i + w.len()] == *w)
}

/// Punteggio di una ricerca per **sottostringa contigua**: ogni parola di `query` deve comparire intera in `text`
/// (maiuscole e accenti ignorati). Per i testi lunghi (descrizioni, esempi), dove una sottosequenza sparsa
/// corrisponderebbe quasi a tutto. Query vuota = `Some(0)`.
pub fn substring_score(query: &str, text: &str) -> Option<u32> {
    let t = folded(text);
    let mut total = 0;
    for w in query.split_whitespace() {
        let w = folded(w);
        let i = find(&t, &w)?;
        total += 10 * w.len() as u32 + if word_start(&t, i) { 12 } else { 0 } + if i == 0 { 5 } else { 0 };
    }
    Some(total)
}

/// Intervalli di byte di `text` da evidenziare per `query`: ogni parola come sottostringa contigua (la prima
/// occorrenza); con `subsequence` e senza una sottostringa intera, i caratteri della sottosequenza di `fuzzy_score`.
pub fn match_marks(query: &str, text: &str, subsequence: bool) -> Vec<(u32, u32)> {
    let t = folded(text);
    let offsets: Vec<usize> = text.char_indices().map(|(b, _)| b).chain([text.len()]).collect();
    let mut chars: Vec<(usize, usize)> = Vec::new();
    let words: Vec<Vec<char>> = query.split_whitespace().map(folded).collect();
    let found: Option<Vec<(usize, usize)>> = words.iter().map(|w| find(&t, w).map(|i| (i, i + w.len()))).collect();
    match found {
        Some(f) => chars = f,
        None if subsequence => {
            let q: Vec<char> = words.concat();
            let mut pos = 0;
            for &qc in &q {
                let Some(i) = (pos..t.len()).find(|&i| t[i] == qc) else { return Vec::new() };
                chars.push((i, i + 1));
                pos = i + 1;
            }
        }
        None => return Vec::new(),
    }
    chars.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (a, b) in chars {
        match merged.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged.into_iter().map(|(a, b)| (offsets[a] as u32, offsets[b] as u32)).collect()
}

fn command_score(c: &Command, query: &str) -> Option<u32> {
    let label = fuzzy_score(query, &c.label);
    let kw = c.keywords.iter().filter_map(|k| fuzzy_score(query, k)).max().map(|s| s / 2);
    label.max(kw)
}

/// Ordine mostrato: i comandi dinamici (da `base` in poi, non filtrati) in testa, poi i `commands[..base]` filtrati.
pub fn arrange(commands: &[Command], base: usize, query: &str) -> Vec<usize> {
    let mut out: Vec<usize> = (base..commands.len()).collect();
    out.extend(filter(&commands[..base], query));
    out
}

/// Indici dei comandi che corrispondono, raggruppati per `group` nell'ordine di prima comparsa e,
/// dentro il gruppo, dal punteggio più alto (a parità, l'ordine originale).
pub fn filter(commands: &[Command], query: &str) -> Vec<usize> {
    let mut groups: Vec<&str> = Vec::new();
    for c in commands {
        if !groups.contains(&&*c.group) {
            groups.push(&c.group);
        }
    }
    let mut out = Vec::new();
    for g in groups {
        let mut hits: Vec<(usize, u32)> = commands
            .iter()
            .enumerate()
            .filter(|(_, c)| &*c.group == g)
            .filter_map(|(i, c)| command_score(c, query).map(|s| (i, s)))
            .collect();
        hits.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        out.extend(hits.into_iter().map(|(i, _)| i));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmds() -> Vec<Command> {
        vec![
            Command::new("a", "Apri quaderno", "Vai"),
            Command::new("b", "Nuova sessione di studio", "Crea"),
            Command::new("c", "Aggiungi fonte", "Crea").keywords(["importa", "pdf"]),
            Command::new("d", "Impostazioni", "Vai"),
            Command::new("e", "Così è già fatto", "Vai"),
        ]
    }

    #[test]
    fn empty_query_matches_everything() {
        assert_eq!(fuzzy_score("", "qualsiasi"), Some(0));
        assert_eq!(filter(&cmds(), "").len(), 5);
    }

    #[test]
    fn prefix_beats_scattered_subsequence() {
        let prefix = fuzzy_score("apr", "Apri quaderno").unwrap();
        let sparse = fuzzy_score("apr", "Aggiungi fonte per ricerca").unwrap();
        assert!(prefix > sparse, "{prefix} <= {sparse}");
    }

    #[test]
    fn word_start_beats_mid_word() {
        let start = fuzzy_score("s", "Nuova sessione").unwrap();
        let mid = fuzzy_score("e", "Nuova sessione").unwrap();
        let mid_s = fuzzy_score("s", "Passo").unwrap();
        assert!(start > mid_s, "{start} <= {mid_s}");
        assert!(mid >= 1);
    }

    #[test]
    fn non_subsequence_is_none() {
        assert_eq!(fuzzy_score("xyz", "Apri quaderno"), None);
        assert_eq!(fuzzy_score("onaq", "Apri quaderno"), None);
    }

    #[test]
    fn case_is_ignored() {
        assert_eq!(fuzzy_score("APRI", "apri quaderno"), fuzzy_score("apri", "Apri quaderno"));
    }

    #[test]
    fn accents_are_ignored() {
        assert!(fuzzy_score("cosi e gia", "Così è già fatto").is_some());
        assert!(fuzzy_score("Così", "cosi").is_some());
    }

    #[test]
    fn keywords_match_with_lower_weight() {
        let c = cmds();
        assert_eq!(filter(&c, "pdf"), vec![2]);
        let by_label = filter(&c, "aggi");
        assert_eq!(by_label, vec![2]);
    }

    #[test]
    fn groups_keep_first_appearance_order() {
        let c = cmds();
        // «Vai» compare per primo, poi «Crea»; dentro il gruppo conta il punteggio.
        assert_eq!(filter(&c, ""), vec![0, 3, 4, 1, 2]);
        let r = filter(&c, "i");
        assert_eq!(r.iter().map(|&i| &*c[i].group).collect::<Vec<_>>().first(), Some(&"Vai"));
        assert_eq!(filter(&c, "nuova"), vec![1]);
    }

    #[test]
    fn score_orders_within_group() {
        let c = vec![Command::new("x", "Esporta in PDF", "G"), Command::new("y", "PDF", "G")];
        assert_eq!(filter(&c, "pdf"), vec![1, 0]);
    }

    #[test]
    fn substring_score_vuole_la_parola_intera() {
        assert!(substring_score("der", "Deriva una funzione").is_some());
        assert!(substring_score("DER", "Calcola la Derivata").is_some());
        assert_eq!(substring_score("der", "Un cerchio e un urto"), None, "d..e..r sparse non bastano");
        assert!(substring_score("così", "cosi").is_some());
        assert!(substring_score("deriva funzione", "Deriva una funzione").is_some());
        assert_eq!(substring_score("", "x"), Some(0));
    }

    #[test]
    fn match_marks_in_byte_del_testo_originale() {
        assert_eq!(match_marks("der", "Calcola la derivata", false), vec![(11, 14)]);
        // «è» pesa due byte: l'intervallo è sul testo originale, non su quello normalizzato.
        assert_eq!(match_marks("ttà", "È una città", false), vec![(9, 13)]);
        assert_eq!(match_marks("drv", "Derivate", true), vec![(0, 1), (2, 3), (4, 5)]);
        assert_eq!(match_marks("drv", "Derivate", false), Vec::<(u32, u32)>::new());
        assert_eq!(match_marks("der", "Derivata derivata", false), vec![(0, 3)]);
    }

    #[test]
    fn dinamici_in_testa_poi_statici_filtrati() {
        let mut c = cmds();
        let base = c.len();
        c.push(Command::new("cerca", "Cerca «aper»", "Ricerca"));
        c.push(Command::new("chiedi", "Chiedi «aper»", "Ricerca"));
        let out = arrange(&c, base, "aper");
        assert_eq!(&out[..2], &[5, 6]);
        assert_eq!(out[2], 0);
        assert_eq!(arrange(&c[..base], base, ""), filter(&c[..base], ""));
    }
}
