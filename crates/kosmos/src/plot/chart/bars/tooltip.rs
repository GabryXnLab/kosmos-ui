//! Scheda al passaggio di `BarChart`.

use gpui_kit::*;

use super::{BarChart, Mode, inner_area, margins};
use super::super::shared::{card, floating};
use crate::{Labels, Palette};

impl BarChart {
    /// Parti non misurate: «—» fuori barra.
    pub fn unmeasured(mut self) -> Self {
        self.unmeasured = true;
        self
    }

    /// Nome in legenda: con `unmeasured` una serie senza alcun valore finito porta «—».
    pub(in crate::plot::chart) fn legend_name(&self, i: usize) -> SharedString {
        let s = &self.series[i];
        if self.unmeasured && !s.values.iter().any(|v| v.is_finite()) { format!("{} —", s.name).into() } else { s.name.clone() }
    }

    pub(super) fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (c, frame) = (self.hover?, self.frame?);
        let area = inner_area(frame, self.vertical, self.reference.is_some(), !self.sub.is_empty());
        let l = Labels::get(cx);
        let dec = l.decimal;
        let mut rows: Vec<_> = self
            .series
            .iter()
            .enumerate()
            .filter(|(i, s)| !self.hidden[*i] && s.values.get(c).is_some_and(|v| v.is_finite() || self.unmeasured))
            .map(|(i, s)| (self.color(i, p), s.name.clone(), if s.values[c].is_finite() { self.v_text(s.values[c], None, dec) } else { "—".to_string() }))
            .collect();
        if rows.is_empty() {
            return None;
        }
        if self.mode == Mode::Stacked && rows.len() > 1 {
            let total: f64 = self.spans.iter().filter_map(|s| s.get(c)).map(|&(a, b)| b - a).sum();
            rows.push((p.fg3, l.chart.total.clone(), self.v_text(total, None, dec)));
        }
        let lay = self.layout(area);
        let mid = lay.pitch * (c as f32 + 0.5);
        let (margin_l, _, margin_t, _) = margins(self.vertical, self.reference.is_some(), !self.sub.is_empty());
        let (sx, reach, top) = if self.vertical { (margin_l + mid, lay.bar * 0.5 + 10., margin_t + 6.) } else { (margin_l + f32::from(area.size.width) * 0.45, 0., margin_t + mid + lay.bar * 0.5 + 4.) };
        Some(floating(card(self.cats[c].to_string(), rows, p, mono), sx, reach, top, frame.size.width, self.vertical, cx))
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, VisualTestContext};

    use super::super::super::env_tests::{english, open};
    use super::super::{BarChart, Bars};

    #[gpui_kit::test]
    fn value_labels_follow_the_language(cx: &mut TestAppContext) {
        let (c, mut v) = open(cx, BarChart::new().categories(["a"]).series(vec![Bars::new("x", vec![38.5])]).value_labels());
        let text = |v: &VisualTestContext| c.read_with(v, |c, _| format!("{:?}", c.end_text));
        assert!(text(&v).contains("38,5"), "{}", text(&v));
        english(&mut v);
        assert!(text(&v).contains("\"38.5"), "{}", text(&v));
    }
}
