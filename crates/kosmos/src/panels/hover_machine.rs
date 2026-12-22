use std::time::Duration;

/// Dove si trova il puntatore rispetto a una `HoverCard`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Trigger,
    Content,
}

/// Cosa deve succedere quando scade un timer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    Open,
    Close,
}

/// Un timer da armare: allo scadere (dopo `Delay`) si chiama [`HoverMachine::fire`] con questo valore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Armed {
    pub epoch: u64,
    pub timer: Timer,
}

/// Le attese di una `HoverCard`, prese dai token `Motion`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delays {
    pub open: Duration,
    pub close: Duration,
}

impl Armed {
    pub fn after(self, d: Delays) -> Duration {
        match self.timer {
            Timer::Open => d.open,
            Timer::Close => d.close,
        }
    }
}

/// Macchina a stati pura dei ritardi: nessun orologio, nessun GPUI. Ogni movimento del puntatore invalida i timer
/// in corso (`epoch`) e ne arma al più uno; allo scadere conta solo se l'epoca è ancora quella.
/// Si apre dopo una sosta sull'innesco o sulla scheda; si chiude quando il puntatore è fuori da entrambi.
#[derive(Clone, Debug, Default)]
pub struct HoverMachine {
    open: bool,
    over_trigger: bool,
    over_content: bool,
    epoch: u64,
}

impl HoverMachine {
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn hovered(&self) -> bool {
        self.over_trigger || self.over_content
    }

    /// Il puntatore entra (`inside`) o esce da una zona.
    pub fn pointer(&mut self, zone: Zone, inside: bool) -> Option<Armed> {
        match zone {
            Zone::Trigger => self.over_trigger = inside,
            Zone::Content => self.over_content = inside,
        }
        self.epoch += 1;
        let timer = match (self.hovered(), self.open) {
            (true, false) => Timer::Open,
            (false, true) => Timer::Close,
            _ => return None,
        };
        Some(Armed { epoch: self.epoch, timer })
    }

    /// Scade un timer; `true` se la scheda ha cambiato stato.
    pub fn fire(&mut self, armed: Armed) -> bool {
        if armed.epoch != self.epoch {
            return false;
        }
        let target = armed.timer == Timer::Open;
        let changed = self.hovered() == target && self.open != target;
        if changed {
            self.open = target;
        }
        changed
    }

    /// Esc: chiude subito e annulla i timer (il puntatore deve uscire e rientrare per riaprirla).
    pub fn escape(&mut self) -> bool {
        self.epoch += 1;
        // La scheda si smonta: la sua uscita del puntatore non arriva più.
        self.over_content = false;
        std::mem::replace(&mut self.open, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_it(m: &mut HoverMachine) {
        let a = m.pointer(Zone::Trigger, true).unwrap();
        assert_eq!(a.timer, Timer::Open);
        assert!(m.fire(a));
    }

    #[test]
    fn opens_only_after_the_delay_fires() {
        let mut m = HoverMachine::default();
        let a = m.pointer(Zone::Trigger, true).unwrap();
        assert!(!m.is_open());
        assert!(m.fire(a) && m.is_open());
    }

    #[test]
    fn leaving_before_the_open_delay_cancels() {
        let mut m = HoverMachine::default();
        let a = m.pointer(Zone::Trigger, true).unwrap();
        assert_eq!(m.pointer(Zone::Trigger, false), None);
        assert!(!m.fire(a) && !m.is_open());
    }

    #[test]
    fn closes_after_the_close_delay() {
        let mut m = HoverMachine::default();
        open_it(&mut m);
        let c = m.pointer(Zone::Trigger, false).unwrap();
        assert_eq!(c.timer, Timer::Close);
        assert!(m.is_open());
        assert!(m.fire(c) && !m.is_open());
    }

    #[test]
    fn crossing_the_gap_to_the_card_keeps_it_open() {
        let mut m = HoverMachine::default();
        open_it(&mut m);
        let c = m.pointer(Zone::Trigger, false).unwrap();
        assert_eq!(m.pointer(Zone::Content, true), None);
        assert!(!m.fire(c) && m.is_open());
        // esce dalla scheda: si chiude
        let c = m.pointer(Zone::Content, false).unwrap();
        assert!(m.fire(c) && !m.is_open());
    }

    #[test]
    fn returning_to_the_trigger_cancels_the_close() {
        let mut m = HoverMachine::default();
        open_it(&mut m);
        let c = m.pointer(Zone::Trigger, false).unwrap();
        assert_eq!(m.pointer(Zone::Trigger, true), None);
        assert!(!m.fire(c) && m.is_open());
    }

    #[test]
    fn escape_closes_at_once_and_stale_timers_do_nothing() {
        let mut m = HoverMachine::default();
        open_it(&mut m);
        assert!(m.escape() && !m.is_open());
        assert!(!m.escape());
        let mut m = HoverMachine::default();
        let a = m.pointer(Zone::Trigger, true).unwrap();
        m.escape();
        assert!(!m.fire(a) && !m.is_open());
    }

    #[test]
    fn delays_pick_the_matching_duration() {
        let d = Delays { open: Duration::from_secs(7), close: Duration::from_secs(3) };
        assert_eq!(Armed { epoch: 0, timer: Timer::Open }.after(d), d.open);
        assert_eq!(Armed { epoch: 0, timer: Timer::Close }.after(d), d.close);
    }

    #[test]
    fn after_escape_over_the_card_the_next_opening_still_closes() {
        let mut m = HoverMachine::default();
        open_it(&mut m);
        m.pointer(Zone::Content, true);
        m.pointer(Zone::Trigger, false);
        assert!(m.escape());
        // La scheda smontata non manda più l'uscita del puntatore.
        open_it(&mut m);
        let c = m.pointer(Zone::Trigger, false).expect("uscendo si arma la chiusura");
        assert!(m.fire(c) && !m.is_open());
    }
}
