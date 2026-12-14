//! Cronologia di navigazione: dati puri, senza GPUI né tipi di app. L'app la tiene nel suo stato e la passa
//! al guscio come `can_back`/`can_forward`; i comandi `Back`/`Forward` (`navigation`) arrivano al suo gestore.

use std::collections::VecDeque;

/// Profondità massima predefinita: oltre, le rotte più vecchie si scartano.
pub const DEFAULT_DEPTH: usize = 50;

/// Pila di rotte con indietro e avanti, come la cronologia di un browser. Non è mai vuota: ha sempre una rotta corrente.
#[derive(Clone, Debug, PartialEq)]
pub struct NavHistory<R> {
    stack: VecDeque<R>,
    /// Indice della rotta corrente in `stack`.
    at: usize,
    max_depth: usize,
}

impl<R: Clone + PartialEq> NavHistory<R> {
    pub fn new(start: R) -> Self {
        Self::with_depth(start, DEFAULT_DEPTH)
    }

    /// `max_depth` è il numero massimo di rotte tenute (almeno 1).
    pub fn with_depth(start: R, max_depth: usize) -> Self {
        Self { stack: VecDeque::from([start]), at: 0, max_depth: max_depth.max(1) }
    }

    pub fn current(&self) -> &R {
        &self.stack[self.at]
    }

    pub fn can_back(&self) -> bool {
        self.at > 0
    }

    pub fn can_forward(&self) -> bool {
        self.at + 1 < self.stack.len()
    }

    /// Va a una rotta nuova: scarta l'«avanti» e, se supera il tetto, la rotta più vecchia. Una rotta uguale alla
    /// corrente non si duplica (restituisce `false`).
    pub fn push(&mut self, route: R) -> bool {
        if *self.current() == route {
            return false;
        }
        self.stack.truncate(self.at + 1);
        self.stack.push_back(route);
        if self.stack.len() > self.max_depth {
            self.stack.pop_front();
        }
        self.at = self.stack.len() - 1;
        true
    }

    /// Sostituisce la rotta corrente senza toccare né indietro né avanti (redirect, rotta rinominata).
    pub fn replace(&mut self, route: R) {
        self.stack[self.at] = route;
    }

    /// Torna alla rotta precedente e la restituisce; `None` se non si può.
    pub fn back(&mut self) -> Option<&R> {
        if !self.can_back() {
            return None;
        }
        self.at -= 1;
        Some(self.current())
    }

    pub fn forward(&mut self) -> Option<&R> {
        if !self.can_forward() {
            return None;
        }
        self.at += 1;
        Some(self.current())
    }

    /// Rotte da indietro-più-lontana a corrente (per un menu «cronologia»), con l'indice della corrente.
    pub fn routes(&self) -> (impl Iterator<Item = &R>, usize) {
        (self.stack.iter(), self.at)
    }

    pub fn len(&self) -> usize {
        self.stack.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::NavHistory;

    #[test]
    fn starts_on_the_given_route_with_nowhere_to_go() {
        let h = NavHistory::new("oggi");
        assert_eq!(*h.current(), "oggi");
        assert!(!h.can_back() && !h.can_forward());
    }

    #[test]
    fn push_back_forward_walk_the_stack() {
        let mut h = NavHistory::new("a");
        h.push("b");
        h.push("c");
        assert_eq!(h.back(), Some(&"b"));
        assert_eq!(h.back(), Some(&"a"));
        assert_eq!(h.back(), None);
        assert!(!h.can_back() && h.can_forward());
        assert_eq!(h.forward(), Some(&"b"));
        assert_eq!(h.forward(), Some(&"c"));
        assert_eq!(h.forward(), None);
        assert!(h.can_back() && !h.can_forward());
    }

    #[test]
    fn push_after_back_drops_the_forward_branch() {
        let mut h = NavHistory::new("a");
        h.push("b");
        h.push("c");
        h.back();
        h.back();
        assert!(h.push("d"));
        assert!(!h.can_forward());
        assert_eq!(h.routes().0.copied().collect::<Vec<_>>(), ["a", "d"]);
        assert_eq!(h.back(), Some(&"a"));
        assert_eq!(h.forward(), Some(&"d"));
    }

    #[test]
    fn same_route_is_not_duplicated() {
        let mut h = NavHistory::new("a");
        assert!(!h.push("a"));
        h.push("b");
        assert!(!h.push("b"));
        assert_eq!(h.len(), 2);
        // Dopo un indietro, la stessa rotta della corrente non cancella l'avanti.
        h.back();
        assert!(!h.push("a"));
        assert!(h.can_forward());
    }

    #[test]
    fn replace_keeps_both_directions() {
        let mut h = NavHistory::new("a");
        h.push("b");
        h.push("c");
        h.back();
        h.replace("b2");
        assert_eq!(*h.current(), "b2");
        assert!(h.can_back() && h.can_forward());
        assert_eq!(h.forward(), Some(&"c"));
        assert_eq!(h.back(), Some(&"b2"));
        assert_eq!(h.back(), Some(&"a"));
    }

    #[test]
    fn replace_on_a_single_route() {
        let mut h = NavHistory::new("a");
        h.replace("z");
        assert_eq!(*h.current(), "z");
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn depth_cap_drops_the_oldest() {
        let mut h = NavHistory::with_depth(0, 3);
        for i in 1..=5 {
            h.push(i);
        }
        assert_eq!(h.len(), 3);
        assert_eq!(h.routes().0.copied().collect::<Vec<_>>(), [3, 4, 5]);
        assert_eq!(*h.current(), 5);
        assert_eq!(h.back(), Some(&4));
        assert_eq!(h.back(), Some(&3));
        assert_eq!(h.back(), None);
    }

    #[test]
    fn depth_cap_in_the_middle_keeps_current_valid() {
        let mut h = NavHistory::with_depth(0, 3);
        h.push(1);
        h.push(2);
        h.back();
        h.push(9); // stack [0,1,9]
        assert_eq!(h.routes().0.copied().collect::<Vec<_>>(), [0, 1, 9]);
        h.push(10); // oltre il tetto: via lo 0
        assert_eq!(h.routes().0.copied().collect::<Vec<_>>(), [1, 9, 10]);
        assert_eq!(*h.current(), 10);
    }

    #[test]
    fn depth_zero_is_clamped_to_one() {
        let mut h = NavHistory::with_depth("a", 0);
        h.push("b");
        assert_eq!((h.len(), *h.current()), (1, "b"));
        assert!(!h.can_back());
    }

    #[test]
    fn works_with_non_copy_routes() {
        #[derive(Clone, PartialEq, Debug)]
        enum Route { Home, Subject(String) }
        let mut h = NavHistory::new(Route::Home);
        h.push(Route::Subject("an1".into()));
        assert_eq!(h.back(), Some(&Route::Home));
        assert_eq!(h.forward(), Some(&Route::Subject("an1".into())));
    }
}
