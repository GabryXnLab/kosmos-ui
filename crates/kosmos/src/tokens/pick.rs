//! Misure dei controlli di scelta dell'aspetto (cursore di tinta, pallino di colore, riquadro) della proposta «respiro».

use gpui_kit::{Hsla, Pixels, px};

use super::hex;

/// Traccia del cursore a gradiente e suo pomello.
pub(crate) const HUE_TRACK: Pixels = px(12.);
pub(crate) const HUE_THUMB: Pixels = px(26.);
pub(crate) const HUE_THUMB_RING: Pixels = px(3.);

/// Pallino di colore: diametro, filetto, e l'anello d'accento di quello scelto (spessore e distacco).
pub(crate) const SWATCH_DOT: Pixels = px(32.);
pub(crate) const SWATCH_EDGE: Pixels = px(2.);
pub(crate) const SWATCH_RING: Pixels = px(2.5);
pub(crate) const SWATCH_GAP: Pixels = px(2.5);
/// Lato del segno di spunta.
pub(crate) const SWATCH_CHECK: Pixels = px(16.);

/// Riquadro di scelta: altezza minima, filetto, diametro dei campioni.
pub(crate) const TILE_MIN_H: Pixels = px(58.);
pub(crate) const TILE_EDGE: Pixels = px(1.5);
pub(crate) const TILE_DOT: Pixels = px(18.);

/// La ruota delle tinte del mockup approvato, da rosso a rosso: le fermate per
/// [`TouchSlider::gradient`](crate::TouchSlider::gradient).
pub fn hue_stops() -> [Hsla; 9] {
    [0xE66855, 0xE6A945, 0xA9C745, 0x47C27D, 0x3DB6C9, 0x528EE8, 0x9C6BE6, 0xE061B4, 0xE66855].map(hex)
}
