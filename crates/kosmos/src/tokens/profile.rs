//! Profilo di resa: un asse dei token scelto dall'app all'avvio. [`RenderProfile::Lite`] toglie i costi grafici
//! (ombre grandi, aloni, aura, animazioni d'ambiente) e lascia forma, colore, raggi e movimento. Si deriva qui e basta:
//! i componenti leggono i token e non chiedono il profilo.

use std::time::Duration;

use gpui_kit::{BoxShadow, Hsla, black, point, px};

use super::{Elevation, Palette};
use crate::theme::Theme;

/// Quanto può costare il disegno.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenderProfile {
    /// La resa del tema, invariata.
    #[default]
    Full,
    /// Per GPU e CPU piccole: niente ombre grandi, aloni, aura, sfocature o grana; a schermo fermo niente fotogrammi decorativi.
    Lite,
}

/// Sfocatura dell'unica ombra che resta nel profilo ridotto.
const LITE_BLUR: f32 = 2.;
const CARET_BLUR: f32 = 6.;

impl Palette {
    fn is_lite(&self) -> bool {
        self.profile == RenderProfile::Lite
    }

    /// `false` nel profilo ridotto: le animazioni senza fine che non dicono «sto lavorando» stanno ferme.
    pub fn ambient_motion(&self) -> bool {
        !self.is_lite()
    }

    /// Alone del cursore nelle formule; vuoto nel profilo ridotto.
    pub(crate) fn caret_glow(&self) -> Vec<BoxShadow> {
        if self.is_lite() {
            return Vec::new();
        }
        vec![BoxShadow { color: self.accent.opacity(0.6), offset: point(px(0.), px(0.)), blur_radius: px(CARET_BLUR), spread_radius: px(0.), inset: false }]
    }

    /// Al posto delle ombre di `e` nel profilo ridotto (`None` = profilo pieno): resta solo un filo d'ombra sotto ciò
    /// che galleggia, `dx` per i pannelli ancorati a un lato.
    pub(super) fn lite_shadow(&self, e: Elevation, dx: f32) -> Option<Vec<BoxShadow>> {
        if !self.is_lite() {
            return None;
        }
        let a: f32 = match e {
            Elevation::Flat | Elevation::Card | Elevation::AccentGlow => return Some(Vec::new()),
            Elevation::Float => 0.12,
            Elevation::Modal => 0.18,
        };
        let k: f32 = if self.dark { 3.5 } else { 1. };
        let color: Hsla = black().opacity((a * k).min(0.5));
        let offset = point(px(dx), px(if dx == 0. { 1. } else { 0. }));
        Some(vec![BoxShadow { color, offset, blur_radius: px(LITE_BLUR), spread_radius: px(0.), inset: false }])
    }
}

impl Theme {
    /// Questo tema nel profilo `p`: `Full` è identico.
    pub(crate) fn for_profile(mut self, p: RenderProfile) -> Theme {
        if p == RenderProfile::Lite {
            for palette in [&mut self.light, &mut self.dark] {
                palette.profile = p;
                palette.glow = 0.;
                palette.aura = 0.;
            }
            self.shape.card_shadow = false;
            self.motion.shimmer = Duration::ZERO;
        }
        self
    }
}

#[cfg(test)]
mod tests;
