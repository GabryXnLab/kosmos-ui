use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, SharedString, Window};

use super::{ProgressBar, Text, Tone};
use crate::format_number_in;
use crate::labels::fill;
use crate::{Ink, Items, Justify, Labels, Row, Spacing, Stack};

/// Oltre questa quota del tetto la barra avvisa.
const NEAR: f64 = 0.8;

/// Quota spesa e tono. Senza tetto (o senza spesa misurata) non c'è una quota; un tetto a zero è già raggiunto.
fn usage(spent: Option<f64>, cap: Option<f64>) -> (Option<f32>, Tone) {
    let (Some(spent), Some(cap)) = (spent.filter(|s| s.is_finite()), cap.filter(|c| c.is_finite())) else {
        return (None, Tone::Unknown);
    };
    let share = if cap > 0. { spent / cap } else { 1. };
    let tone = if share >= 1. {
        Tone::Err
    } else if share >= NEAR {
        Tone::Warn
    } else {
        Tone::Accent
    };
    (Some(share.clamp(0., 1.) as f32), tone)
}

/// Spesa contro il suo tetto: nome a sinistra, «speso di tetto» a destra e la barra sotto, che avvisa da quattro
/// quinti in su ed è d'errore al tetto. Spesa `None` = non misurata («—», traccia vuota); tetto `None` = nessun limite.
#[derive(IntoElement)]
pub struct BudgetBar {
    label: SharedString,
    spent: Option<f64>,
    cap: Option<f64>,
    unit: Option<SharedString>,
    decimals: usize,
    id: Option<ElementId>,
}

impl BudgetBar {
    pub fn new(label: impl Into<SharedString>, spent: Option<f64>, cap: Option<f64>) -> Self {
        Self { label: label.into(), spent, cap, unit: None, decimals: 0, id: None }
    }

    /// Unità dopo l'ultimo numero («€», «kWh»).
    pub fn unit(mut self, u: impl Into<SharedString>) -> Self {
        self.unit = Some(u.into());
        self
    }

    /// Cifre decimali (default 0).
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = d;
        self
    }

    /// Con un id la barra scorre al nuovo valore.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    fn figures(&self, labels: &Labels) -> String {
        let number = |v: f64, unit| format_number_in(v, self.decimals, unit, labels.decimal);
        let unit = self.unit.as_deref();
        match (self.spent, self.cap) {
            (spent, Some(cap)) => {
                let spent = spent.map_or("—".into(), |s| number(s, None));
                fill(&fill(&labels.common.count_of, "a", spent), "b", number(cap, unit))
            }
            (Some(spent), None) => fill(&labels.common.no_limit, "a", number(spent, unit)),
            (None, None) => "—".into(),
        }
    }
}

impl RenderOnce for BudgetBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (share, tone) = usage(self.spent, self.cap);
        let figures = self.figures(Labels::get(cx));
        let text = Text::numeric(figures);
        let text = match tone {
            Tone::Warn | Tone::Err => text.tone(tone),
            Tone::Unknown if self.spent.is_none() => text.ink(Ink::Fg3),
            _ => text.ink(Ink::Fg2),
        };
        let bar = ProgressBar::new(share).tone(tone);
        Stack::new()
            .gap(Spacing::S1)
            .child(
                Row::new()
                    .gap(Spacing::S2)
                    .items(Items::Center)
                    .justify(Justify::Between)
                    .child(Text::caption(self.label).ink(Ink::Fg2))
                    .child(text),
            )
            .child(match self.id {
                Some(id) => bar.id(id),
                None => bar,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{BudgetBar, Tone, usage};
    use crate::Labels;

    #[test]
    fn the_tone_follows_the_share_of_the_cap() {
        assert_eq!(usage(Some(10.), Some(100.)), (Some(0.1), Tone::Accent));
        assert_eq!(usage(Some(80.), Some(100.)), (Some(0.8), Tone::Warn));
        assert_eq!(usage(Some(130.), Some(100.)), (Some(1.), Tone::Err));
        assert_eq!(usage(Some(0.), Some(0.)), (Some(1.), Tone::Err));
    }

    #[test]
    fn an_unknown_spend_or_no_cap_is_not_a_share() {
        assert_eq!(usage(None, Some(100.)), (None, Tone::Unknown));
        assert_eq!(usage(Some(5.), None), (None, Tone::Unknown));
        assert_eq!(usage(Some(f64::NAN), Some(1.)), (None, Tone::Unknown));
        let labels = Labels::italian();
        let figures = |spent, cap| BudgetBar::new("", spent, cap).unit("€").figures(&labels);
        assert_eq!(figures(None, Some(50.)), "— di 50 €");
        assert_eq!(figures(Some(5.), None), "5 €, senza tetto");
        assert_eq!(figures(None, None), "—");
    }
}
