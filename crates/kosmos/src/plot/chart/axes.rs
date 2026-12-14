//! Assi, griglia, mirino e pallino: le parti che `AreaChart`/`LineChart` e `BandChart` disegnano allo stesso modo.

use gpui_kit::*;

use super::geom::{Scale, TickSide, tick_side, ticks_every};
use crate::plot::render::{Align, Ink, text};
use crate::plot::ticks::{nice_ticks, tick_step};
use crate::Palette;

pub(super) const MARGIN_L: f32 = 44.;
pub(super) const MARGIN_R: f32 = 18.;
pub(super) const MARGIN_T: f32 = 10.;
pub(super) const MARGIN_B: f32 = 26.;
const TICK_GAP_X: f32 = 96.;
const TICK_GAP_Y: f32 = 44.;
const DOT: f32 = 4.5;

/// Testo di una tacca o di un valore: `(valore, passo delle tacche)`.
pub(super) type Label<'a> = &'a dyn Fn(f64, Option<f64>) -> String;

/// L'area di tracciamento dentro il riquadro del grafico, al netto dei margini per le etichette.
pub(super) fn inner_area(b: Bounds<Pixels>) -> Bounds<Pixels> {
    inner_area_r(b, MARGIN_R)
}

/// Come `inner_area` con il margine destro scelto (etichette di fine serie).
pub(super) fn inner_area_r(b: Bounds<Pixels>, margin_r: f32) -> Bounds<Pixels> {
    let (w, h) = (b.size.width - px(MARGIN_L + margin_r), b.size.height - px(MARGIN_T + MARGIN_B));
    Bounds::new(point(b.origin.x + px(MARGIN_L), b.origin.y + px(MARGIN_T)), size(w.max(px(1.)), h.max(px(1.))))
}

/// Tacche dell'asse x: ogni `step` se imposto, altrimenti "belle"; quelle a meno di `reserve` px dal bordo destro (dove
/// sta l'etichetta di fine asse) o sul bordo stesso si tolgono, perché non si scrivano una sopra l'altra.
pub(super) fn x_ticks(xr: (f64, f64), width: f32, step: Option<f64>, reserve: f32) -> Vec<f64> {
    let mut t = match step {
        Some(s) => ticks_every(xr, s),
        None => nice_ticks(xr.0, xr.1, (width / TICK_GAP_X) as usize + 1),
    };
    if reserve > 0. && xr.1 > xr.0 {
        t.retain(|&v| (xr.1 - v) as f32 / (xr.1 - xr.0) as f32 * width >= reserve);
    }
    t
}

/// Griglia orizzontale con etichette y a sinistra ed etichette x sotto; `y_step` = passo delle tacche quando il dominio
/// viene dai dati (gli estremi sono tacche).
pub(super) fn draw_axes(w: &mut Window, cx: &mut App, ink: &Ink, area: Bounds<Pixels>, (xs, ys): (&Scale, &Scale), (y_step, x): (Option<f64>, (Option<f64>, f32)), (x_text, y_text): (Label, Label)) {
    let p = ink.p;
    let (xr, yr) = (xs.data, ys.data);
    let (aw, ah) = (f32::from(area.size.width), f32::from(area.size.height));
    let yt = match y_step {
        Some(step) => ticks_every(yr, step),
        None => nice_ticks(yr.0, yr.1, (ah / TICK_GAP_Y) as usize + 1),
    };
    let xt = x_ticks(xr, aw, x.0, x.1);
    let (ystep, xstep) = (tick_step(&yt), tick_step(&xt));
    for &v in &yt {
        let y = area.origin.y + px(ys.to_px(v));
        w.paint_quad(fill(Bounds::new(point(area.origin.x, y), size(area.size.width, px(1.))), p.line));
        text(w, cx, ink, &y_text(v, Some(ystep)), point(area.origin.x - px(8.), y - ink.size * 0.65), p.fg2, Align::Right);
    }
    for &v in &xt {
        let x = area.origin.x + px(xs.to_px(v));
        let align = match tick_side(v, xr) {
            TickSide::Start => Align::Left,
            TickSide::Middle => Align::Center,
            TickSide::End => Align::Right,
        };
        text(w, cx, ink, &x_text(v, Some(xstep)), point(x, area.bottom() + px(6.)), p.fg2, align);
    }
}

/// Mirino verticale tratteggiato a `x` (finestra) lungo tutta l'area.
pub(super) fn crosshair(w: &mut Window, area: Bounds<Pixels>, x: Pixels, color: Hsla) {
    let mut y = area.origin.y;
    while y < area.bottom() {
        w.paint_quad(fill(Bounds::new(point(x, y), size(px(1.), px(3.).min(area.bottom() - y))), color));
        y += px(6.);
    }
}

/// Pallino pieno con bordo del colore della superficie.
pub(super) fn dot(w: &mut Window, at: Point<Pixels>, color: Hsla, p: &Palette) {
    let r = px(DOT);
    w.paint_quad(quad(Bounds::new(point(at.x - r, at.y - r), size(r * 2., r * 2.)), r, color, px(2.), p.surface, BorderStyle::default()));
}
