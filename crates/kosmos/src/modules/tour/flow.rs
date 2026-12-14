//! Macchina degli stati del tour: passo corrente, attivo o no, e l'evento che ogni mossa produce.

/// Cosa è successo al tour; l'app decide se ricordarlo (il `Tour` non salva niente).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TourEvent {
    /// Avanti sull'ultimo passo.
    Finished,
    /// Salta / Esc, al passo indicato.
    Skipped(usize),
    /// Il passo mostrato è cambiato (anche all'avvio: `StepChanged(0)`).
    StepChanged(usize),
}

#[derive(Debug)]
pub(crate) struct Flow {
    len: usize,
    at: usize,
    active: bool,
}

impl Flow {
    pub(crate) fn new(len: usize) -> Self {
        Self { len, at: 0, active: false }
    }

    pub(crate) fn is_active(&self) -> bool {
        self.active
    }

    pub(crate) fn at(&self) -> usize {
        self.at
    }

    /// Dal primo passo; un tour senza passi non parte.
    pub(crate) fn start(&mut self) -> Option<TourEvent> {
        if self.len == 0 {
            return None;
        }
        self.active = true;
        self.at = 0;
        Some(TourEvent::StepChanged(0))
    }

    /// Chiude senza eventi (lo decide l'app).
    pub(crate) fn stop(&mut self) {
        self.active = false;
    }

    pub(crate) fn next(&mut self) -> Option<TourEvent> {
        if !self.active {
            return None;
        }
        if self.at + 1 >= self.len {
            self.active = false;
            return Some(TourEvent::Finished);
        }
        self.at += 1;
        Some(TourEvent::StepChanged(self.at))
    }

    pub(crate) fn prev(&mut self) -> Option<TourEvent> {
        if !self.active || self.at == 0 {
            return None;
        }
        self.at -= 1;
        Some(TourEvent::StepChanged(self.at))
    }

    pub(crate) fn skip(&mut self) -> Option<TourEvent> {
        if !self.active {
            return None;
        }
        self.active = false;
        Some(TourEvent::Skipped(self.at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avanti_percorre_i_passi_e_l_ultimo_chiude_con_finished() {
        let mut f = Flow::new(3);
        assert_eq!(f.next(), None, "da fermo non succede niente");
        assert_eq!(f.start(), Some(TourEvent::StepChanged(0)));
        assert_eq!(f.next(), Some(TourEvent::StepChanged(1)));
        assert_eq!(f.next(), Some(TourEvent::StepChanged(2)));
        assert_eq!(f.next(), Some(TourEvent::Finished));
        assert!(!f.is_active());
        assert_eq!(f.next(), None);
    }

    #[test]
    fn indietro_si_ferma_al_primo_e_salta_riporta_il_passo() {
        let mut f = Flow::new(3);
        f.start();
        assert_eq!(f.prev(), None, "al primo passo Indietro non fa niente");
        f.next();
        f.next();
        assert_eq!(f.prev(), Some(TourEvent::StepChanged(1)));
        assert_eq!(f.skip(), Some(TourEvent::Skipped(1)));
        assert!(!f.is_active());
        assert_eq!(f.skip(), None, "una seconda Esc non emette di nuovo");
    }

    #[test]
    fn un_tour_senza_passi_non_parte_e_si_puo_riavviare_dall_inizio() {
        let mut vuoto = Flow::new(0);
        assert_eq!(vuoto.start(), None);
        assert!(!vuoto.is_active());
        let mut f = Flow::new(2);
        f.start();
        f.next();
        f.skip();
        assert_eq!(f.start(), Some(TourEvent::StepChanged(0)));
        assert_eq!(f.at(), 0);
    }

    #[test]
    fn un_tour_di_un_solo_passo_finisce_al_primo_avanti() {
        let mut f = Flow::new(1);
        f.start();
        assert_eq!(f.next(), Some(TourEvent::Finished));
    }
}
