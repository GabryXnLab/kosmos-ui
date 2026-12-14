//! Calcolo puro di `Donut`, `RadialBar` e `Gauge`: archi, anelli concentrici, poligoni dei settori e hit-test.
//! Gli angoli sono radianti **orari a partire dalle ore 12**; un arco è `(inizio, fine)` e può superare `TAU`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub type Span = (f32, f32);
pub type Pt = (f32, f32);

/// Tolleranza che evita di chiudere un giro intero su se stesso (l'arco di 360° sparirebbe).
const FULL: f32 = TAU - 1e-3;

/// Archi proporzionali ai valori, in senso orario dalle ore 12. I valori non positivi o ignoti hanno arco vuoto.
/// Con almeno due fette non nulle ognuna cede `gap` radianti (metà per lato) per staccarle; una sola copre il giro.
pub fn slice_spans(values: &[f64], gap: f32) -> Vec<Span> {
    let ok = |v: f64| v.is_finite() && v > 0.;
    let total: f64 = values.iter().copied().filter(|v| ok(*v)).sum();
    let live = values.iter().filter(|v| ok(**v)).count();
    let mut at = 0f32;
    values
        .iter()
        .map(|&v| {
            if !ok(v) || total <= 0. {
                return (at, at);
            }
            let sweep = if live == 1 { FULL } else { (v / total) as f32 * TAU };
            let g = if live > 1 { gap.min(sweep * 0.5) } else { 0. };
            let span = (at + g * 0.5, at + sweep - g * 0.5);
            at += sweep;
            span
        })
        .collect()
}

/// Arco che copre la frazione `frac` (0..1, limitata) di un arco di ampiezza `sweep` che parte da `start`.
pub fn fraction_span(start: f32, sweep: f32, frac: f64) -> Span {
    let f = if frac.is_finite() { frac.clamp(0., 1.) as f32 } else { 0. };
    (start, start + (sweep * f).min(FULL))
}

/// Partenza e ampiezza del quadrante a 270° del `Gauge`: da ore 7:30 a ore 4:30, aperto in basso.
pub const GAUGE_START: f32 = 0.625 * TAU;
pub const GAUGE_SWEEP: f32 = 0.75 * TAU;

/// Spessore e raggi `(interno, esterno)` di `n` anelli concentrici dal più esterno (`outer` px). Lo spessore non supera
/// `max_thickness` e si riduce perché l'anello più interno resti con raggio positivo.
pub fn ring_radii(n: usize, outer: f32, max_thickness: f32) -> (f32, Vec<(f32, f32)>) {
    let n = n.max(1) as f32;
    let t = max_thickness.min(outer / (n * 1.5 + 1.)).max(1.);
    let gap = t * 0.5;
    (t, (0..n as usize).map(|i| (outer - i as f32 * (t + gap) - t, outer - i as f32 * (t + gap))).collect())
}

/// Margine fra l'anello più esterno e il bordo del box: i bordi tondi e l'antialiasing non vengono tagliati.
pub const RING_MARGIN: f32 = 6.;

/// Come `ring_radii`, ma con l'anello esterno rientrato di `RING_MARGIN` dal raggio disponibile.
pub fn ring_radii_inset(n: usize, available: f32, max_thickness: f32) -> (f32, Vec<(f32, f32)>) {
    ring_radii(n, (available - RING_MARGIN).max(4.), max_thickness)
}

/// Raggio del buco centrale che lascia posto al testo del centro.
pub const CENTRE_HOLE: f32 = 28.;
/// Buco minimo che regge ancora un numero e una riga di etichetta.
pub const MIN_CENTRE_HOLE: f32 = 20.;

/// Raggio del buco per un grafico di raggio disponibile `available`: 28 px nei grafici grandi, fino a 20 in quelli piccoli
/// (il 40 % del raggio degli anelli), così il testo del centro resta anche con 4-5 anelli in poco spazio.
pub fn centre_hole(available: f32) -> f32 {
    (((available - RING_MARGIN).max(4.)) * 0.4).clamp(MIN_CENTRE_HOLE, CENTRE_HOLE)
}

/// Spessore minimo di un anello con il buco centrale.
pub const MIN_RING: f32 = 4.;

/// Come `ring_radii_inset`, ma con un buco centrale libero di raggio `hole` (per il testo): lo spessore scende da
/// `max_thickness` fino a `MIN_RING` perché gli anelli stiano fra il buco e il bordo. Il terzo valore dice se il buco
/// resta libero: se nemmeno al minimo ci stanno, gli anelli riempiono tutto e il testo del centro non va disegnato.
pub fn ring_radii_hole(n: usize, available: f32, max_thickness: f32, hole: f32) -> (f32, Vec<(f32, f32)>, bool) {
    let outer = (available - RING_MARGIN).max(4.);
    let k = n.max(1) as f32 * 1.5 - 0.5;
    let t = max_thickness.min((outer - hole) / k).max(MIN_RING);
    let fits = outer - t * k >= hole - 1e-3;
    let (t, radii) = ring_radii(n, outer, t);
    (t, radii, fits)
}

fn segments(span: Span) -> usize {
    (((span.1 - span.0).abs() / TAU) * 96.).ceil().max(2.) as usize
}

fn on_circle(c: Pt, r: f32, a: f32) -> Pt {
    (c.0 + r * a.sin(), c.1 - r * a.cos())
}

/// Poligono chiuso di un settore d'anello (`r_in`..`r_out`) con centro `c`. Con `round` gli estremi sono semicerchi di
/// diametro pari allo spessore (come un tratto con estremi tondi); un giro intero resta un anello senza estremi.
pub fn sector_points(c: Pt, r_in: f32, r_out: f32, span: Span, round: bool) -> Vec<Pt> {
    let n = segments(span);
    let at = |i: usize| span.0 + (span.1 - span.0) * i as f32 / n as f32;
    let mut pts: Vec<Pt> = (0..=n).map(|i| on_circle(c, r_out, at(i))).collect();
    let (h, mid) = ((r_out - r_in) * 0.5, (r_out + r_in) * 0.5);
    let cap = |a: f32, forward: f32, pts: &mut Vec<Pt>| {
        let cc = on_circle(c, mid, a);
        let (u, tau) = ((a.sin(), -a.cos()), (a.cos() * forward, a.sin() * forward));
        for k in 1..8 {
            let th = PI * k as f32 / 8.;
            pts.push((cc.0 + h * (u.0 * th.cos() * forward + tau.0 * th.sin()), cc.1 + h * (u.1 * th.cos() * forward + tau.1 * th.sin())));
        }
    };
    let rounded = round && span.1 - span.0 < FULL - 1e-3;
    if rounded {
        cap(span.1, 1., &mut pts);
    }
    pts.extend((0..=n).rev().map(|i| on_circle(c, r_in, at(i))));
    if rounded {
        cap(span.0, -1., &mut pts);
    }
    pts
}

/// Angolo orario dalle ore 12 di un punto a `(dx, dy)` dal centro (y verso il basso), in `[0, TAU)`.
pub fn angle_of(dx: f32, dy: f32) -> f32 {
    dx.atan2(-dy).rem_euclid(TAU)
}

/// `span` contiene l'angolo `a` (anche per archi oltre `TAU`).
pub fn span_contains(span: Span, a: f32) -> bool {
    (a - span.0).rem_euclid(TAU) <= span.1 - span.0
}

/// Un arco da testare: raggi e angoli, con l'indice che restituisce.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub slot: usize,
    pub r_in: f32,
    pub r_out: f32,
    pub span: Span,
}

/// L'indice del primo bersaglio sotto il punto `(dx, dy)` dal centro.
pub fn pick(targets: &[Target], dx: f32, dy: f32) -> Option<usize> {
    let (r, a) = (dx.hypot(dy), angle_of(dx, dy));
    targets.iter().find(|t| r >= t.r_in && r <= t.r_out && span_contains(t.span, a)).map(|t| t.slot)
}

/// Punto a metà dello spessore e a metà dell'arco: dove ancorare la scheda.
pub fn centroid(c: Pt, r_in: f32, r_out: f32, span: Span) -> Pt {
    on_circle(c, (r_in + r_out) * 0.5, (span.0 + span.1) * 0.5)
}

/// Un quarto di giro (ore 3).
pub const QUARTER: f32 = FRAC_PI_2;

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn outer_ring_keeps_margin_from_the_box() {
        let (_, radii) = ring_radii_inset(2, 50., 12.);
        assert!(close(radii[0].1, 50. - RING_MARGIN), "{radii:?}");
        assert!(radii.iter().all(|r| r.0 > 0. && r.1 <= 50. - RING_MARGIN + 1e-4));
    }

    #[test]
    fn slices_are_proportional_and_cover_the_turn() {
        let s = slice_spans(&[1., 1., 2.], 0.);
        assert!(close(s[0].0, 0.) && close(s[0].1, QUARTER) && close(s[2].1, TAU), "{s:?}");
        assert!(close(s[1].0, s[0].1) && close(s[2].0, s[1].1));
        assert!(close(s[2].1 - s[2].0, TAU / 2.));
    }

    #[test]
    fn gaps_split_slices_symmetrically() {
        let s = slice_spans(&[1., 1.], 0.1);
        assert!(close(s[0].0, 0.05) && close(s[0].1, PI - 0.05) && close(s[1].0, PI + 0.05), "{s:?}");
    }

    #[test]
    fn empty_negative_and_unknown_values_get_no_arc() {
        let s = slice_spans(&[0., f64::NAN, -3., 5.], 0.2);
        assert!(s[..3].iter().all(|(a, b)| a == b));
        assert!(close(s[3].1 - s[3].0, FULL), "una sola fetta copre il giro");
        assert!(slice_spans(&[0., 0.], 0.1).iter().all(|(a, b)| a == b));
        assert!(slice_spans(&[], 0.1).is_empty());
    }

    #[test]
    fn fraction_is_clamped() {
        assert_eq!(fraction_span(1., 2., 0.5), (1., 2.));
        assert_eq!(fraction_span(1., 2., -4.), (1., 1.));
        assert_eq!(fraction_span(0., TAU, 9.).1, FULL);
        assert_eq!(fraction_span(1., 2., f64::NAN), (1., 1.));
    }

    #[test]
    fn rings_nest_without_touching_and_stay_positive() {
        for n in 1..=8 {
            let (t, r) = ring_radii(n, 78., 10.);
            assert_eq!(r.len(), n);
            assert!(t <= 10. && r.iter().all(|(i, o)| *i > 0. && close(o - i, t)), "{n} {r:?}");
            assert!(r.windows(2).all(|w| w[1].1 < w[0].0), "gli anelli non si toccano");
        }
        assert_eq!(ring_radii(4, 78., 10.).1[0], (68., 78.));
    }

    #[test]
    fn hole_keeps_the_centre_free_by_thinning_rings() {
        let (t, r, fits) = ring_radii_hole(2, 100., 12., CENTRE_HOLE);
        assert!(fits && close(t, 12.) && r == ring_radii_inset(2, 100., 12.).1, "senza stretta come prima: {t} {r:?}");
        let (t, r, fits) = ring_radii_hole(5, 80., 12., CENTRE_HOLE);
        assert!(fits && (MIN_RING..12.).contains(&t), "{t}");
        assert!(r.last().unwrap().0 >= CENTRE_HOLE - 1e-3, "{r:?}");
        let (_, r, fits) = ring_radii_hole(8, 50., 12., CENTRE_HOLE);
        assert!(!fits && r.iter().all(|x| x.0 > 0.), "nemmeno al minimo: niente testo, gli anelli restano positivi");
        let (t, _, fits) = ring_radii_hole(6, 60., 12., CENTRE_HOLE);
        assert!(!fits && close(t, MIN_RING), "al minimo di spessore il buco non resta: {t}");
    }

    #[test]
    fn small_charts_get_a_smaller_hole_so_five_rings_keep_the_centre() {
        assert_eq!(centre_hole(100.), CENTRE_HOLE);
        let h = centre_hole(58.);
        assert!((MIN_CENTRE_HOLE..CENTRE_HOLE).contains(&h), "{h}");
        assert!(!ring_radii_hole(5, 58., 12., CENTRE_HOLE).2, "con il buco di prima il centro sparisce");
        assert!(ring_radii_hole(5, 58., 12., h).2, "con il buco adattivo resta");
        assert_eq!(centre_hole(10.), MIN_CENTRE_HOLE);
    }

    #[test]
    fn angle_is_clockwise_from_twelve() {
        assert!(close(angle_of(0., -1.), 0.) && close(angle_of(1., 0.), QUARTER) && close(angle_of(0., 1.), PI) && close(angle_of(-1., 0.), 3. * QUARTER));
    }

    #[test]
    fn hit_test_checks_radius_and_angle_including_wrapped_gauge() {
        let t = [Target { slot: 0, r_in: 50., r_out: 80., span: (0., PI) }, Target { slot: 1, r_in: 50., r_out: 80., span: (PI, TAU) }];
        assert_eq!(pick(&t, 60., 0.), Some(0));
        assert_eq!(pick(&t, -60., 0.), Some(1));
        assert_eq!(pick(&t, 0., 0.), None, "centro vuoto");
        assert_eq!(pick(&t, 100., 0.), None, "fuori");
        let g = [Target { slot: 7, r_in: 10., r_out: 20., span: (GAUGE_START, GAUGE_START + GAUGE_SWEEP) }];
        assert_eq!(pick(&g, 0., -15.), Some(7), "le ore 12 stanno oltre il giro nel quadrante");
        assert_eq!(pick(&g, 0., 15.), None, "il vuoto in basso");
    }

    #[test]
    fn sector_polygon_stays_between_radii_and_caps_stick_out() {
        let c = (100., 100.);
        let flat = sector_points(c, 40., 50., (0., PI), false);
        assert!(flat.iter().all(|p| { let r = (p.0 - c.0).hypot(p.1 - c.1); (39.99..=50.01).contains(&r) }));
        let round = sector_points(c, 40., 50., (0.5, 2.), true);
        assert_eq!(round.len(), sector_points(c, 40., 50., (0.5, 2.), false).len() + 14);
        let beyond = round.iter().any(|p| span_contains((2.0001, 2.5), angle_of(p.0 - c.0, p.1 - c.1)) && (p.0 - c.0).hypot(p.1 - c.1) > 39.);
        assert!(beyond, "il cap esce oltre l'arco");
        let full = sector_points(c, 40., 50., (0., FULL), true);
        assert_eq!(full.len(), 2 * (segments((0., FULL)) + 1), "il giro intero non ha estremi");
    }

    #[test]
    fn centroid_is_mid_arc() {
        let p = centroid((0., 0.), 40., 60., (0., PI));
        assert!(close(p.0, 50.) && close(p.1, 0.), "{p:?}");
    }
}
