use std::collections::BTreeSet;

/// Selezione per **chiave di riga** (non per posizione): ordinare o filtrare non la sposta. `order` nelle chiamate è
/// l'elenco delle chiavi nell'ordine mostrato.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Selection {
    set: BTreeSet<usize>,
    anchor: Option<usize>,
    primary: Option<usize>,
}

impl Selection {
    pub fn only(key: usize) -> Self {
        Self { set: BTreeSet::from([key]), anchor: Some(key), primary: Some(key) }
    }

    /// Una selezione già fatta (ricostruita dopo una rilettura dell'elenco): `primary` è la riga attiva.
    pub fn of(keys: impl IntoIterator<Item = usize>, primary: Option<usize>) -> Self {
        let set: BTreeSet<usize> = keys.into_iter().collect();
        let primary = primary.filter(|k| set.contains(k)).or_else(|| set.iter().next().copied());
        Self { anchor: primary, primary, set }
    }

    /// Da dove parte l'intervallo di Maiusc.
    pub(crate) fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    /// Con l'ancora rimessa al suo posto dopo una rilettura; `None` lascia quella che c'è.
    pub(crate) fn anchored_at(mut self, anchor: Option<usize>) -> Self {
        self.anchor = anchor.or(self.anchor);
        self
    }

    /// La stessa selezione ridotta alle chiavi di `alive`; ancora e riga attiva cadono se la loro chiave non c'è più.
    pub fn retain_keys(&self, alive: &BTreeSet<usize>) -> Self {
        let keep = |k: &Option<usize>| k.filter(|k| alive.contains(k));
        let set: BTreeSet<usize> = self.set.intersection(alive).copied().collect();
        let primary = keep(&self.primary).or_else(|| set.iter().next().copied());
        Self { anchor: keep(&self.anchor).or(primary), primary, set }
    }

    pub fn contains(&self, key: usize) -> bool {
        self.set.contains(&key)
    }

    pub fn len(&self) -> usize {
        self.set.len()
    }

    pub fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    pub fn keys(&self) -> impl Iterator<Item = usize> + '_ {
        self.set.iter().copied()
    }

    /// La riga «attiva»: quella che mostra l'ispettore.
    pub fn primary(&self) -> Option<usize> {
        self.primary
    }

    /// Clic: semplice = solo questa riga; Ctrl = aggiunge o toglie; Shift = intervallo dall'ancora (con Ctrl si somma
    /// a ciò che c'è già).
    pub fn click(&mut self, key: usize, order: &[usize], ctrl: bool, shift: bool) {
        let pos = |k: usize| order.iter().position(|&o| o == k);
        match (shift, self.anchor.and_then(pos), pos(key)) {
            (true, Some(a), Some(b)) => {
                let range = order[a.min(b)..=a.max(b)].iter().copied();
                if !ctrl {
                    self.set.clear();
                }
                self.set.extend(range);
                self.primary = Some(key);
            }
            _ if ctrl => {
                if !self.set.remove(&key) {
                    self.set.insert(key);
                    self.primary = Some(key);
                } else if self.primary == Some(key) {
                    self.primary = self.set.iter().next_back().copied();
                }
                self.anchor = Some(key);
            }
            _ => *self = Self::only(key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Selection;

    const ORDER: [usize; 5] = [10, 11, 12, 13, 14];

    fn set(s: &Selection) -> Vec<usize> {
        s.keys().collect()
    }

    #[test]
    fn plain_click_selects_only_that_row() {
        let mut s = Selection::only(10);
        s.click(10, &ORDER, true, false);
        s.click(13, &ORDER, false, false);
        assert_eq!(set(&s), [13]);
        assert_eq!(s.primary(), Some(13));
    }

    #[test]
    fn ctrl_toggles_and_keeps_the_rest() {
        let mut s = Selection::only(10);
        s.click(12, &ORDER, true, false);
        assert_eq!(set(&s), [10, 12]);
        assert_eq!(s.primary(), Some(12));
        s.click(12, &ORDER, true, false);
        assert_eq!(set(&s), [10]);
        assert_eq!(s.primary(), Some(10));
    }

    #[test]
    fn shift_selects_the_range_from_the_anchor_in_display_order() {
        let mut s = Selection::only(13);
        s.click(11, &ORDER, false, true);
        assert_eq!(set(&s), [11, 12, 13]);
        s.click(14, &ORDER, false, true);
        assert_eq!(set(&s), [13, 14]);
    }

    #[test]
    fn shift_follows_the_displayed_order_not_the_key_order() {
        let reversed = [14, 13, 12, 11, 10];
        let mut s = Selection::only(14);
        s.click(12, &reversed, false, true);
        assert_eq!(set(&s), [12, 13, 14]);
    }

    #[test]
    fn ctrl_shift_adds_the_range_to_the_existing_selection() {
        let mut s = Selection::only(10);
        s.click(13, &ORDER, true, false);
        s.click(14, &ORDER, true, true);
        assert_eq!(set(&s), [10, 13, 14]);
    }

    #[test]
    fn of_falls_back_to_the_first_key_when_primary_is_missing() {
        let s = Selection::of([12, 11], Some(99));
        assert_eq!((s.primary(), s.len(), s.contains(11)), (Some(11), 2, true));
        assert!(Selection::of([], None).is_empty());
    }
}
