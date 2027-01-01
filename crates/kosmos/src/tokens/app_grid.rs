//! Misure delle icone di app e della loro griglia, dal mockup approvato da Pneuma per la home: telefono, tablet
//! verticale, tablet orizzontale ([`WidthClass`]).

use gpui_kit::{FontWeight, Hsla, Pixels, black, px, white};

use super::glass::Drop;
use super::{Palette, TypeStyle, WidthClass, contrast, mix};

/// Sagoma dell'icona, sul lato 80 del disegno: esponente della superellisse (raggio metà lato), rientro del percorso
/// dal quadrato e spessore del bordo, a cavallo del percorso.
pub(crate) const APP_ICON_CURVE: f32 = 2.54;
pub(crate) const APP_ICON_INSET: f32 = 1.5;
pub(crate) const APP_ICON_RIM: f32 = 1.6;
/// Rapporto fra lato del glifo centrato e lato dell'icona vettoriale (`AppIcon::glyph`).
pub(crate) const APP_ICON_GLYPH_RATIO: f32 = 0.48;

/// Fermate del bordo, dall'alto in basso: luce sopra, ombra sotto.
pub(crate) fn app_icon_rim() -> [(f32, Hsla); 3] {
    [(0., white().opacity(0.48)), (0.45, white().opacity(0.10)), (1., black().opacity(0.22))]
}

/// Gradiente verticale luminoso (alto, centro, basso, riflesso zenitale) e inchiostro ad alto contrasto del glifo per
/// un'icona piena derivata da `tone` (`Palette::series(i)`).
pub(crate) fn app_icon_tile_colors(tone: Hsla) -> (Hsla, Hsla, Hsla, Hsla, Hsla) {
    let top = mix(tone, white(), 0.24);
    let mid = tone;
    let bottom = mix(tone, black(), 0.28);
    let sheen = white().opacity(0.22);
    let ink = if contrast(white(), tone) >= contrast(black(), tone) { white() } else { black() };
    (top, mid, bottom, sheen, ink)
}

/// Misure di [`crate::touch::AppIcon`] e della sua griglia per una classe di larghezza.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppMetrics {
    pub icon: Pixels,
    /// L'icona nel dock, senza etichetta.
    pub dock_icon: Pixels,
    pub dock_cell: Pixels,
    pub label: TypeStyle,
    /// Stacco fra icona ed etichetta.
    pub label_gap: Pixels,
    pub cell_pad: Pixels,
    /// Raggio dell'anello di focus della cella.
    pub cell_radius: Pixels,
    pub columns: usize,
    pub row_gap: Pixels,
    pub col_gap: Pixels,
    pub pad_x: Pixels,
    pub pad_y: Pixels,
    pub badge: Pixels,
    pub badge_pad: Pixels,
    /// Quanto il distintivo sporge dall'angolo in alto a destra.
    pub badge_out: Pixels,
    pub badge_text: TypeStyle,
}

impl AppMetrics {
    pub fn of(class: WidthClass) -> Self {
        let (icon, dock_icon, text, label_gap, [row_gap, col_gap], [pad_y, pad_x]) = match class {
            WidthClass::Narrow => (56., 52., 12., 6., [8., 6.], [0., 0.]),
            WidthClass::Medium => (84., 64., 14.5, 9., [28., 18.], [4., 6.]),
            WidthClass::Wide => (74., 60., 14.5, 6., [22., 18.], [4., 8.]),
        };
        let type_of = |size: f32, weight: f32| TypeStyle { size: px(size), line_height: px((size * 1.38).round()), weight: FontWeight(weight), tracking: 0. };
        Self {
            icon: px(icon),
            dock_icon: px(dock_icon),
            dock_cell: px(52.),
            label: type_of(text, 500.),
            label_gap: px(label_gap),
            cell_pad: px(2.),
            cell_radius: px(24.),
            columns: 4,
            row_gap: px(row_gap),
            col_gap: px(col_gap),
            pad_x: px(pad_x),
            pad_y: px(pad_y),
            badge: px(22.),
            badge_pad: px(5.),
            badge_out: px(3.),
            badge_text: type_of(12., 600.),
        }
    }

    /// Le stesse misure col testo ingrandito `k` volte (scala dell'utente).
    /// Il badge resta contenuto (`<= 1.25x`) per non coprire l'icona al 200%.
    pub(crate) fn scaled(mut self, k: f32) -> Self {
        self.label.size *= k;
        self.label.line_height *= k;
        let badge_k = k.min(1.25);
        self.badge_text.size *= badge_k;
        self.badge_text.line_height *= badge_k;
        self.badge *= badge_k;
        self
    }

    /// Altezza di una cella con etichetta: uguale per tutte, l'etichetta sta su una riga.
    pub fn cell_height(&self) -> Pixels {
        self.cell_pad * 2. + self.icon + self.label_gap + self.label.line_height
    }
}

impl Palette {
    pub(crate) fn app_icon_drop(&self) -> Drop {
        let (dy, sigma, shrink) = if self.dark { (10., 11., 6.) } else { (10., 10., 8.) };
        self.drop_of(dy, sigma, shrink, (0.45, 0.26))
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{AppMetrics, WidthClass};

    #[test]
    fn approved_measures_per_width_class() {
        let of = |c| {
            let m = AppMetrics::of(c);
            [m.icon, m.dock_icon, m.label.size, m.label_gap, m.row_gap, m.col_gap, m.pad_y, m.pad_x]
        };
        assert_eq!(of(WidthClass::Narrow), [56., 52., 12., 6., 8., 6., 0., 0.].map(px));
        assert_eq!(of(WidthClass::Medium), [84., 64., 14.5, 9., 28., 18., 4., 6.].map(px));
        assert_eq!(of(WidthClass::Wide), [74., 60., 14.5, 6., 22., 18., 4., 8.].map(px));
    }
}
