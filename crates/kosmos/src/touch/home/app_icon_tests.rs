use core::prelude::v1::test;

use super::*;

const DROP: Drop = Drop { dy: 10., sigma: 11., shrink: 6., alpha: 0.45 };

#[test]
fn badge_caps_at_ninety_nine() {
    assert_eq!(badge_text(0), None);
    assert_eq!(badge_text(7).as_deref(), Some("7"));
    assert_eq!(badge_text(99).as_deref(), Some("99"));
    assert_eq!(badge_text(100).as_deref(), Some("99+"));
}

#[test]
fn baked_icon_is_clipped_rimmed_and_shadowed() {
    let art = Buf::from_fn(160, 160, |_, _| [0., 0.5, 0., 1.]);
    let (side, n) = (80, outer(80));
    assert_eq!(n, 79);
    let b = bake(&art, side, DROP, 1.);
    let m = raster::margin(DROP, 1.);
    assert_eq!((b.w, b.h), (n + 2 * m, n + 2 * m));
    let at = |x: usize, y: usize| b.px[(y + m) * b.w + x + m];
    let centre = at(n / 2, n / 2);
    assert!((centre[1] - 0.5).abs() < 1e-3 && centre[3] == 1., "{centre:?}");
    // L'angolo è fuori dalla sagoma: nessun verde, al più ombra.
    assert!(at(1, 1)[1] == 0. && at(1, 1)[3] < 0.2);
    // Bordo: chiaro in alto, scuro in basso.
    assert!(at(n / 2, 0)[1] > 0.6, "{:?}", at(n / 2, 0));
    assert!(at(n / 2, n - 1)[1] < 0.45, "{:?}", at(n / 2, n - 1));
    // Ombra sotto, oltre il bordo.
    assert!(b.px[(m + n + 3) * b.w + b.w / 2][3] > 0.05);
}
