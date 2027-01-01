use super::*;
use crate::tokens::hexa;

const NONE: Drop = Drop { dy: 0., sigma: 1., shrink: 0., alpha: 0. };

#[test]
fn blur_keeps_flat_colour_and_spreads_an_edge() {
    let mut flat = Buf::from_fn(40, 24, |_, _| [0.2, 0.4, 0.6, 1.]);
    flat.blur(5.);
    assert_eq!((flat.w, flat.h), (40, 24));
    assert!(flat.px.iter().all(|p| (p[1] - 0.4).abs() < 1e-3));
    let mut edge = Buf::from_fn(80, 8, |x, _| if x < 40 { [0., 0., 0., 1.] } else { [1.; 4] });
    edge.blur(6.);
    let row: Vec<f32> = edge.px[..80].iter().map(|p| p[0]).collect();
    assert!(row.windows(2).all(|w| w[1] >= w[0] - 1e-4));
    // A una deviazione dal bordo la gaussiana vale 0,84.
    assert!((row[46] - 0.84).abs() < 0.04, "{}", row[46]);
}

#[test]
fn continuous_corner_lies_between_square_and_arc() {
    let (arc, curve) = (Shape::new(100., 100., 40., 2.), Shape::new(100., 100., 40., 4.));
    assert!((arc.distance(50., 0.)).abs() < 1e-3);
    assert!((curve.distance(0., 50.)).abs() < 1e-3);
    // Punto della diagonale fuori dall'arco e dentro la superellisse.
    assert!(arc.distance(9., 9.) > 0. && curve.distance(9., 9.) < 0.);
    assert!(curve.distance(1., 1.) > 0.);
}

#[test]
fn shadow_stays_in_its_margin_and_vanishes_without_alpha() {
    let shape = Shape::new(60., 40., 10., 2.);
    let drop = Drop { dy: 6., sigma: 5., shrink: 2., alpha: 0.5 };
    let b = compose(60, 40, shape, drop, 1., |_, _, _| ([1.; 3], 1.));
    let m = margin(drop, 1.);
    assert_eq!((b.w, b.h), (60 + 2 * m, 40 + 2 * m));
    assert!(b.px[..b.w].iter().chain(&b.px[(b.h - 1) * b.w..]).all(|p| p[3] < 0.02));
    assert!(b.px[(b.h - m / 2 - 1) * b.w + b.w / 2][3] > 0.05);
    assert_eq!(compose(60, 40, shape, NONE, 1., |_, _, _| ([1.; 3], 1.)).w, 60);
}

#[test]
fn glass_mixes_backdrop_and_tint() {
    let st = GlassStyle { tint: hexa(0x0000_0080), border: hexa(0), rim: hexa(0), radius: 10., curve: 4., drop: NONE };
    let b = glass(50, 50, &st, 1., Some(&|_, _| [1., 0.5, 0.]));
    let mid = b.px[25 * 50 + 25];
    assert!((mid[0] - 0.5).abs() < 5e-3 && (mid[1] - 0.25).abs() < 5e-3 && mid[3] == 1.);
    assert_eq!(b.px[0][3], 0.);
}

/// In movimento si stende la cornice sul ritaglio dello sfondo sfocato: dev'essere la stessa immagine di quando è ferma.
#[test]
fn frame_over_backdrop_equals_the_still_surface() {
    let drop = Drop { dy: 6., sigma: 5., shrink: 2., alpha: 0.5 };
    let st = GlassStyle { tint: hexa(0x1020_3090), border: hexa(0xffff_ff40), rim: hexa(0xffff_ff60), radius: 12., curve: 4., drop };
    let ground = [0.8, 0.4, 0.1];
    let (still, frame) = (glass(60, 40, &st, 1., Some(&|_, _| ground)), glass(60, 40, &st, 1., None));
    let m = margin(drop, 1.);
    for (x, y) in [(30, 20), (30, 0), (59, 20), (30, 39)] {
        let i = (y + m) * still.w + x + m;
        let (s, f) = (still.px[i], frame.px[i]);
        (0..3).for_each(|c| assert!((ground[c] + (f[c] - ground[c]) * f[3] - s[c]).abs() < 5e-3, "{x},{y}: {s:?} {f:?}"));
    }
    assert_eq!(still.px[(2 * m + 39) * still.w + still.w / 2], frame.px[(2 * m + 39) * still.w + still.w / 2], "stessa ombra");
}

#[test]
fn cover_fills_and_centres() {
    let src = Buf::from_fn(400, 100, |x, _| [x as f32 / 400., 0., 0., 1.]);
    let c = src.cover(20, 20);
    assert_eq!((c.w, c.h), (20, 20));
    assert!((c.px[10][0] - 0.5).abs() < 0.03 && c.px[0][0] > 0.36);
}

/// La scorciatoia per l'interno non toglie luce né bordo: vale solo dove i due sono già zero.
#[test]
fn inside_the_glass_light_and_border_are_zero() {
    let shape = Shape::new(200., 90., 40., 4.);
    for line in [1., 2., 3.] {
        for (x, y) in (0..200).flat_map(|x| (0..90).map(move |y| (x as f32 + 0.5, y as f32 + 0.5))) {
            let d = shape.distance(x, y);
            if d < -(2. * line + 1.) {
                assert!(d + line + 0.5 <= 0.);
                assert!(shape.distance(x, y - line) + line + 0.5 <= 0., "{x},{y} linea {line}");
            }
        }
    }
}
