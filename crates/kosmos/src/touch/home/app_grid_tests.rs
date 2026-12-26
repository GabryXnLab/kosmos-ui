use gpui_kit::{px, size};

use super::arrange;
use crate::WidthClass;
use crate::tokens::AppMetrics;

/// Telefono: cella alta 83, spazio fra le righe 8, segni alti 48 e al più 8 per riga in 390 px.
#[test]
fn rows_and_pages() {
    let m = AppMetrics::of(WidthClass::Narrow);
    let of = |len, height: f32| arrange(len, size(px(390.), px(height)), &m);
    assert_eq!(of(0, 800.), (8, 1));
    assert_eq!(of(32, 800.), (8, 1), "senza segni le righe sono otto");
    assert_eq!(of(33, 800.), (8, 2));
    assert_eq!(of(65, 800.), (8, 3));
    assert_eq!(of(9, 40.), (1, 3), "almeno una riga");
    assert_eq!(of(288, 800.), (7, 11), "i segni vanno su due righe");
}
