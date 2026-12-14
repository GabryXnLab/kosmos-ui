//! Scala di spaziatura: griglia fissa di 4 px con mezzi passi (`s1` = 4 px in ogni tema, non legata al corpo del testo),
//! nomi come le utility di GPUI (`.gap_2()` → `.gap(sp.s2)`). Un componente la legge dal tema (`Kosmos::get(cx).theme.space`), mai un `px(N)` di spaziatura.

use gpui_kit::{Pixels, px};

/// Passi della scala; la densità del preset decide i valori ([`Space::comfortable`], [`Space::compact`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub s0_5: Pixels,
    pub s1: Pixels,
    pub s1_5: Pixels,
    pub s2: Pixels,
    pub s2_5: Pixels,
    pub s3: Pixels,
    pub s3_5: Pixels,
    pub s4: Pixels,
    pub s5: Pixels,
    pub s6: Pixels,
    pub s8: Pixels,
    pub s10: Pixels,
    pub s12: Pixels,
}

impl Space {
    /// Densità comoda (Athena): griglia fissa di 4 px, ogni passo vale il suo nome × 4 px (`s2` = 8 px, `s3` = 12 px),
    /// qualunque sia il corpo del testo del tema. Solo [`Theme::scaled`](crate::Theme::scaled) la moltiplica.
    pub fn comfortable() -> Self {
        Self::from_px([2., 4., 6., 8., 10., 12., 14., 16., 20., 24., 32., 40., 48.])
    }

    /// Densità compatta (Riftgate Mono): fino a `s2_5` come la comoda, da `s3` in su il passo precedente della griglia.
    pub fn compact() -> Self {
        Self::from_px([2., 4., 6., 8., 10., 10., 12., 14., 16., 20., 24., 32., 40.])
    }

    fn from_px(v: [f32; 13]) -> Self {
        let [a, b, c, d, e, f, g, h, i, l, m, n, o] = v.map(px);
        Self { s0_5: a, s1: b, s1_5: c, s2: d, s2_5: e, s3: f, s3_5: g, s4: h, s5: i, s6: l, s8: m, s10: n, s12: o }
    }

    /// I passi in ordine crescente di nome (per i test e per `dev_tokens`).
    pub fn steps(&self) -> [(&'static str, Pixels); 13] {
        [
            ("s0_5", self.s0_5), ("s1", self.s1), ("s1_5", self.s1_5), ("s2", self.s2), ("s2_5", self.s2_5), ("s3", self.s3),
            ("s3_5", self.s3_5), ("s4", self.s4), ("s5", self.s5), ("s6", self.s6), ("s8", self.s8), ("s10", self.s10), ("s12", self.s12),
        ]
    }

    #[cfg(feature = "dev-tokens")]
    pub(crate) fn slots(&mut self) -> [(&'static str, &mut Pixels); 13] {
        [
            ("s0_5", &mut self.s0_5), ("s1", &mut self.s1), ("s1_5", &mut self.s1_5), ("s2", &mut self.s2), ("s2_5", &mut self.s2_5),
            ("s3", &mut self.s3), ("s3_5", &mut self.s3_5), ("s4", &mut self.s4), ("s5", &mut self.s5), ("s6", &mut self.s6),
            ("s8", &mut self.s8), ("s10", &mut self.s10), ("s12", &mut self.s12),
        ]
    }
}

/// Un passo della scala per nome, per le primitive di layout (`Row::new().gap(Spacing::S2)`): mai una misura libera.
/// `S0` è l'assenza di distanza; gli altri valgono il campo omonimo di [`Space`] nella densità del tema.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Spacing {
    #[default]
    S0,
    S0_5,
    S1,
    S1_5,
    S2,
    S2_5,
    S3,
    S3_5,
    S4,
    S5,
    S6,
    S8,
    S10,
    S12,
}

impl Spacing {
    /// I 14 passi in ordine crescente (per i test e per la vetrina).
    pub const ALL: [Spacing; 14] = [
        Self::S0, Self::S0_5, Self::S1, Self::S1_5, Self::S2, Self::S2_5, Self::S3, Self::S3_5, Self::S4, Self::S5, Self::S6, Self::S8,
        Self::S10, Self::S12,
    ];
}

impl Space {
    /// Il valore del passo `s` in questa scala.
    pub fn at(&self, s: Spacing) -> Pixels {
        match s {
            Spacing::S0 => Pixels::ZERO,
            Spacing::S0_5 => self.s0_5,
            Spacing::S1 => self.s1,
            Spacing::S1_5 => self.s1_5,
            Spacing::S2 => self.s2,
            Spacing::S2_5 => self.s2_5,
            Spacing::S3 => self.s3,
            Spacing::S3_5 => self.s3_5,
            Spacing::S4 => self.s4,
            Spacing::S5 => self.s5,
            Spacing::S6 => self.s6,
            Spacing::S8 => self.s8,
            Spacing::S10 => self.s10,
            Spacing::S12 => self.s12,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{Space, Spacing};
    use crate::presets;

    #[test]
    fn spacing_matches_the_named_steps() {
        for sp in [Space::comfortable(), Space::compact()] {
            assert_eq!(sp.at(Spacing::S0), px(0.));
            for (s, (_, v)) in Spacing::ALL[1..].iter().zip(sp.steps()) {
                assert_eq!(sp.at(*s), v, "{s:?}");
            }
        }
    }

    #[test]
    fn steps_are_monotone_in_both_densities() {
        for sp in [Space::comfortable(), Space::compact()] {
            for w in sp.steps().windows(2) {
                assert!(w[0].1 <= w[1].1, "{} > {}", w[0].0, w[1].0);
            }
        }
    }

    #[test]
    fn s1_is_4px_in_every_preset_and_compact_never_exceeds_comfortable() {
        for t in [presets::athena(), presets::riftgate_mono()] {
            assert_eq!(t.space.s1, px(4.), "{}", t.name);
        }
        for ((n, a), (_, b)) in Space::compact().steps().into_iter().zip(Space::comfortable().steps()) {
            assert!(a <= b, "{n}: compatta {a:?} > comoda {b:?}");
        }
        assert!(Space::compact().s4 < Space::comfortable().s4);
    }
}
