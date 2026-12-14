use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{enter_done, enter_progress, stagger_delay};
use crate::Kosmos;

/// Ingresso a cascata: dissolvenza e spostamento di `Motion::enter_dy` dall'alto, con ritardo `indice · Motion::stagger`
/// (fermo a `STAGGER_MAX`), solo al primo montaggio. Con il movimento ridotto compare subito; a ingresso finito non
/// chiede più fotogrammi. `id` è il nome del gruppo (unico nella pagina), l'indice distingue gli elementi.
///
/// ```ignore
/// Stagger::new("kpi", i).child(MetricTile::new(..))
/// ```
#[derive(IntoElement)]
pub struct Stagger {
    id: SharedString,
    index: usize,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Stagger {
    pub fn new(id: impl Into<SharedString>, index: usize) -> Self {
        Self { id: id.into(), index, style: StyleRefinement::default(), children: Vec::new() }
    }
}

/// Dimensioni di layout della cella (`.w_full()`, `.h_full()`) senza un `div` in più.
impl Styled for Stagger {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Stagger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Stagger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let m = Kosmos::get(cx).theme.motion;
        let reduce = cx.reduce_motion();
        let born = window.use_keyed_state(ElementId::NamedInteger(self.id, self.index as u64), cx, |_, _| Instant::now());
        let elapsed = born.read(cx).elapsed();
        let delay = stagger_delay(self.index, m.stagger);
        let running = !enter_done(elapsed, delay, m.slow, reduce);
        let t = enter_progress(elapsed, delay, m.slow, m.appear, reduce);
        if running {
            window.request_animation_frame();
        }
        let mut el = div()
            .flex()
            .flex_col()
            .min_w_0()
            .when(running, |d| d.relative().top(m.enter_dy * (1. - t)).opacity(t.clamp(0., 1.)))
            .children(self.children);
        el.style().refine(&self.style);
        el
    }
}
