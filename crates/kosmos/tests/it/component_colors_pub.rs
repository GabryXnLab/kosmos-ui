//! `kosmos::component_colors::colors` è raggiungibile dalle app e legge i token della palette.
use kosmos::{component_colors, presets};

#[test]
fn colors_is_public_and_maps_palette() {
    let k = presets::athena();
    let p = k.dark;
    let c = component_colors::colors(&p);
    assert_eq!(c.background, p.bg);
    assert_eq!(c.border, p.line_strong);
}
