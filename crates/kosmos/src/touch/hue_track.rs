//! La traccia a gradiente di [`TouchSlider::gradient`](super::TouchSlider::gradient): fermate equidistanti.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::tokens::mix;

/// Il colore a `t` (0-1) lungo le fermate; con una sola è quella, senza nessuna è trasparente.
pub(super) fn color_at(stops: &[Hsla], t: f32) -> Hsla {
    let last = stops.len().saturating_sub(1);
    let at = t.clamp(0., 1.) * last as f32;
    let i = (at as usize).min(last.saturating_sub(1));
    match (stops.get(i), stops.get((i + 1).min(last))) {
        (Some(a), Some(b)) => mix(*a, *b, at - i as f32),
        _ => transparent_black(),
    }
}

/// Un tratto per coppia di fermate (il gradiente di GPUI ne ha due), tondo solo alle estremità.
pub(super) fn segments(stops: &[Hsla]) -> Div {
    let last = stops.len().saturating_sub(2);
    div().absolute().top_0().left_0().size_full().flex().children(stops.windows(2).enumerate().filter_map(move |(i, w)| {
        let [a, b] = w else { return None };
        let fill = linear_gradient(90., linear_color_stop(*a, 0.), linear_color_stop(*b, 1.));
        Some(div().flex_1().h_full().bg(fill).when(i == 0, |d| d.rounded_l_full()).when(i == last, |d| d.rounded_r_full()))
    }))
}

#[cfg(test)]
mod tests {
    use super::color_at;
    use crate::tokens::hex;

    #[test]
    fn color_follows_the_stops() {
        let stops = [hex(0x000000), hex(0xFFFFFF), hex(0x000000)];
        for (t, v) in [(-1., 0.), (0., 0.), (0.25, 0.5), (0.5, 1.), (0.75, 0.5), (1., 0.), (2., 0.)] {
            assert!((color_at(&stops, t).to_rgb().r - v).abs() < 0.01, "{t}");
        }
        assert_eq!(color_at(&stops[1..2], 0.7), stops[1]);
        assert_eq!(color_at(&[], 0.5).a, 0.);
    }
}
