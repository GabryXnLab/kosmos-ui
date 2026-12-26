//! Lo stato di Kosmos dà lo stesso tema in qualunque ordine sia stato cambiato.

use gpui_kit::component::theme::Theme as KitTheme;
use gpui_kit::{Hsla, Rgba, TestAppContext};

use super::{Kosmos, install, replace_theme, set_accent, set_accessibility, set_dark, set_render_profile};
use crate::presets;
use crate::tokens::{RenderProfile, contrast};

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    permutations(n - 1)
        .into_iter()
        .flat_map(|p| {
            (0..n).map(move |at| {
                let mut q = p.clone();
                q.insert(at, n - 1);
                q
            })
        })
        .collect()
}

#[gpui_kit::test]
fn every_call_order_gives_the_same_theme(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let window = cx.add_window(|_, _| gpui_kit::Empty);
    let tint: Hsla = Rgba { r: 0.1, g: 0.2, b: 0.8, a: 1. }.into();
    let next = presets::respiro();
    let expected = next.with_accent(tint).high_contrast().readable_accent().scaled(1.25).for_profile(RenderProfile::Lite);
    let orders = permutations(5);
    assert_eq!(orders.len(), 120);
    for order in orders {
        window
            .update(cx, |_, window, cx| {
                install(presets::athena(), false, cx);
                for op in &order {
                    match op {
                        0 => set_dark(true, window, cx),
                        1 => set_accessibility(true, 1.25, cx),
                        2 => set_render_profile(RenderProfile::Lite, cx),
                        3 => replace_theme(next, cx),
                        _ => set_accent(Some(tint), cx),
                    }
                }
                let k = *Kosmos::get(cx);
                assert!(k.dark && k.theme == expected, "{order:?}");
                assert_eq!(KitTheme::global(cx).colors.primary, k.palette().primary, "{order:?}");
                // Senza accento si torna a quello del tema.
                set_accent(None, cx);
                assert_eq!(Kosmos::get(cx).theme, next.high_contrast().scaled(1.25).for_profile(RenderProfile::Lite), "{order:?}");
            })
            .unwrap();
    }
}

/// Le tinte peggiori (bianco, nero, giallo, blu scuro, grigio medio) si leggono comunque, anche con l'alto contrasto.
#[gpui_kit::test]
fn any_chosen_accent_is_readable_live(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        for theme in [presets::athena(), presets::respiro()] {
            for dark in [false, true] {
                install(theme, dark, cx);
                for (r, g, b) in [(1., 1., 1.), (0., 0., 0.), (1., 1., 0.), (0., 0., 0.4), (0.5, 0.5, 0.5)] {
                    crate::set_accent(Some(Rgba { r, g, b, a: 1. }.into()), cx);
                    for high_contrast in [false, true] {
                        set_accessibility(high_contrast, 1., cx);
                        let p = *Kosmos::get(cx).palette();
                        for bg in [p.bg, p.surface, p.raised, p.float] {
                            let c = contrast(p.accent, bg);
                            assert!(c >= 4.5, "{} scuro={dark} alto={high_contrast} ({r}, {g}, {b}): {c}", theme.name);
                        }
                        assert!(contrast(p.on_accent, p.accent) >= 4.5 && contrast(p.on_primary, p.primary) >= 4.5);
                    }
                }
            }
        }
    });
}
