//! Segni di contorno di `BarChart`: linea di riferimento tratteggiata.

use gpui_kit::*;

use super::bars_geom::clear_of_line;
use crate::plot::render::{Align, Ink, text};

const DASH: f32 = 4.;
/// Distanza fra la riga delle etichette e quella delle sotto-etichette.
const SUB_ROW: f32 = 18.;
/// Extra di altezza sotto l'area quando c'è la sotto-etichetta.
pub(super) const SUB_EXTRA: f32 = SUB_ROW;

/// Margini (sinistro, destro, alto, basso): sopra le barre verticali c'è posto per i valori, a sinistra delle
/// orizzontali per i nomi delle categorie.
/// La linea di riferimento mette il suo nome nel margine alto: non ruba larghezza alle etichette dell'asse X.
pub(super) fn margins(vertical: bool, reference: bool, sub: bool) -> (f32, f32, f32, f32) {
    let (l, r, t, b) = match (vertical, reference) {
        (true, _) => (44., 8., 22., 28.),
        (false, false) => (84., 36., 8., 28.),
        (false, true) => (84., 36., 24., 28.),
    };
    (l, r, t, if sub && vertical { b + SUB_EXTRA } else { b })
}

/// Colonna evidenziata di una categoria verticale: parte 8 px sopra l'area e finisce 6 px sopra il bordo del grafico
/// (margine basso `b`), così non tocca il bordo della card; ritorna (scarto sopra l'area, altezza oltre l'area).
pub(super) fn band_extent(sub: bool) -> (f32, f32) {
    let (_, _, _, b) = margins(true, false, sub);
    (8., 8. + b - 6.)
}

/// Fondo di una categoria evidenziata o sotto il cursore (`pitch`, `c`): colonna nelle verticali, riga intera del
/// grafico (`frame`) nelle orizzontali.
pub(super) fn band(w: &mut Window, (frame, area): (Bounds<Pixels>, Bounds<Pixels>), vertical: bool, sub: bool, (pitch, c): (f32, usize), tint: Hsla) {
    let start = pitch * c as f32;
    let bounds = if vertical {
        let (up, extra) = band_extent(sub);
        Bounds::new(point(area.origin.x + px(start + 2.), area.origin.y - px(up)), size(px(pitch - 4.), area.size.height + px(extra)))
    } else {
        Bounds::new(point(frame.origin.x + px(2.), area.origin.y + px(start + 1.)), size(frame.size.width - px(4.), px(pitch - 2.)))
    };
    w.paint_quad(fill(bounds, tint).corner_radii(px(10.)));
}

/// Linea tratteggiata a `at` pixel dall'origine dell'area e il suo nome (nel margine alto, a destra, se verticale; in alto al centro altrimenti: non toglie larghezza all'asse X né copre i valori).
pub(super) fn reference(w: &mut Window, cx: &mut App, ink: &Ink, area: Bounds<Pixels>, vertical: bool, line: (f32, Hsla), name: (&str, Align)) {
    let (label, side) = name;
    let (at, color) = line;
    let ink_color = reference_text(color, ink.p.fg);
    let len = f32::from(if vertical { area.size.width } else { area.size.height });
    let mut s = 0.;
    while s < len {
        let d = DASH.min(len - s);
        let bounds = if vertical { Bounds::new(point(area.origin.x + px(s), area.origin.y + px(at)), size(px(d), px(1.5))) } else { Bounds::new(point(area.origin.x + px(at), area.origin.y + px(s)), size(px(1.5), px(d))) };
        w.paint_quad(fill(bounds, color));
        s += DASH * 2.;
    }
    let anchor = if vertical { point(if matches!(side, Align::Left) { area.origin.x } else { area.right() }, area.origin.y - ink.size * 1.6) } else { point(area.origin.x + px(at), area.origin.y - ink.size * 1.6) };
    text(w, cx, ink, label, anchor, ink_color, if vertical { side } else { Align::Center });
}

/// Etichetta di una categoria sull'asse X delle verticali e, se c'è, la sotto-etichetta sulla riga sotto; la categoria
/// evidenziata o sotto il cursore (`on`) porta il testo in `fg` e la sotto-etichetta in `accent`.
pub(super) fn category(w: &mut Window, cx: &mut App, ink: &Ink, foot: Point<Pixels>, name: &str, sub: Option<&str>, on: bool) {
    let (p, (x, bottom)) = (ink.p, (foot.x, foot.y));
    text(w, cx, ink, name, point(x, bottom + px(6.)), if on && sub.is_some() { p.accent } else if on { p.fg } else { p.fg2 }, Align::Center);
    if let Some(sub) = sub {
        text(w, cx, ink, sub, point(x, bottom + px(6. + SUB_ROW)), if on { p.accent } else { p.fg3 }, Align::Center);
    }
}

/// Dove e come si scrivono i valori in cima alle barre.
pub(super) struct Values {
    pub area: Bounds<Pixels>,
    pub vertical: bool,
    pub pitch: f32,
    /// Posizione in pixel della linea di riferimento, perché l'etichetta non la attraversi.
    pub line: Option<f32>,
    pub highlight: Option<usize>,
}

/// Il valore di fine di ogni categoria (`(valore, posizione in pixel, testo)`); i valori a zero non hanno etichetta.
pub(super) fn values<'a>(w: &mut Window, cx: &mut App, ink: &Ink, v: &Values, items: impl Iterator<Item = (f64, f32, &'a str)>) {
    let (p, sz) = (ink.p, f32::from(ink.size));
    for (c, (end, at, label)) in items.enumerate() {
        if end <= 0. {
            continue;
        }
        let mid = v.pitch * (c as f32 + 0.5);
        if v.vertical {
            let ly = v.line.map_or(at - sz * 1.5, |r| clear_of_line(at - sz * 1.5, sz * 1.2, r, false, 3.));
            text(w, cx, ink, label, point(v.area.origin.x + px(mid), v.area.origin.y + px(ly)), if v.highlight == Some(c) { p.fg } else { p.fg2 }, Align::Center);
        } else {
            let lx = v.line.map_or(at + 6., |r| clear_of_line(at + 6., label.chars().count() as f32 * sz * 0.6, r, true, 4.));
            text(w, cx, ink, label, point(v.area.origin.x + px(lx), v.area.origin.y + px(mid) - ink.size * 0.65), p.fg2, Align::Left);
        }
    }
}

/// Da che lato dell'area sta il nome della linea di riferimento (verticali): a destra, salvo che il valore di una barra
/// quasi alta quanto l'area (`tops`: centro della categoria, posizione in pixel della cima, caratteri del valore) cada
/// sotto il nome e a sinistra il posto sia libero.
pub(super) fn reference_side(area_w: f32, name_chars: usize, size: f32, tops: impl Iterator<Item = (f32, f32, usize)> + Clone) -> Align {
    let name_w = name_chars as f32 * size * 0.6;
    let hits = |from: f32, to: f32| tops.clone().any(|(mid, at, chars)| at < size * 0.9 && mid + chars as f32 * size * 0.3 > from && mid - chars as f32 * size * 0.3 < to);
    if hits(area_w - name_w, area_w) && !hits(0., name_w) { Align::Left } else { Align::Right }
}

/// Il nome della linea porta il suo tono ma tirato verso `fg`: l'ambra pieno su bianco resta sotto 4,5:1.
pub(super) fn reference_text(tone: Hsla, fg: Hsla) -> Hsla {
    crate::tokens::mix(tone, fg, 0.4)
}
