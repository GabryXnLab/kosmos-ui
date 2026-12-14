//! Ciò che il nucleo disegna sopra ogni controllo, senza codice nel componente (P-20): il velo della pressione e l'unico
//! anello di focus della libreria, che usano anche i campi di testo (`Field`, `TagField`, `NumberInput`, formule).

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;

/// Velo della pressione: copre il controllo, concentrico a `radius`, con l'intensità di `level` (0-1). Sta sopra il
/// contenuto ma non intercetta il puntatore.
pub(crate) fn press_veil(k: &Kosmos, radius: Pixels, level: f32) -> Div {
    div().absolute().inset_0().rounded(radius).bg(k.palette().press_veil(level))
}

/// Anello di focus disegnato fuori dal layout: `(alto, lati, basso)` sono gli scostamenti dai bordi, positivi verso l'esterno.
pub(crate) fn ring(edges: (Pixels, Pixels, Pixels), radius: Pixels, width: Pixels, color: Hsla) -> Div {
    let (y, x, b) = edges;
    div().absolute().top(-y).left(-x).right(-x).bottom(-b).rounded(radius).border(width).border_color(color)
}

/// L'anello di focus dei controlli, fuori dal bordo e concentrico a `radius`, per i campi di testo: accento, o errore se il
/// campo non è valido. Lo stesso del nucleo (distanza e spessore da `Controls`).
pub(crate) fn focus_ring(k: &Kosmos, radius: Pixels, invalid: bool) -> Div {
    let c = k.theme.controls;
    let out = k.theme.shape.stroke + c.focus_ring_w;
    let color = if invalid { k.palette().err } else { k.palette().accent };
    ring((out, out, out), radius + out, c.focus_ring_w, color)
}
