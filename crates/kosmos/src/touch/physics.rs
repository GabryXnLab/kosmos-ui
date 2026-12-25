//! Fisica del trascinamento, senza GPUI né orologio: posizioni in pixel, velocità in px/s, `Instant` dal chiamante.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Finestra dei campioni su cui si stima la velocità, in secondi.
const WINDOW_S: f32 = 0.1;
/// Senza campioni da più di così il dito era fermo.
const STOPPED_S: f32 = 0.04;
/// Campioni più vicini di così sono lo stesso istante (presa e recupero della soglia nello stesso evento): vale l'ultimo.
const SAME_S: f32 = 0.001;
const MAX_SAMPLES: usize = 20;
/// Pulsazione × durata della molla: a fine durata lo scarto residuo è sotto lo 0,5% (come `components::spring`).
const DECAY: f32 = 8.;
/// Oltre questa pulsazione la molla è un salto: evita infiniti quando lo scarto è quasi nullo.
const MAX_OMEGA: f32 = 1e4;
/// Sotto queste soglie (px, px/s) il movimento non si vede più: la molla è arrivata.
const REST_PX: f32 = 0.5;
const REST_V: f32 = 20.;
/// Velocità oltre cui il rilascio è un lancio e va almeno all'arresto successivo nel suo verso.
pub const FLING: f32 = 400.;
/// Quanto lontano porta un lancio: secondi di corsa alla velocità di rilascio.
const PROJECT_S: f32 = 0.1;
/// Cedevolezza dell'elastico: frazione del movimento del dito appena oltre il limite.
const GIVE: f32 = 0.55;

/// Velocità del dito dai suoi ultimi campioni.
#[derive(Clone, Debug, Default)]
pub struct VelocityTracker {
    samples: VecDeque<(Instant, f32)>,
}

impl VelocityTracker {
    pub fn clear(&mut self) {
        self.samples.clear();
    }

    pub fn push(&mut self, now: Instant, position: f32) {
        if let Some(last) = self.samples.back_mut().filter(|(at, _)| now.saturating_duration_since(*at).as_secs_f32() < SAME_S) {
            last.1 = position;
            return;
        }
        if self.samples.len() == MAX_SAMPLES {
            self.samples.pop_front();
        }
        self.samples.push_back((now, position));
    }

    /// Pendenza ai minimi quadrati dei campioni recenti; zero se il dito si è fermato prima di `now`. Una pausa in mezzo
    /// alla finestra separa i movimenti: conta solo l'ultimo.
    pub fn velocity(&self, now: Instant) -> f32 {
        let Some(&(last, origin)) = self.samples.back() else { return 0. };
        if now.saturating_duration_since(last).as_secs_f32() > STOPPED_S {
            return 0.;
        }
        let (mut n, mut st, mut sx, mut stt, mut stx) = (0., 0., 0., 0., 0.);
        let mut newer = last;
        for &(at, x) in self.samples.iter().rev() {
            let t = -last.saturating_duration_since(at).as_secs_f32();
            if -t > WINDOW_S || newer.saturating_duration_since(at).as_secs_f32() > STOPPED_S {
                break;
            }
            newer = at;
            let x = x - origin;
            n += 1.;
            st += t;
            sx += x;
            stt += t * t;
            stx += t * x;
        }
        let det = n * stt - st * st;
        if det <= f32::EPSILON { 0. } else { (n * stx - st * sx) / det }
    }
}

/// Molla analitica a smorzamento critico da posizione e velocità date verso `target`. Si interrompe in ogni istante:
/// `position(now)` e `velocity(now)` sono le condizioni iniziali della successiva.
///
/// Una velocità verso la meta non la fa superare: se è troppa per la durata chiesta la molla si irrigidisce quanto basta.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    target: f32,
    offset: f32,
    slope: f32,
    omega: f32,
    start: Instant,
}

impl Spring {
    /// `settle` è la durata di una corsa da fermo (`Motion::slow`).
    pub fn new(from: f32, velocity: f32, target: f32, settle: Duration, now: Instant) -> Self {
        let offset = from - target;
        let mut omega = DECAY / settle.as_secs_f32().max(DECAY / MAX_OMEGA);
        if offset * velocity < 0. {
            omega = omega.max((velocity / offset).abs()).min(MAX_OMEGA);
        }
        Self { target, offset, slope: velocity + omega * offset, omega, start: now }
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    fn at(&self, now: Instant) -> (f32, f32) {
        let t = now.saturating_duration_since(self.start).as_secs_f32();
        let decay = (-self.omega * t).exp();
        let x = (self.offset + self.slope * t) * decay;
        (x, self.slope * decay - self.omega * x)
    }

    pub fn position(&self, now: Instant) -> f32 {
        self.target + self.at(now).0
    }

    pub fn velocity(&self, now: Instant) -> f32 {
        self.at(now).1
    }

    /// Arrivata: resta meno di mezzo pixel e non si muove più in modo visibile.
    pub fn done(&self, now: Instant) -> bool {
        let (x, v) = self.at(now);
        x.abs() < REST_PX && v.abs() < REST_V
    }
}

/// Posizione visibile di un dito a `raw`: dentro `min..=max` è la stessa, fuori cede sempre meno e non supera mai `dimension`.
pub fn rubber_band(raw: f32, min: f32, max: f32, dimension: f32) -> f32 {
    let limit = raw.clamp(min, max);
    let over = raw - limit;
    if over == 0. || dimension <= 0. {
        return limit;
    }
    limit + over.signum() * dimension * (1. - 1. / (over.abs() * GIVE / dimension + 1.))
}

/// L'inverso di [`rubber_band`]: dove sarebbe il dito, per afferrare senza salti un contenitore già oltre il limite.
pub fn rubber_band_inverse(shown: f32, min: f32, max: f32, dimension: f32) -> f32 {
    let limit = shown.clamp(min, max);
    let over = shown - limit;
    if over == 0. || dimension <= 0. {
        return limit;
    }
    let part = (over.abs() / dimension).min(0.99);
    limit + over.signum() * dimension * part / (GIVE * (1. - part))
}

/// Indice dell'arresto (`stops` crescenti) dove posarsi: il più vicino al punto in cui porta la velocità; un lancio va
/// almeno al primo arresto nel suo verso. Zero se non ci sono arresti.
pub fn pick_stop(stops: &[f32], position: f32, velocity: f32) -> usize {
    let nearest = |to: f32| {
        let by_distance = |a: &(usize, &f32), b: &(usize, &f32)| (a.1 - to).abs().total_cmp(&(b.1 - to).abs());
        stops.iter().enumerate().min_by(by_distance).map_or(0, |(i, _)| i)
    };
    let landing = nearest(position + velocity * PROJECT_S);
    let last = stops.len().saturating_sub(1);
    if velocity >= FLING {
        landing.max(stops.iter().position(|s| *s > position).unwrap_or(last))
    } else if velocity <= -FLING {
        landing.min(stops.iter().rposition(|s| *s < position).unwrap_or(0))
    } else {
        landing
    }
}
