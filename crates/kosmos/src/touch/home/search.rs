//! La ricerca della home: una pillola di vetro che è per intero un campo di testo.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glass, GlassSurface};
use crate::components::interact::focus_ring;
use crate::components::{IconName, TypeStyled, icon};
use crate::inspect::{Inspect, Probe, Role};
use crate::theme::Theme;
use crate::tokens::{MIN_TARGET, SEARCH_MAX_W, WidthClass};
use crate::{Kosmos, Labels};

struct Metrics {
    height: Pixels,
    max_width: Option<Pixels>,
    left: Pixels,
    right: Pixels,
    gap: Pixels,
    icon: Pixels,
    text: Pixels,
}

fn metrics(t: &Theme, class: WidthClass) -> Metrics {
    let (sp, s) = (t.space, t.shape);
    let base = match class {
        WidthClass::Narrow => t.type_scale.small.size,
        WidthClass::Medium | WidthClass::Wide => t.type_scale.body_compact.size,
    };
    Metrics {
        height: MIN_TARGET + sp.s0_5,
        max_width: (class != WidthClass::Wide).then_some(SEARCH_MAX_W),
        left: sp.s4 + sp.s0_5,
        right: sp.s2_5,
        gap: sp.s2_5,
        icon: s.icon_sm + sp.s0_5,
        text: base + s.hairline * 0.5,
    }
}

/// Campo di ricerca a pillola in vetro. Lo stato (testo, segnaposto, eventi) è dell'app.
///
/// Il nome accessibile è il segnaposto dello stato; se è vuoto il componente vi mette il «Cerca» di [`Labels`].
#[derive(IntoElement)]
pub struct SearchPill {
    id: ElementId,
    state: Entity<InputState>,
    accessory: Option<SharedString>,
}

impl SearchPill {
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self { id: id.into(), state: state.clone(), accessory: None }
    }

    /// Etichetta breve in coda, dentro la pillola (dove si cerca: «Locale»).
    pub fn accessory(mut self, text: impl Into<SharedString>) -> Self {
        self.accessory = Some(text.into());
        self
    }
}

impl RenderOnce for SearchPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, sp, s, ty) = (*k.palette(), k.theme.space, k.theme.shape, k.theme.type_scale);
        let m = metrics(&k.theme, WidthClass::of_window(window));
        if self.state.read(cx).presentation().placeholder().is_empty() {
            let text = Labels::get(cx).common.search.clone();
            self.state.update(cx, |s, cx| s.set_placeholder(text, window, cx));
        }
        let state = self.state.read(cx);
        let (name, value) = (state.presentation().placeholder().clone(), state.value());
        let focused = state.focus_handle(cx).contains_focused(window, cx);
        let radius = m.height / 2.;
        // L'icona è il prefisso dell'`Input` e il margine sinistro è il suo: un tocco ovunque lì porta il cursore nel campo.
        let input = Input::new(&self.state)
            .appearance(false)
            .prefix(icon(IconName::Search).size(m.icon).color(p.fg2))
            .map(|i| Styled::h(i, relative(1.)))
            .pl(m.left)
            .pr(Pixels::ZERO)
            .gap(m.gap)
            .type_style(ty.body, Some(m.text))
            .text_color(p.fg);
        let id = self.id.clone();
        GlassSurface::new(ElementId::NamedChild(self.id.into(), "glass".into()))
            .kind(Glass::Pill)
            .flex()
            .items_center()
            .w_full()
            .h(m.height)
            .when_some(m.max_width, |d, w| d.max_w(w))
            .gap(m.gap)
            .pr(m.right)
            .child(div().flex_1().min_w_0().h_full().child(input))
            .when_some(self.accessory, |d, text| {
                d.child(
                    div()
                        .flex_none()
                        .px(sp.s3)
                        .py(sp.s1 + s.hairline)
                        .rounded_full()
                        .bg(p.raised)
                        .text_color(p.fg)
                        .type_style(ty.caption, None)
                        .font_weight(FontWeight::MEDIUM)
                        .child(text),
                )
            })
            .when(focused, |d| d.child(focus_ring(&k, radius, false)))
            .probe(move || Probe::new(Role::TextInput).id(&id).text(value).label(name).focused(focused).focusable(true).interactive(true))
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::metrics;
    use crate::presets::respiro;
    use crate::tokens::WidthClass::{Medium, Narrow, Wide};

    /// Le misure del mockup approvato.
    #[test]
    fn search_measures_follow_the_width_class() {
        let t = respiro();
        for (class, max, text) in [(Narrow, Some(px(600.)), 13.5), (Medium, Some(px(600.)), 14.5), (Wide, None, 14.5)] {
            let m = metrics(&t, class);
            assert_eq!((m.height, m.left, m.right, m.gap, m.icon), (px(50.), px(18.), px(10.), px(10.), px(18.)), "{class:?}");
            assert_eq!((m.max_width, m.text), (max, px(text)), "{class:?}");
        }
    }
}
