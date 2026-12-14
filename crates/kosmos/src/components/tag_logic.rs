//! Logica pura del campo dei tag: normalizzazione, divisione alla virgola, menu di completamento.

use gpui_kit::SharedString;

/// Tag in forma canonica, senza il `#` davanti: minuscolo, spazi → `-`, solo lettere, cifre, `-`, `_` e `/`
/// (i livelli di `fisica/cinematica`). Vuoto dopo la pulizia → `None`.
pub fn normalize(raw: &str) -> Option<String> {
    let t = raw.trim().trim_start_matches('#').trim();
    let mut out = String::with_capacity(t.len());
    for c in t.chars().flat_map(char::to_lowercase) {
        match c {
            c if c.is_alphanumeric() || matches!(c, '-' | '_' | '/') => out.push(c),
            c if c.is_whitespace() => out.push('-'),
            _ => {}
        }
    }
    let out = out.trim_matches(['/', '-']).to_string();
    (!out.is_empty()).then_some(out)
}

/// Divide il testo scritto alle virgole: i segmenti già chiusi diventano tag (normalizzati, senza vuoti), l'ultimo
/// resta da scrivere. Vale anche per un incolla «a, b, c».
pub fn split_input(text: &str) -> (Vec<String>, String) {
    let mut parts: Vec<&str> = text.split(',').collect();
    let rest = parts.pop().unwrap_or("").to_string();
    (parts.into_iter().filter_map(normalize).collect(), rest)
}

/// Voce del menu di completamento.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuItem {
    /// Tag già noto all'app.
    Known(SharedString),
    /// Crea il tag scritto, nuovo.
    Create(SharedString),
}

impl MenuItem {
    pub fn tag(&self) -> &SharedString {
        match self {
            MenuItem::Known(t) | MenuItem::Create(t) => t,
        }
    }
}

/// Posizione del match: 0 prefisso del tag, 1 prefisso di un livello (`bal` in `fisica/balistica`), 2 dentro il testo.
fn rank(tag: &str, q: &str) -> Option<u8> {
    if tag.starts_with(q) {
        Some(0)
    } else if tag.split('/').skip(1).any(|seg| seg.starts_with(q)) {
        Some(1)
    } else {
        tag.contains(q).then_some(2)
    }
}

/// Menu per il testo `typed`: fino a `limit` tag noti non ancora applicati (prima i prefissi, poi i più corti), e
/// in fondo «crea» se il testo non coincide con un tag esistente o già applicato. Testo vuoto → nessun menu.
pub fn menu(typed: &str, known: &[SharedString], current: &[SharedString], limit: usize) -> Vec<MenuItem> {
    let Some(q) = normalize(typed) else { return Vec::new() };
    let mut hits: Vec<(u8, &SharedString)> = known.iter().filter(|t| !current.contains(t)).filter_map(|t| rank(t, &q).map(|r| (r, t))).collect();
    hits.sort_by(|a, b| (a.0, a.1.len(), a.1).cmp(&(b.0, b.1.len(), b.1)));
    let mut items: Vec<MenuItem> = hits.into_iter().take(limit).map(|(_, t)| MenuItem::Known(t.clone())).collect();
    let exists = |list: &[SharedString]| list.iter().any(|t| t.as_ref() == q);
    if !exists(known) && !exists(current) {
        items.push(MenuItem::Create(q.into()));
    }
    items
}

/// Indice dopo un passo in su (`-1`) o in giù (`+1`) nel menu di `len` voci, circolare.
pub fn step(sel: usize, len: usize, dir: i32) -> usize {
    if len == 0 {
        return 0;
    }
    (sel as i64 + i64::from(dir)).rem_euclid(len as i64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(v: &[&str]) -> Vec<SharedString> {
        v.iter().map(|t| SharedString::from(t.to_string())).collect()
    }

    #[test]
    fn normalize_cleans_to_canonical_form() {
        assert_eq!(normalize("  #Fisica Cinematica "), Some("fisica-cinematica".into()));
        assert_eq!(normalize("##fisica/Cinematica/"), Some("fisica/cinematica".into()));
        assert_eq!(normalize("è!?x"), Some("èx".into()));
        assert_eq!(normalize(" # "), None);
        assert_eq!(normalize("!!"), None);
    }

    #[test]
    fn split_closes_segments_at_commas_and_keeps_the_last() {
        assert_eq!(split_input("uno, Due ,"), (vec!["uno".into(), "due".into()], String::new()));
        assert_eq!(split_input("a,,b,c"), (vec!["a".into(), "b".into()], "c".into()));
        assert_eq!(split_input("bal"), (vec![], "bal".into()));
    }

    #[test]
    fn menu_ranks_prefix_then_level_then_substring_and_skips_applied() {
        let known = tags(&["fisica/balistica", "balistica-esterna", "sballato", "fisica/cinematica"]);
        let items = menu("#bal", &known, &tags(&["fisica/cinematica"]), 5);
        assert_eq!(
            items,
            vec![
                MenuItem::Known("balistica-esterna".into()),
                MenuItem::Known("fisica/balistica".into()),
                MenuItem::Known("sballato".into()),
                MenuItem::Create("bal".into()),
            ]
        );
        assert!(menu("fisica/cin", &known, &tags(&["fisica/cinematica"]), 5).iter().all(|i| !matches!(i, MenuItem::Known(_))));
    }

    #[test]
    fn menu_offers_create_only_for_a_new_tag() {
        let known = tags(&["algebra"]);
        assert_eq!(menu("algebra", &known, &[], 5), vec![MenuItem::Known("algebra".into())]);
        assert_eq!(menu("algebra", &known, &tags(&["algebra"]), 5), vec![]);
        assert_eq!(menu("nuovo", &known, &[], 5), vec![MenuItem::Create("nuovo".into())]);
        assert_eq!(menu("   ", &known, &[], 5), vec![]);
    }

    #[test]
    fn menu_respects_the_limit_but_keeps_create() {
        let known = tags(&["aa", "ab", "ac"]);
        let items = menu("a", &known, &[], 2);
        assert_eq!(items.len(), 3);
        assert_eq!(items[2], MenuItem::Create("a".into()));
    }

    #[test]
    fn step_wraps_around() {
        assert_eq!(step(0, 3, -1), 2);
        assert_eq!(step(2, 3, 1), 0);
        assert_eq!(step(1, 3, 1), 2);
        assert_eq!(step(0, 0, 1), 0);
    }
}
