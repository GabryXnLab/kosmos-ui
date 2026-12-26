//! Misure e colori delle superfici traslucide che poggiano su uno sfondo ([`crate::touch::GlassSurface`]).
//! Raggi e ombre valgono per curve continue: a pari aspetto un arco di cerchio vuole un raggio [`ARC`] volte minore.

use gpui_kit::{Hsla, white};

use super::Palette;

/// Forma e densità del vetro.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glass {
    /// Schede e riquadri della home.
    #[default]
    Card,
    /// Pannelli con molto testo: più coprente, raggio più grande.
    Strong,
    /// Dock flottante.
    Dock,
    /// Pillola (ricerca, attività in corso): estremità tonde.
    Pill,
}

/// Ombra portata: scostamento, deviazione della gaussiana, ritiro della sagoma, opacità del nero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drop {
    pub dy: f32,
    pub sigma: f32,
    pub shrink: f32,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlassStyle {
    pub tint: Hsla,
    pub border: Hsla,
    /// Filo di luce sotto il bordo superiore.
    pub rim: Hsla,
    /// Raggio della curva; il disegno lo limita a metà del lato corto.
    pub radius: f32,
    /// Esponente della superellisse: 2 = arco di cerchio.
    pub curve: f32,
    pub drop: Drop,
}

/// Sfocatura dello sfondo sotto le superfici (deviazione, px logici) e saturazione della copia sfocata.
pub(crate) const BACKDROP_SIGMA: f32 = 30.;
pub(crate) const BACKDROP_SATURATION: f32 = 1.8;
/// Contrasto minimo del testo del tema sullo sfondo nudo.
pub(crate) const TEXT_CONTRAST: f32 = 4.5;
/// Rapporto fra il raggio della curva continua e quello dell'arco che le somiglia di più.
pub(crate) const ARC: f32 = 1.6;
const SQUIRCLE: f32 = 4.;

impl Glass {
    fn radius(self) -> f32 {
        match self {
            Glass::Card => 48.,
            Glass::Strong | Glass::Dock => 60.,
            Glass::Pill => 999.,
        }
    }
}

impl Palette {
    pub(crate) fn glass(&self, g: Glass) -> GlassStyle {
        let (dark, light) = match g {
            Glass::Card => (0.58, 0.68),
            Glass::Strong => (0.78, 0.84),
            Glass::Dock => (0.56, 0.66),
            Glass::Pill => (0.66, 0.78),
        };
        let (dy, sigma, shrink, a) = match g {
            Glass::Card | Glass::Pill => (14., 17., 12., (0.44, 0.16)),
            Glass::Strong => (24., 27., 16., (0.56, 0.22)),
            Glass::Dock => (20., 23., 14., (0.54, 0.20)),
        };
        GlassStyle {
            tint: if self.dark { self.bg.opacity(dark) } else { self.surface.opacity(light) },
            border: self.line_strong,
            rim: white().opacity(if self.dark { 0.20 } else { 0.92 }),
            radius: g.radius(),
            curve: if g == Glass::Pill { 2. } else { SQUIRCLE },
            drop: self.drop_of(dy, sigma, shrink, a),
        }
    }

    /// Uguale in ogni profilo di resa: l'ombra sta già dentro l'unica immagine della superficie, non costa una passata sua.
    pub(crate) fn drop_of(&self, dy: f32, sigma: f32, shrink: f32, (dark, light): (f32, f32)) -> Drop {
        Drop { dy, sigma, shrink, alpha: if self.dark { dark } else { light } }
    }
}

#[cfg(test)]
mod tests {
    use super::Glass;
    use crate::{RenderProfile, presets};

    /// Il profilo ridotto disegna lo stesso vetro, ombra compresa.
    #[test]
    fn lite_profile_keeps_the_same_glass() {
        let full = presets::respiro();
        let lite = full.for_profile(RenderProfile::Lite);
        for g in [Glass::Card, Glass::Strong, Glass::Dock, Glass::Pill] {
            for (a, b) in [(full.dark, lite.dark), (full.light, lite.light)] {
                assert_eq!(a.glass(g), b.glass(g));
                assert!(b.glass(g).drop.alpha > 0.);
            }
        }
    }
}
