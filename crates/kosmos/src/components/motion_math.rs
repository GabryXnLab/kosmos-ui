//! Logica pura del movimento: interpolazione, molla, cascata e conteggio. Niente GPUI né orologio: gli elementi
//! passano il tempo trascorso e `reduce` (movimento ridotto), così tutto si prova con numeri.

use std::time::Duration;

use super::eased;
use crate::Easing;
use crate::tokens::STAGGER_MAX;

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Ritardo dell'elemento `index` in una cascata: `index · step`, fermo all'indice `STAGGER_MAX`.
pub fn stagger_delay(index: usize, step: Duration) -> Duration {
    step * index.min(STAGGER_MAX) as u32
}

/// Avanzamento (0-1) di un ingresso dopo `elapsed`, con `delay` di attesa e `dur` di corsa. Con `reduce` è subito 1.
pub fn enter_progress(elapsed: Duration, delay: Duration, dur: Duration, easing: Easing, reduce: bool) -> f32 {
    if reduce {
        return 1.;
    }
    eased(elapsed.saturating_sub(delay), dur, easing)
}

/// L'ingresso è finito: niente più fotogrammi da chiedere.
pub fn enter_done(elapsed: Duration, delay: Duration, dur: Duration, reduce: bool) -> bool {
    reduce || elapsed >= delay + dur
}

/// Velocità di decadimento (ζ·ω₀) della molla: a t = 1 lo scarto residuo è sotto lo 0,5%.
const DECAY: f32 = 8.;

/// Molla normalizzata: posizione (0 → 1) al tempo normalizzato `t` (0-1). `bounce` 0 = smorzamento critico (mai oltre 1);
/// `bounce` > 0 = sotto-smorzata (ζ = 1 − 2·bounce, minimo 0,2): sorpassa 1 e si posa. A `t ≥ 1` vale esattamente 1.
pub fn spring(t: f32, bounce: f32) -> f32 {
    let t = t.clamp(0., 1.);
    if t >= 1. {
        return 1.;
    }
    let zeta = (1. - 2. * bounce).clamp(0.2, 1.);
    if zeta >= 1. {
        return 1. - (1. + DECAY * t) * (-DECAY * t).exp();
    }
    let w0 = DECAY / zeta;
    let wd = w0 * (1. - zeta * zeta).sqrt();
    1. - (-DECAY * t).exp() * ((wd * t).cos() + DECAY / wd * (wd * t).sin())
}

/// Valore di un numero che conta: da `from` a `to` dopo `elapsed` su `dur`.
pub fn count_at(from: f64, to: f64, elapsed: Duration, dur: Duration, easing: Easing, reduce: bool) -> f64 {
    let p = if reduce { 1. } else { eased(elapsed, dur, easing) };
    if p >= 1. { to } else { from + (to - from) * f64::from(p) }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    #[test]
    fn lerp_hits_ends() {
        assert_eq!(lerp(2., 6., 0.), 2.);
        assert_eq!(lerp(2., 6., 1.), 6.);
        assert_eq!(lerp(2., 6., 0.5), 4.);
    }

    #[test]
    fn stagger_delays_grow_by_step_and_stop_at_the_cap() {
        assert_eq!(stagger_delay(0, MS(40)), Duration::ZERO);
        assert_eq!(stagger_delay(3, MS(40)), MS(120));
        assert_eq!(stagger_delay(STAGGER_MAX, MS(40)), stagger_delay(STAGGER_MAX + 50, MS(40)));
    }

    #[test]
    fn enter_waits_for_its_delay_then_runs() {
        let (d, dur) = (MS(80), MS(400));
        assert_eq!(enter_progress(MS(79), d, dur, Easing::EaseOut, false), 0.);
        assert!(enter_progress(MS(200), d, dur, Easing::EaseOut, false) > 0.);
        assert_eq!(enter_progress(MS(480), d, dur, Easing::EaseOut, false), 1.);
        assert!(!enter_done(MS(479), d, dur, false));
        assert!(enter_done(MS(480), d, dur, false));
    }

    #[test]
    fn reduced_motion_is_the_final_value_at_once() {
        assert_eq!(enter_progress(Duration::ZERO, MS(300), MS(400), Easing::Spring, true), 1.);
        assert!(enter_done(Duration::ZERO, MS(300), MS(400), true));
        assert_eq!(count_at(1., 9., Duration::ZERO, MS(400), Easing::EaseOut, true), 9.);
    }

    #[test]
    fn critical_spring_is_monotonic_and_never_passes_one() {
        let mut prev = 0.;
        for i in 0..=1000 {
            let v = spring(i as f32 / 1000., 0.);
            assert!(v >= prev - 1e-6 && v <= 1. + 1e-6, "t={i}: {v}");
            prev = v;
        }
        assert_eq!(spring(0., 0.), 0.);
        assert_eq!(spring(1., 0.), 1.);
    }

    #[test]
    fn bouncy_spring_overshoots_a_little_and_settles() {
        let peak = (0..=1000).map(|i| spring(i as f32 / 1000., 0.15)).fold(0., f32::max);
        assert!(peak > 1.01 && peak < 1.1, "picco {peak}");
        assert!((spring(0.99, 0.15) - 1.).abs() < 0.01);
        assert!((spring(0.99, 0.) - 1.).abs() < 0.01);
        // Nessuna oscillazione fuori soglia nella coda: dopo il picco resta entro il 2% di 1.
        assert!((600..=1000).all(|i| (spring(i as f32 / 1000., 0.15) - 1.).abs() < 0.02));
    }

    #[test]
    fn count_goes_from_old_to_new_and_lands_exactly() {
        assert_eq!(count_at(10., 20., Duration::ZERO, MS(400), Easing::EaseOut, false), 10.);
        let mid = count_at(10., 20., MS(100), MS(400), Easing::EaseOut, false);
        assert!(mid > 10. && mid < 20.);
        assert_eq!(count_at(10., 20., MS(400), MS(400), Easing::EaseOut, false), 20.);
        assert_eq!(count_at(20., 10., MS(900), MS(400), Easing::EaseOut, false), 10.);
    }
}
