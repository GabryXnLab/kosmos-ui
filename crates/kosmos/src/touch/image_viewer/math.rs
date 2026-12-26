//! La geometria del visore, senza GPUI: punti e traslazioni in pixel logici **dal centro della vista**, scala 1 =
//! immagine adattata. L'immagine disegnata ha il centro in `(x, y)` e misura `adattata × scala`.

use super::ImageViewerEvent;
use crate::touch::physics::{pick_stop, rubber_band, rubber_band_inverse};

/// Ingrandimento massimo rispetto all'immagine adattata.
pub(super) const MAX_SCALE: f32 = 5.;
/// Ingrandimento del doppio tocco.
pub(super) const DOUBLE_TAP_SCALE: f32 = 2.5;
/// Sotto questo scarto la scala è quella adattata.
const FIT_EPS: f32 = 0.01;
/// Quanto cede la scala sotto l'adattata, in unità di scala.
const UNDER: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}

impl Pose {
    pub const FIT: Self = Self { scale: 1., x: 0., y: 0. };

    pub fn fitted(self) -> bool {
        self.scale <= 1. + FIT_EPS
    }
}

/// Misura dell'immagine adattata alla vista senza tagli; zero se una delle due non ha area.
pub(super) fn fit(image: (f32, f32), view: (f32, f32)) -> (f32, f32) {
    if image.0 <= 0. || image.1 <= 0. || view.0 <= 0. || view.1 <= 0. {
        return (0., 0.);
    }
    let k = (view.0 / image.0).min(view.1 / image.1);
    (image.0 * k, image.1 * k)
}

/// Traslazione massima su un asse perché il bordo dell'immagine non entri nella vista.
pub(super) fn bound(fitted: f32, scale: f32, view: f32) -> f32 {
    ((fitted * scale - view) / 2.).max(0.)
}

/// La posizione di riposo più vicina: scala fra adattata e massima, bordi dentro.
pub(super) fn clamp(p: Pose, fitted: (f32, f32), view: (f32, f32)) -> Pose {
    let scale = p.scale.clamp(1., MAX_SCALE);
    let (bx, by) = (bound(fitted.0, scale, view.0), bound(fitted.1, scale, view.1));
    Pose { scale, x: p.x.clamp(-bx, bx), y: p.y.clamp(-by, by) }
}

/// Porta la scala a `scale` tenendo il punto dell'immagine che stava in `from` sotto `to` (il centro delle dita).
pub(super) fn zoom_about(p: Pose, scale: f32, from: (f32, f32), to: (f32, f32)) -> Pose {
    let k = scale / p.scale;
    Pose { scale, x: to.0 - (from.0 - p.x) * k, y: to.1 - (from.1 - p.y) * k }
}

/// La scala visibile di un pinch: oltre i limiti cede sempre meno.
pub(super) fn rubber_scale(raw: f32) -> f32 {
    let dimension = if raw < 1. { UNDER } else { 1. };
    rubber_band(raw, 1., MAX_SCALE, dimension)
}

/// Dove si vede l'immagine col dito a `raw`: elastica oltre i bordi. Adattata, in orizzontale segue il dito (si sfoglia).
pub(super) fn pan(raw: (f32, f32), scale: f32, fitted: (f32, f32), view: (f32, f32)) -> Pose {
    let p = Pose { scale, x: raw.0, y: raw.1 };
    let (bx, by) = (bound(fitted.0, scale, view.0), bound(fitted.1, scale, view.1));
    let x = if p.fitted() { raw.0 } else { rubber_band(raw.0, -bx, bx, view.0) };
    Pose { scale, x, y: rubber_band(raw.1, -by, by, view.1) }
}

/// L'inverso di [`pan`], per afferrare senza salti un'immagine ancora in corsa.
pub(super) fn unpan(p: Pose, fitted: (f32, f32), view: (f32, f32)) -> (f32, f32) {
    let (bx, by) = (bound(fitted.0, p.scale, view.0), bound(fitted.1, p.scale, view.1));
    let x = if p.fitted() { p.x } else { rubber_band_inverse(p.x, -bx, bx, view.0) };
    (x, rubber_band_inverse(p.y, -by, by, view.1))
}

/// Il doppio tocco in `at`: ingrandisce lì, o torna adattata.
pub(super) fn toggle(p: Pose, at: (f32, f32), fitted: (f32, f32), view: (f32, f32)) -> Pose {
    if p.fitted() { clamp(zoom_about(p, DOUBLE_TAP_SCALE, at, at), fitted, view) } else { Pose::FIT }
}

/// Il rilascio di un'immagine adattata: trascinata a sinistra chiede la successiva, a destra la precedente.
pub(super) fn swipe(p: Pose, velocity: f32, view_w: f32) -> Option<ImageViewerEvent> {
    if !p.fitted() || view_w <= 0. || p.x.abs() <= p.y.abs() {
        return None;
    }
    match pick_stop(&[-view_w, 0., view_w], p.x, velocity) {
        0 => Some(ImageViewerEvent::Next),
        2 => Some(ImageViewerEvent::Previous),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: (f32, f32) = (400., 800.);
    const FITTED: (f32, f32) = (400., 300.);

    #[test]
    fn fit_keeps_the_ratio_inside_the_view() {
        assert_eq!(fit((4000., 3000.), VIEW), FITTED);
        assert_eq!(fit((100., 400.), VIEW), (200., 800.));
        assert_eq!(fit((0., 10.), VIEW), (0., 0.));
    }

    #[test]
    fn rest_pose_stays_within_scale_and_edges() {
        let p = clamp(Pose { scale: 2., x: 999., y: -999. }, FITTED, VIEW);
        // In verticale l'immagine ingrandita (600) è ancora più bassa della vista: resta centrata.
        assert_eq!(p, Pose { scale: 2., x: 200., y: 0. });
        assert_eq!(clamp(Pose { scale: 0.4, x: 30., y: 30. }, FITTED, VIEW), Pose::FIT);
        assert_eq!(clamp(Pose { scale: 99., x: 0., y: 0. }, FITTED, VIEW).scale, MAX_SCALE);
    }

    #[test]
    fn the_point_under_the_fingers_stays_there() {
        let p = Pose { scale: 1.5, x: 10., y: -20. };
        let (from, to) = ((50., 40.), (70., 10.));
        let q = zoom_about(p, 3., from, to);
        let on_image = |p: Pose, at: (f32, f32)| ((at.0 - p.x) / p.scale, (at.1 - p.y) / p.scale);
        let (a, b) = (on_image(p, from), on_image(q, to));
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3, "{a:?} {b:?}");
    }

    #[test]
    fn over_the_edge_is_elastic_and_reversible() {
        let p = pan((500., 0.), 2., FITTED, VIEW);
        assert!(p.x > 200. && p.x < 500., "{p:?}");
        assert!((unpan(p, FITTED, VIEW).0 - 500.).abs() < 0.1);
        assert_eq!(pan((-150., 0.), 1., FITTED, VIEW).x, -150., "adattata segue il dito");
        assert!(rubber_scale(0.5) > 0.5 && rubber_scale(9.) < 9. && rubber_scale(3.) == 3.);
    }

    #[test]
    fn double_tap_zooms_then_fits() {
        let p = toggle(Pose::FIT, (100., 0.), FITTED, VIEW);
        assert_eq!(p, Pose { scale: DOUBLE_TAP_SCALE, x: -150., y: 0. });
        assert_eq!(toggle(p, (0., 0.), FITTED, VIEW), Pose::FIT);
    }

    #[test]
    fn only_a_fitted_image_pages_sideways() {
        let at = |scale, x, y| Pose { scale, x, y };
        assert_eq!(swipe(at(1., -250., 0.), 0., 400.), Some(ImageViewerEvent::Next));
        assert_eq!(swipe(at(1., 30., 0.), 900., 400.), Some(ImageViewerEvent::Previous));
        assert_eq!(swipe(at(1., -40., 0.), 0., 400.), None, "troppo corto e lento");
        assert_eq!(swipe(at(2., -250., 0.), 0., 400.), None, "ingrandita");
        assert_eq!(swipe(at(1., -250., 300.), 0., 400.), None, "verticale");
    }
}
