//! Il controllore di un trascinamento su un asse: numeri e tempo del chiamante, niente eventi.

use std::time::{Duration, Instant};

use super::physics::{Spring, VelocityTracker, pick_stop, rubber_band, rubber_band_inverse};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Posato sull'arresto corrente.
    Rest,
    /// In mano: `raw` è dov'era il dito alla presa (senza elastico), `at` la posizione mostrata.
    Held { raw: f32, at: f32, moved: bool },
    Settling(Spring),
}

/// Posizione di un contenitore fra arresti crescenti (`stops`, px). In mano segue il dito 1:1, con l'elastico oltre gli
/// estremi; lasciato va all'arresto scelto da posizione e velocità, con una molla che si può riprendere a metà.
///
/// Un numero esterno (0-1, [`drive`](Self::drive)) lo muove come il dito: stessa velocità stimata, stesso rilascio.
#[derive(Clone, Debug)]
pub struct AxisDrag {
    stops: Vec<f32>,
    dimension: f32,
    settle: Duration,
    one_step: bool,
    hard_min: bool,
    must_reach: bool,
    current: usize,
    phase: Phase,
    tracker: VelocityTracker,
}

impl AxisDrag {
    /// Fermo sull'arresto `current`; la geometria la dà [`layout`](Self::layout).
    pub fn new(current: usize) -> Self {
        Self { stops: Vec::new(), dimension: 0., settle: Duration::ZERO, one_step: false, hard_min: false, must_reach: false, current, phase: Phase::Rest, tracker: VelocityTracker::default() }
    }

    /// Un rilascio sposta al più di un arresto (pagine).
    pub fn one_step(mut self) -> Self {
        self.one_step = true;
        self
    }

    /// Sotto il primo arresto non si va, nemmeno con l'elastico (foglio chiuso, lista in cima).
    pub fn hard_min(mut self) -> Self {
        self.hard_min = true;
        self
    }

    /// Un arresto vale solo se il dito c'è arrivato: né la vicinanza né un lancio bastano (tirare per aggiornare).
    pub fn must_reach(mut self) -> Self {
        self.must_reach = true;
        self
    }

    /// Arresti crescenti, misura del contenitore (corsa massima dell'elastico) e durata della molla. Si chiama a ogni
    /// disegno; se gli arresti cambiano durante una corsa la molla riparte da dov'è verso il nuovo punto.
    pub fn layout(&mut self, stops: &[f32], dimension: f32, settle: Duration, now: Instant) {
        self.dimension = dimension;
        self.settle = settle;
        if self.stops == stops {
            return;
        }
        let (position, velocity) = (self.position(now), self.velocity(now));
        self.stops.clear();
        self.stops.extend_from_slice(stops);
        self.current = self.current.min(self.stops.len().saturating_sub(1));
        if matches!(self.phase, Phase::Settling(_)) {
            self.phase = Phase::Settling(Spring::new(position, velocity, self.stop(self.current), settle, now));
        }
    }

    fn stop(&self, ix: usize) -> f32 {
        self.stops.get(ix).copied().unwrap_or(0.)
    }

    fn limits(&self) -> (f32, f32) {
        (self.stop(0), self.stops.last().copied().unwrap_or(0.))
    }

    /// Arresto su cui è posato o verso cui va.
    pub fn current(&self) -> usize {
        self.current
    }

    pub fn held(&self) -> bool {
        matches!(self.phase, Phase::Held { .. })
    }

    /// Una molla è in corsa.
    pub fn settling(&self, now: Instant) -> bool {
        matches!(self.phase, Phase::Settling(s) if !s.done(now))
    }

    pub fn position(&self, now: Instant) -> f32 {
        match self.phase {
            Phase::Rest => self.stop(self.current),
            Phase::Held { at, .. } => at,
            Phase::Settling(s) if s.done(now) => s.target(),
            // Un lancio contro il fine corsa rigido non mostra nulla oltre.
            Phase::Settling(s) if self.hard_min => s.position(now).max(self.stop(0)),
            Phase::Settling(s) => s.position(now),
        }
    }

    pub fn velocity(&self, now: Instant) -> f32 {
        match self.phase {
            Phase::Rest => 0.,
            Phase::Held { .. } => self.tracker.velocity(now),
            Phase::Settling(s) if s.done(now) => 0.,
            Phase::Settling(s) => s.velocity(now),
        }
    }

    /// Posizione fra il primo (0) e l'ultimo arresto (1); fuori da 0-1 con l'elastico.
    pub fn progress(&self, now: Instant) -> f32 {
        let (min, max) = self.limits();
        if max > min { (self.position(now) - min) / (max - min) } else { 0. }
    }

    /// Il dito tocca: il contenitore si ferma dov'è, anche a metà di una corsa.
    pub fn grab(&mut self, now: Instant) {
        let at = self.position(now);
        let (min, max) = self.limits();
        self.phase = Phase::Held { raw: rubber_band_inverse(at, min, max, self.dimension), at, moved: false };
        self.tracker.clear();
        self.tracker.push(now, at);
    }

    /// Il dito è a `offset` px dal punto di presa (totale, non incremento), nel verso crescente degli arresti.
    pub fn drag(&mut self, offset: f32, now: Instant) {
        let (min, max) = self.limits();
        let Phase::Held { raw, at, moved } = &mut self.phase else { return };
        let to = rubber_band(*raw + offset, min, max, self.dimension);
        *at = if self.hard_min { to.max(min) } else { to };
        *moved = *moved || offset != 0.;
        self.tracker.push(now, *at);
    }

    /// Il numero esterno dice dove stare (0 = primo arresto, 1 = ultimo): lo stesso effetto di [`drag`](Self::drag).
    pub fn drive(&mut self, progress: f32, now: Instant) {
        if !self.held() {
            self.grab(now);
        }
        let (min, max) = self.limits();
        let to = min + (max - min) * progress.clamp(0., 1.);
        if let Phase::Held { raw, at, moved } = &mut self.phase {
            if *at != to {
                self.tracker.push(now, to);
            }
            (*raw, *at, *moved) = (to, to, true);
        }
    }

    /// Lasciato: sceglie l'arresto e ci va dalla velocità del dito. Un tocco che non ha mosso nulla riprende la corsa di
    /// prima. Con `animate` falso (movimento ridotto) è subito arrivato. Restituisce l'arresto scelto.
    pub fn release(&mut self, animate: bool, now: Instant) -> usize {
        let Phase::Held { at, moved, .. } = self.phase else { return self.current };
        let mut to = self.current;
        if moved {
            to = if self.must_reach { self.stops.iter().rposition(|s| *s <= at).unwrap_or(0) } else { pick_stop(&self.stops, at, self.tracker.velocity(now)) };
            if self.one_step {
                to = to.clamp(self.current.saturating_sub(1), self.current + 1);
            }
        }
        self.settle_to(to, animate, now);
        self.current
    }

    /// Va all'arresto `ix` da posizione e velocità correnti (anche a metà di un'altra corsa o dalla mano).
    pub fn settle_to(&mut self, ix: usize, animate: bool, now: Instant) {
        let (position, velocity) = (self.position(now), self.velocity(now));
        self.current = ix.min(self.stops.len().saturating_sub(1));
        let spring = Spring::new(position, velocity, self.stop(self.current), self.settle, now);
        self.phase = if animate && !spring.done(now) { Phase::Settling(spring) } else { Phase::Rest };
    }

    /// Chiude la corsa se è arrivata; vero se serve un altro fotogramma.
    pub fn tick(&mut self, now: Instant) -> bool {
        match self.phase {
            Phase::Settling(s) if s.done(now) => {
                self.phase = Phase::Rest;
                false
            }
            Phase::Settling(_) => true,
            Phase::Rest | Phase::Held { .. } => false,
        }
    }
}
