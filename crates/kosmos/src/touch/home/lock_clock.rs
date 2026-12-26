//! L'ora grande del blocco. Il testo lo dà l'app (formato e orologio sono suoi): qui solo come si disegna.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;
use crate::inspect::{Inspect, Probe, Role as Node};
use crate::tokens::WidthClass;
use crate::tokens::lock::{CLOCK_DIGIT, CLOCK_LINE, CLOCK_TRACKING, clock_size};

/// Cifre a larghezza fissa e spaziatura stretta: al cambio di minuto non si muove nulla. La misura segue la classe di
/// larghezza della finestra. Si annuncia come un'etichetta sola con l'ora intera.
#[derive(IntoElement)]
pub struct LockClock {
    id: ElementId,
    time: SharedString,
}

impl LockClock {
    pub fn new(id: impl Into<ElementId>, time: impl Into<SharedString>) -> Self {
        Self { id: id.into(), time: time.into() }
    }
}

impl RenderOnce for LockClock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = Kosmos::get(cx).palette().fg;
        let size = clock_size(WidthClass::of_window(window));
        let glyphs = self.time.chars().map(|c| {
            div()
                .flex_none()
                .flex()
                .justify_center()
                .when(c.is_ascii_digit(), |d| d.w(size * CLOCK_DIGIT))
                .mr(-(size * CLOCK_TRACKING))
                .child(SharedString::from(c.to_string()))
        });
        let time = self.time.clone();
        div()
            .id(self.id)
            .role(Role::Label)
            .aria_value(self.time.clone())
            .flex()
            .flex_none()
            .whitespace_nowrap()
            .map(|d| crate::components::TypeStyled::text_fit(d, size))
            .line_height(relative(CLOCK_LINE))
            .font_weight(FontWeight::SEMIBOLD)
            .map(crate::components::TypeStyled::tabular)
            .text_color(color)
            .children(glyphs)
            .probe(move || Probe::new(Node::Heading).text(time))
    }
}
