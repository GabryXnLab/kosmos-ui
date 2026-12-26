//! Densità da tocco: un asse a parte, applicabile a ogni preset. Alza le misure dei controlli, non il disegno di
//! interruttori, caselle e cursori: quelli allargano solo l'area che risponde al dito.

use gpui_kit::Pixels;

use crate::theme::{Kosmos, Theme};
use crate::tokens::Controls;
use crate::touch::MIN_TARGET;

impl Theme {
    /// Il tema con `min_target`, `control_h_*` e `row_h` almeno a [`MIN_TARGET`](crate::touch::MIN_TARGET).
    /// Va applicato dopo [`Theme::scaled`]: una scala sotto 1 applicata dopo riporterebbe le misure sotto il minimo.
    pub fn touch(mut self) -> Theme {
        self.controls.min_target = self.controls.min_target.max(MIN_TARGET);
        let s = &mut self.shape;
        for p in [&mut s.control_h_xs, &mut s.control_h_sm, &mut s.control_h, &mut s.control_h_lg, &mut s.row_h] {
            *p = (*p).max(MIN_TARGET);
        }
        self
    }
}

impl Controls {
    /// Il tema chiede bersagli da dito: i controlli disegnati piccoli allargano la loro area.
    pub(crate) fn for_finger(&self) -> bool {
        self.min_target >= MIN_TARGET
    }
}

impl Kosmos {
    /// Altezza di un'etichetta compatta che non si tocca: quella dei controlli piccoli, che la densità da tocco però
    /// alza al bersaglio del dito; lì la dà il testo.
    pub(crate) fn tag_h(&self) -> Pixels {
        let t = &self.theme;
        if t.controls.for_finger() { t.type_scale.small.line_height + t.space.s1_5 } else { t.shape.control_h_xs }
    }
}

#[cfg(test)]
mod tests {
    use crate::presets;
    use crate::touch::MIN_TARGET;

    #[test]
    fn touch_raises_every_control_height_of_every_preset() {
        for t in [presets::athena(), presets::riftgate_mono(), presets::iris(), presets::respiro()] {
            let (drawn, t) = (t.controls.switch_h, t.touch());
            let s = t.shape;
            for h in [s.control_h_xs, s.control_h_sm, s.control_h, s.control_h_lg, s.row_h, t.controls.min_target] {
                assert!(h >= MIN_TARGET, "{}: {h:?}", t.name);
            }
            assert_eq!(t.controls.switch_h, drawn, "{}: il disegno non si gonfia", t.name);
        }
    }

    #[test]
    fn respiro_is_already_touch_and_the_others_are_not() {
        let r = presets::respiro();
        assert!(r.shape.control_h_xs >= MIN_TARGET && r.controls.for_finger());
        for t in [presets::athena(), presets::riftgate_mono(), presets::iris()] {
            assert!(!t.controls.for_finger(), "{}", t.name);
        }
    }
}
