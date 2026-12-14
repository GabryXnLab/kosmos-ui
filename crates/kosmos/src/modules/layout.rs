use gpui_kit::{App, Global, Pixels, Window};

use crate::Kosmos;

/// Come il guscio dispone la navigazione.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellLayout {
    Rail,
    Dock,
}

/// Rail a sinistra da `dock_below` in su, dock in basso sotto (la soglia è `Shape::dock_below`).
pub fn shell_layout(width: Pixels, dock_below: Pixels) -> ShellLayout {
    if width >= dock_below { ShellLayout::Rail } else { ShellLayout::Dock }
}

/// Colonne di una griglia di card larghe almeno `min_card_w` con `gap` fra l'una e l'altra; mai meno di una,
/// anche con larghezze nulle, negative o non finite.
pub fn grid_columns(width: Pixels, min_card_w: Pixels, gap: Pixels) -> usize {
    let (w, m, g) = (f32::from(width), f32::from(min_card_w), f32::from(gap));
    let unit = m + g;
    if !(w.is_finite() && unit.is_finite()) || w <= 0. || unit <= 0. {
        return 1;
    }
    (((w + g) / unit).floor() as usize).max(1)
}

/// Larghezza utile del contenuto di una pagina: finestra meno ingombro del guscio e margini, entro `max`.
pub fn content_width(viewport: Pixels, inset: Pixels, pad: Pixels, max: Pixels) -> Pixels {
    (viewport - inset - pad * 2.).max(Pixels::ZERO).min(max)
}

/// Ingombro del guscio (rail a sinistra, dock in basso) che `Page` e `CardGrid` leggono per adattarsi.
#[derive(Clone, Copy, Default)]
pub(super) struct ShellInsets {
    pub left: Pixels,
    pub right: Pixels,
    pub bottom: Pixels,
}

impl Global for ShellInsets {}

pub(super) fn insets(cx: &App) -> ShellInsets {
    cx.try_global::<ShellInsets>().copied().unwrap_or_default()
}

/// Larghezza utile del contenuto nella finestra corrente.
pub(super) fn available_width(window: &Window, cx: &App) -> Pixels {
    let s = Kosmos::get(cx).theme.shape;
    content_width(window.viewport_size().width, insets(cx).left + insets(cx).right, s.page_pad, s.content_max_w)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::px;

    #[test]
    fn shell_switches_at_threshold() {
        assert_eq!(shell_layout(px(820.), px(820.)), ShellLayout::Rail);
        assert_eq!(shell_layout(px(819.9), px(820.)), ShellLayout::Dock);
        assert_eq!(shell_layout(px(0.), px(820.)), ShellLayout::Dock);
        assert_eq!(shell_layout(px(2000.), px(820.)), ShellLayout::Rail);
    }

    #[test]
    fn columns_follow_width() {
        assert_eq!(grid_columns(px(1000.), px(272.), px(16.)), 3);
        assert_eq!(grid_columns(px(560.), px(272.), px(16.)), 2);
        assert_eq!(grid_columns(px(559.), px(272.), px(16.)), 1);
    }

    #[test]
    fn columns_exact_fit_counts_gap_once_less() {
        assert_eq!(grid_columns(px(3. * 100. + 2. * 10.), px(100.), px(10.)), 3);
        assert_eq!(grid_columns(px(3. * 100. + 2. * 10. - 0.1), px(100.), px(10.)), 2);
    }

    #[test]
    fn columns_degenerate_widths_give_one() {
        assert_eq!(grid_columns(px(0.), px(272.), px(16.)), 1);
        assert_eq!(grid_columns(px(-50.), px(272.), px(16.)), 1);
        assert_eq!(grid_columns(px(f32::NAN), px(272.), px(16.)), 1);
        assert_eq!(grid_columns(px(100.), px(272.), px(16.)), 1);
    }

    #[test]
    fn columns_degenerate_card_size_gives_one() {
        assert_eq!(grid_columns(px(1000.), px(0.), px(0.)), 1);
        assert_eq!(grid_columns(px(1000.), px(-10.), px(-10.)), 1);
    }

    #[test]
    fn content_width_is_capped_and_never_negative() {
        assert_eq!(content_width(px(2000.), px(236.), px(28.), px(1080.)), px(1080.));
        assert_eq!(content_width(px(1000.), px(236.), px(28.), px(1080.)), px(708.));
        assert_eq!(content_width(px(100.), px(236.), px(28.), px(1080.)), px(0.));
    }

    #[test]
    fn presets_give_four_columns_at_1280_with_rail() {
        for th in [crate::presets::athena(), crate::presets::riftgate_mono()] {
            let s = th.shape;
            let w = content_width(px(1280.), s.rail_w, s.page_pad, s.content_max_w);
            assert_eq!(grid_columns(w, s.card_min_w, px(16.)), 4);
        }
    }
}
