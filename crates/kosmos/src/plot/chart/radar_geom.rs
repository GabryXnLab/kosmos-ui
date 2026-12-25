//! Calcolo puro di `RadarChart`: geometria polare (primo asse in alto, senso orario), anelli, poligoni, lato delle
//! etichette e vertice più vicino al mouse.

use std::f32::consts::{FRAC_PI_2, TAU};

pub type Pt = (f32, f32);

/// Angolo dell'asse `i` di `n` (radianti, 0 = destra, y verso il basso): il primo punta in alto, poi in senso orario.
pub fn angle(i: usize, n: usize) -> f32 {
    -FRAC_PI_2 + TAU * i as f32 / n.max(1) as f32
}

/// Punto dell'asse `i` a distanza `r` dal centro `c`.
pub fn vertex(c: Pt, r: f32, i: usize, n: usize) -> Pt {
    let a = angle(i, n);
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

/// `v` su `max` fra 0 e 1; un valore ignoto o un massimo non positivo valgono 0.
pub fn fraction(v: f64, max: f64) -> f32 {
    if v.is_finite() && max > 0. { (v / max).clamp(0., 1.) as f32 } else { 0. }
}

/// Poligono di una serie: un vertice per asse, a distanza `r · frazione`.
pub fn polygon(c: Pt, r: f32, fractions: impl ExactSizeIterator<Item = f32>) -> Vec<Pt> {
    let n = fractions.len();
    fractions.enumerate().map(|(i, f)| vertex(c, r * f, i, n)).collect()
}

/// Poligono regolare dell'anello `k` di `rings` (1 = il più interno, `rings` = il bordo).
pub fn ring(c: Pt, r: f32, n: usize, k: usize, rings: usize) -> Vec<Pt> {
    let rr = r * k as f32 / rings.max(1) as f32;
    (0..n).map(|i| vertex(c, rr, i, n)).collect()
}

/// Quota minima (della metà del lato corto) che il raggio del bordo non cede alle etichette: il poligono ha la
/// precedenza, sono le etichette ad andare a capo e poi ad accorciarsi.
pub const MIN_RADIUS_SHARE: f32 = 0.55;

/// Spezzatura in due righe con la riga più lunga più corta possibile: `(parole nella prima riga, larghezza della riga
/// più lunga)`; `None` con meno di due parole. `words` = larghezza di ogni parola, `space` = larghezza dello spazio.
pub fn best_split(words: &[f32], space: f32) -> Option<(usize, f32)> {
    let total = words.iter().sum::<f32>() + space * words.len().saturating_sub(1) as f32;
    let mut first = 0.;
    (1..words.len())
        .map(|k| {
            first += words[k - 1] + if k > 1 { space } else { 0. };
            (k, first.max(total - first - space))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Raggio del bordo: il più grande con cui ogni etichetta sta in `w × h` accanto al suo vertice, su una riga o su due.
/// `labels[i]` = `(larghezza su una riga, larghezza su due)` dell'asse `i`, uguali se non si spezza. Mai sotto
/// `MIN_RADIUS_SHARE` della metà del lato corto né sotto la riserva di un quinto della larghezza per lato (lì le etichette si accorciano con «…»), a meno che non entri nemmeno
/// una riga sopra e sotto.
pub fn fit_radius(w: f32, h: f32, gap: f32, line_h: f32, labels: &[(f32, f32)]) -> f32 {
    let n = labels.len();
    let free = labels.iter().enumerate().fold(f32::INFINITY, |r, (i, &(one, two))| {
        let (sin, cos) = angle(i, n).sin_cos();
        let centre = label_side(i, n) == Side::Centre;
        // Un'etichetta al centro ha tutta la larghezza: va a capo solo se è più larga del grafico.
        let lines = if two < one && (!centre || one > w) { 2. } else { 1. };
        let across = if centre { f32::INFINITY } else { (w * 0.5 - two) / cos.abs() - gap };
        let along = if sin.abs() > 0.5 { (h * 0.5 - lines * line_h) / sin.abs() - gap } else { f32::INFINITY };
        r.min(across).min(along)
    });
    // Il poligono non scende sotto quello che dava la riserva fissa di un quinto della larghezza per lato.
    let reserved = ((w - 2. * (w * 0.2 + gap + 4.)) * 0.5).min(h * 0.5 - line_h - gap);
    free.max(w.min(h) * 0.5 * MIN_RADIUS_SHARE).max(reserved).min(h * 0.5 - line_h - gap).max(8.)
}

/// Larghezza che resta a disposizione dell'etichetta dell'asse `i` dentro `[x0, x1]`, con il vertice a `r + gap` dal
/// centro `c`: a destra dal vertice al bordo, a sinistra dal bordo al vertice, al centro il doppio del lato più stretto.
pub fn label_room(c: Pt, r: f32, gap: f32, i: usize, n: usize, x0: f32, x1: f32) -> f32 {
    let x = vertex(c, r + gap, i, n).0;
    match label_side(i, n) {
        Side::Right => x1 - x,
        Side::Left => x - x0,
        Side::Centre => 2. * (x1 - x).min(x - x0),
    }
    .max(0.)
}

/// Su che lato del vertice si scrive l'etichetta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Il testo inizia al vertice e va a destra.
    Right,
    Centre,
    /// Il testo finisce al vertice.
    Left,
}

pub fn label_side(i: usize, n: usize) -> Side {
    let c = angle(i, n).cos();
    if c.abs() < 0.2 {
        Side::Centre
    } else if c > 0. {
        Side::Right
    } else {
        Side::Left
    }
}

/// L'asse del vertice più vicino a `pos` entro `tol` px; `points` = `(asse, vertice)`.
pub fn nearest(points: impl Iterator<Item = (usize, Pt)>, pos: Pt, tol: f32) -> Option<usize> {
    points.map(|(axis, p)| (axis, (p.0 - pos.0).hypot(p.1 - pos.1))).filter(|(_, d)| *d <= tol).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(axis, _)| axis)
}

/// Massimo «bello» per i dati quando l'app non lo dà: 1, 2, 2,5, 5 o 10 per la potenza di dieci (≥ del massimo).
pub fn nice_max(values: impl Iterator<Item = f64>) -> f64 {
    let top = values.filter(|v| v.is_finite()).fold(0., f64::max);
    if top <= 0. {
        return 1.;
    }
    let p = 10f64.powf(top.log10().floor());
    [1., 2., 2.5, 5., 10.].iter().map(|m| m * p).find(|m| *m >= top * (1. - 1e-9)).unwrap_or(10. * p).min(f64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Pt, b: Pt) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    #[test]
    fn first_axis_points_up_and_order_is_clockwise() {
        let c = (100., 100.);
        assert!(close(vertex(c, 50., 0, 4), (100., 50.)));
        assert!(close(vertex(c, 50., 1, 4), (150., 100.)), "secondo asse a destra");
        assert!(close(vertex(c, 50., 2, 4), (100., 150.)));
        assert!(close(vertex(c, 50., 3, 4), (50., 100.)));
    }

    #[test]
    fn hexagon_vertices_are_on_the_circle() {
        for i in 0..6 {
            let v = vertex((10., 20.), 40., i, 6);
            assert!(((v.0 - 10.).hypot(v.1 - 20.) - 40.).abs() < 1e-3);
        }
    }

    #[test]
    fn fractions_clamp_and_unknown_is_zero() {
        assert_eq!([fraction(50., 100.), fraction(150., 100.), fraction(-3., 100.), fraction(f64::NAN, 100.), fraction(5., 0.)], [0.5, 1., 0., 0., 0.]);
    }

    #[test]
    fn polygon_and_rings_scale_with_radius() {
        let p = polygon((0., 0.), 100., [1., 0.5, 0., 1.].into_iter());
        assert!(close(p[0], (0., -100.)) && close(p[1], (50., 0.)) && close(p[2], (0., 0.)) && close(p[3], (-100., 0.)));
        let r = ring((0., 0.), 100., 5, 2, 4);
        assert_eq!(r.len(), 5);
        assert!(r.iter().all(|v| (v.0.hypot(v.1) - 50.).abs() < 1e-3));
    }

    #[test]
    fn best_split_balances_the_two_lines() {
        // «Geometria e Algebra lineare» a 10 px per carattere: «Geometria e» (110) | «Algebra lineare» (150).
        assert_eq!(best_split(&[90., 10., 70., 70.], 10.), Some((2, 150.)));
        assert_eq!(best_split(&[80., 80.], 10.), Some((1, 80.)));
        assert_eq!(best_split(&[120.], 10.), None);
        assert_eq!(best_split(&[], 10.), None);
    }

    #[test]
    fn radius_grows_until_a_label_touches_the_edge() {
        // Quattro assi, etichette corte: decide l'altezza (una riga sopra e sotto).
        assert_eq!(fit_radius(400., 300., 10., 16., &[(40., 40.); 4]), 124.);
        // Etichette laterali da 60 px in 400 di larghezza: decide ancora l'altezza.
        let r = fit_radius(400., 300., 10., 16., &[(40., 40.), (60., 60.), (40., 40.), (60., 60.)]);
        assert!((r - 124.).abs() < 1e-3, "{r}");
        // Da 100 px il bordo darebbe 90, ma sotto la riserva di un quinto per lato (106) non si scende.
        let r = fit_radius(400., 300., 10., 16., &[(40., 40.), (100., 100.), (40., 40.), (100., 100.)]);
        assert!((r - 106.).abs() < 1e-3, "{r}");
        // La stessa etichetta che va a capo in due righe da 55 px libera il raggio: torna a decidere l'altezza.
        let r2 = fit_radius(400., 300., 10., 16., &[(40., 40.), (100., 55.), (40., 40.), (100., 55.)]);
        assert!((r2 - 124.).abs() < 1e-3, "{r2}");
        // Sotto il minimo non si scende: le etichette si accorciano.
        assert_eq!(fit_radius(400., 400., 10., 16., &[(40., 40.), (180., 180.), (40., 40.), (180., 180.)]), 110.);
        assert_eq!(fit_radius(40., 40., 10., 16., &[(60., 60.); 4]), 8.);
    }

    #[test]
    fn radius_wins_over_long_labels() {
        // Etichette da 220 px (120 su due righe) in 360 × 300: il raggio resta al minimo e ogni etichetta ha posto.
        let (w, h, gap, line_h) = (360., 300., 10., 16.);
        for n in [3, 5, 6, 8] {
            let r = fit_radius(w, h, gap, line_h, &vec![(220., 120.); n]);
            assert!(r >= MIN_RADIUS_SHARE * 150. - 1e-3, "n={n}: {r}");
            assert!(r <= h * 0.5 - line_h - gap + 1e-3, "n={n}: il raggio lascia una riga sopra e sotto");
            let c = (w * 0.5, h * 0.5);
            for i in 0..n {
                let room = label_room(c, r, gap, i, n, 0., w);
                assert!(room > 0., "n={n} i={i}");
                let x = vertex(c, r + gap, i, n).0;
                let (a, b) = match label_side(i, n) {
                    Side::Right => (x, x + room),
                    Side::Left => (x - room, x),
                    Side::Centre => (x - room * 0.5, x + room * 0.5),
                };
                assert!(a >= -1e-3 && b <= w + 1e-3, "n={n} i={i}: [{a}, {b}]");
            }
        }
    }

    #[test]
    fn labels_go_outside_on_the_side_of_their_axis() {
        assert_eq!((label_side(0, 5), label_side(1, 5), label_side(4, 5)), (Side::Centre, Side::Right, Side::Left));
        assert_eq!(label_side(2, 4), Side::Centre);
    }

    #[test]
    fn nearest_vertex_within_tolerance() {
        let pts = [(0, (10., 10.)), (1, (50., 10.)), (2, (30., 40.))];
        assert_eq!(nearest(pts.into_iter(), (48., 12.), 8.), Some(1));
        assert_eq!(nearest(pts.into_iter(), (30., 25.), 8.), None);
    }

    #[test]
    fn nice_max_rounds_up() {
        assert_eq!([nice_max([73.].into_iter()), nice_max([100.].into_iter()), nice_max([0.].into_iter()), nice_max([3.2, f64::NAN].into_iter()), nice_max([0.18].into_iter())], [100., 100., 1., 5., 0.2]);
    }

    #[test]
    fn nice_max_stays_finite_on_huge_data() {
        let top = nice_max([f64::MAX].into_iter());
        assert!(top.is_finite());
        assert_eq!(fraction(f64::MAX, top), 1.);
    }
}
