//! Logica pura dell'area di lavoro: quando il pannello diventa cassetto e quanto è largo.

use crate::panels::clamp_pixels;

/// Larghezza iniziale, minima e massima del pannello sinistro affiancato al canvas (px).
pub const PANEL_DEFAULT: f32 = 320.;
pub const PANEL_MIN: f32 = 240.;
pub const PANEL_MAX: f32 = 480.;
/// Il canvas non scende sotto questa larghezza: prima si stringe il pannello.
pub const CANVAS_MIN: f32 = 320.;
/// Sotto questa larghezza di finestra il pannello non affianca più il canvas: sta sopra come cassetto.
pub const DRAWER_BELOW: f32 = 900.;
/// Del canvas resta visibile almeno questa striscia a destra del cassetto (il tocco lì lo chiude).
const DRAWER_PEEK: f32 = 56.;

/// Come si mostra il pannello sinistro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelPlacement {
    /// Affiancato al canvas, ridimensionabile con la maniglia.
    Docked,
    /// Sopra il canvas, con velo cliccabile e pulsante di chiusura.
    Drawer,
}

/// Cassetto sotto `below` px di finestra, affiancato da `below` in su.
pub fn panel_mode(width: f32, below: f32) -> PanelPlacement {
    if width < below { PanelPlacement::Drawer } else { PanelPlacement::Docked }
}

/// Larghezza del pannello affiancato: quella richiesta dentro `[PANEL_MIN, PANEL_MAX]`, e il canvas tiene `CANVAS_MIN`.
pub fn docked_width(requested: f32, total: f32) -> f32 {
    clamp_pixels(requested, total, PANEL_MIN, PANEL_MAX, CANVAS_MIN)
}

/// Larghezza del cassetto: come il pannello, ma lascia sempre una striscia di canvas visibile.
pub fn drawer_width(requested: f32, total: f32) -> f32 {
    let room = (total - DRAWER_PEEK).max(0.);
    requested.clamp(PANEL_MIN, PANEL_MAX).min(room)
}

/// Il dock sta sopra velo e cassetto (come il mockup, z 40 contro 30): con il cassetto aperto i tasti restano liberi.
/// Altrimenti vive dentro la card del canvas, sotto ogni altro strato.
pub fn dock_over_drawer(mode: PanelPlacement, panel_open: bool) -> bool {
    mode == PanelPlacement::Drawer && panel_open
}

/// La pillola d'apertura compare solo quando il pannello è un cassetto chiuso e l'app ha dato il testo.
pub fn pill_visible(mode: PanelPlacement, panel_open: bool, has_label: bool) -> bool {
    mode == PanelPlacement::Drawer && !panel_open && has_label
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_below_threshold_only() {
        assert_eq!(panel_mode(760., DRAWER_BELOW), PanelPlacement::Drawer);
        assert_eq!(panel_mode(899., DRAWER_BELOW), PanelPlacement::Drawer);
        assert_eq!(panel_mode(900., DRAWER_BELOW), PanelPlacement::Docked);
        assert_eq!(panel_mode(1280., DRAWER_BELOW), PanelPlacement::Docked);
    }

    #[test]
    fn docked_width_has_limits() {
        assert_eq!(docked_width(320., 1280.), 320.);
        assert_eq!(docked_width(100., 1280.), PANEL_MIN);
        assert_eq!(docked_width(900., 1280.), PANEL_MAX);
        // finestra stretta: il canvas tiene il suo minimo
        assert_eq!(docked_width(480., 700.), 380.);
    }

    #[test]
    fn drawer_leaves_a_strip_of_canvas() {
        assert_eq!(drawer_width(320., 760.), 320.);
        assert_eq!(drawer_width(600., 760.), PANEL_MAX);
        assert_eq!(drawer_width(320., 340.), 284.);
        assert_eq!(drawer_width(320., 20.), 0.);
    }

    #[test]
    fn dock_is_above_drawer_only_when_drawer_is_open() {
        use PanelPlacement::*;
        assert!(dock_over_drawer(Drawer, true));
        assert!(!dock_over_drawer(Drawer, false));
        assert!(!dock_over_drawer(Docked, true));
    }

    #[test]
    fn pill_only_for_closed_drawer_with_label() {
        use PanelPlacement::*;
        assert!(pill_visible(Drawer, false, true));
        assert!(!pill_visible(Drawer, true, true));
        assert!(!pill_visible(Docked, false, true));
        assert!(!pill_visible(Drawer, false, false));
    }
}
