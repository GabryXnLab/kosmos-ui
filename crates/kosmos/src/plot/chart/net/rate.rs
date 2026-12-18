//! Velocità misurata di un collegamento e aspetto che ne deriva: densità e velocità delle particelle, spessore.
//! Senza misura (`None`) nessun movimento: l'arco resta com'è (ignoto, `fg3`). Una misura di zero byte/s è «misurato,
//! niente traffico»: ferma, non ignota. Usato da `NetEdge::rate` e dai diagrammi `LinkDiagram` e `PacketFlow`.

/// Particelle al più su un collegamento: oltre, sembra una linea piena e costa senza dire di più.
pub const MAX_PARTICLES: usize = 6;

/// Byte al secondo misurati nei due versi (`rx` verso chi riceve, `tx` verso chi trasmette).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkRate {
    pub rx_bps: f64,
    pub tx_bps: f64,
}

impl LinkRate {
    pub fn new(rx_bps: f64, tx_bps: f64) -> Self {
        Self { rx_bps, tx_bps }
    }

    /// Somma dei due versi; un valore non finito o negativo vale 0.
    pub fn total(&self) -> f64 {
        let ok = |v: f64| if v.is_finite() { v.max(0.) } else { 0. };
        ok(self.rx_bps) + ok(self.tx_bps)
    }
}

/// Aspetto di un collegamento misurato.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkLook {
    /// Spessore in px alla scala 1.
    pub width: f32,
    /// Particelle in viaggio (0 = ferma).
    pub particles: usize,
    /// Frazione del collegamento percorsa in un secondo.
    pub speed: f32,
}

impl LinkLook {
    pub const STILL: LinkLook = LinkLook { width: 1., particles: 0, speed: 0. };

    /// Dalla misura: `None` o nessun traffico = ferma; altrimenti densità, velocità e spessore crescono con il logaritmo.
    pub fn of(rate: Option<LinkRate>) -> Self {
        let Some(r) = rate else { return Self::STILL };
        let bps = r.total() as f32;
        if bps < 1. {
            return Self { width: 1.2, ..Self::STILL };
        }
        let mag = bps.log10();
        Self {
            width: (1.2 + mag * 0.3).min(4.),
            particles: ((mag / 1.5).ceil() as usize).clamp(1, MAX_PARTICLES),
            speed: (0.12 + mag * 0.07).clamp(0.12, 0.9),
        }
    }

    /// Posizioni (0 = partenza, 1 = arrivo) delle particelle al tempo `t` secondi: equidistanti. Con `t` = 0 (movimento
    /// ridotto) restano ferme a metà del loro tratto.
    pub fn offsets(&self, t: f32) -> impl Iterator<Item = f32> + '_ {
        let n = self.particles;
        (0..n).map(move |k| (t * self.speed + (k as f32 + 0.5) / n as f32).rem_euclid(1.))
    }
}

/// Impulsi in viaggio su un arco di `NetGraph`: quanti e, se la velocità viene da una misura, quanto corrono.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flow {
    pub link: u32,
    pub pulses: usize,
    /// Frazione dell'arco al secondo; `None` = il passo comune dei flussi senza misura (`NetEdge::flow`).
    pub speed: Option<f32>,
}

impl Flow {
    /// Il flusso che un arco chiede: nessuno se è «giù», o se la misura è ignota o senza traffico.
    pub fn of(link: u32, e: &super::model::NetEdge) -> Option<Self> {
        if e.down {
            return None;
        }
        if e.rate.is_some() {
            let l = LinkLook::of(e.rate);
            return (l.particles > 0).then_some(Self { link, pulses: l.particles, speed: Some(l.speed) });
        }
        e.flow.map(|k| Self { link, pulses: super::paint_flow::pulses(k), speed: None })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rate(bps: f64) -> Option<LinkRate> {
        Some(LinkRate::new(bps, 0.))
    }

    #[test]
    fn unmeasured_does_not_move() {
        let l = LinkLook::of(None);
        assert_eq!(l.particles, 0);
        assert_eq!(l.offsets(3.).count(), 0);
    }

    #[test]
    fn measured_zero_or_garbage_is_still_but_not_unknown() {
        assert_eq!(LinkLook::of(rate(0.)).particles, 0);
        assert_eq!(LinkLook::of(rate(0.)).width, 1.2);
        assert_eq!(LinkLook::of(rate(f64::NAN)).particles, 0);
        assert_eq!(LinkLook::of(rate(-5.)).particles, 0);
    }

    #[test]
    fn density_and_speed_follow_the_measure_and_are_capped() {
        let (slow, fast) = (LinkLook::of(rate(2_000.)), LinkLook::of(rate(50_000_000.)));
        assert!(slow.particles >= 1 && fast.particles > slow.particles);
        assert!(fast.speed > slow.speed && fast.width > slow.width);
        assert_eq!(LinkLook::of(rate(1e30)).particles, MAX_PARTICLES);
        assert!(LinkLook::of(rate(1e30)).width <= 4.);
        let sum = LinkLook::of(Some(LinkRate::new(1_000., 1_000.)));
        assert_eq!(sum, LinkLook::of(rate(2_000.)));
    }

    #[test]
    fn edges_flow_only_with_a_measured_rate_and_never_when_down() {
        use super::super::model::NetEdge;
        let e = NetEdge::new("a", "b");
        assert_eq!(Flow::of(0, &e), None);
        assert_eq!(Flow::of(0, &e.clone().rate(None)), None);
        assert_eq!(Flow::of(0, &e.clone().rate(LinkRate::new(0., 0.))), None);
        let f = Flow::of(3, &e.clone().rate(LinkRate::new(1e6, 0.))).expect("misurato");
        assert!(f.pulses >= 1 && f.speed.is_some() && f.link == 3);
        assert_eq!(Flow::of(0, &e.clone().flow(1.).down(true)), None);
        assert_eq!(Flow::of(0, &e.clone().flow(1.)).map(|f| (f.pulses, f.speed)), Some((3, None)));
        // la misura vince sul flusso nominale: una misura ignota non lo lascia muovere
        assert_eq!(Flow::of(0, &e.clone().flow(1.).rate(LinkRate::new(0., 0.))), None);
    }

    #[test]
    fn offsets_are_even_and_advance_with_time() {
        let l = LinkLook::of(rate(1e6));
        let a: Vec<f32> = l.offsets(0.).collect();
        assert!(a.iter().all(|x| (0. ..1.).contains(x)));
        assert!((a[1] - a[0] - 1. / a.len() as f32).abs() < 1e-5);
        assert_ne!(a, l.offsets(1.).collect::<Vec<_>>());
    }
}
