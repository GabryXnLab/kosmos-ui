use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::count_at;
use crate::Labels;
use crate::plot::metric_text;
use crate::{Easing, Kosmos};

#[derive(Clone, Copy)]
struct Count {
    from: f64,
    target: f64,
    since: Instant,
}

impl Count {
    fn at(v: f64) -> Self {
        Self { from: v, target: v, since: Instant::now() }
    }

    fn value(&self, m: &crate::Motion, reduce: bool) -> f64 {
        count_at(self.from, self.target, self.since.elapsed(), m.slow, Easing::EaseOut, reduce)
    }
}

/// Valore da mostrare ora per un numero che conta verso `target` (`Motion::slow`, partendo da dove si trovava).
/// Il primo valore compare senza animazione; ignoto (`None` o non finito) resta `None` e azzera lo stato, quindi il
/// numero che torna noto non parte da un valore vecchio. Con il movimento ridotto è sempre `target`.
pub fn count_value(id: &ElementId, target: Option<f64>, window: &mut Window, cx: &mut App) -> Option<f64> {
    let target = target.filter(|v| v.is_finite());
    let m = Kosmos::get(cx).theme.motion;
    let reduce = cx.reduce_motion();
    let state = window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "count".into()), cx, move |_, _| target.map(Count::at));
    state.update(cx, |s, _| match (target, s.as_mut()) {
        (None, _) => *s = None,
        (Some(v), None) => *s = Some(Count::at(v)),
        (Some(v), Some(c)) if c.target != v => {
            *c = if reduce { Count::at(v) } else { Count { from: c.value(&m, false), target: v, since: Instant::now() } };
        }
        _ => {}
    });
    let c = (*state.read(cx))?;
    if !reduce && c.since.elapsed() < m.slow && c.from != c.target {
        window.request_animation_frame();
    }
    Some(c.value(&m, reduce))
}

/// Numero che conta da quello vecchio al nuovo: formattazione di `MetricTile` (`metric_text`), ignoto «—»
/// senza animazione. Eredita stile del testo dal genitore.
#[derive(IntoElement)]
pub struct CountUp {
    id: ElementId,
    value: Option<f64>,
}

impl CountUp {
    pub fn new(id: impl Into<ElementId>, value: Option<f64>) -> Self {
        Self { id: id.into(), value }
    }
}

impl RenderOnce for CountUp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = count_value(&self.id, self.value, window, cx);
        div().child(metric_text(shown, Labels::get(cx).decimal))
    }
}
