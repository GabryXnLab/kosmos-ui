//! L'attività in corso (un timer) nella barra di stato: una pastiglia di vetro con un bersaglio più grande di lei.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glass, GlassSurface};
use crate::components::interact::Control;
use crate::components::{OnClick, TypeStyled, mono_number};
use crate::inspect::Role;
use crate::theme::Theme;
use crate::tokens::{MIN_TARGET, TypeStyle, WidthClass};
use crate::Kosmos;

struct Metrics {
    height: Pixels,
    side: Pixels,
    gap: Pixels,
    dot: Pixels,
    /// Aria del bersaglio attorno alla pastiglia, ai lati.
    target_side: Pixels,
    text: TypeStyle,
}

fn metrics(t: &Theme, class: WidthClass) -> Metrics {
    let (sp, s) = (t.space, t.shape);
    Metrics {
        height: sp.s8,
        // Il bordo del vetro non occupa posto: il suo filetto si somma al margine.
        side: sp.s3_5 + s.hairline,
        gap: sp.s1_5 + s.hairline,
        dot: sp.s2,
        target_side: sp.s1,
        text: match class {
            WidthClass::Narrow => t.type_scale.caption,
            WidthClass::Medium | WidthClass::Wide => t.type_scale.small,
        },
    }
}

/// Pastiglia di un'attività in corso: punto d'accento, nome e cifre (il tempo che resta). Si tocca su almeno 48×48.
///
/// Il nome accessibile è «nome, cifre»; testo e cifre sono dell'app.
#[derive(IntoElement)]
pub struct ActivityPill {
    id: ElementId,
    text: SharedString,
    digits: SharedString,
    on_click: Option<OnClick>,
}

impl ActivityPill {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>, digits: impl Into<SharedString>) -> Self {
        Self { id: id.into(), text: text.into(), digits: digits.into(), on_click: None }
    }

    /// Cosa succede toccandola (aprire la tendina).
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ActivityPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let m = metrics(&k.theme, WidthClass::of_window(window));
        let mono = k.theme.fonts.mono;
        let name = SharedString::from(format!("{}, {}", self.text, self.digits));
        let glass = ElementId::NamedChild(self.id.clone().into(), "glass".into());
        let (text, digits) = (self.text, self.digits);
        let pill_h = m.height.min(MIN_TARGET - k.theme.space.s2);
        let mut text_style = m.text;
        // Anche col testo ingrandito al 200%, la pastiglia resta entro i 48 px della barra di stato.
        let max_lh = pill_h - k.theme.space.s1_5;
        if text_style.line_height > max_lh && f32::from(text_style.line_height) > 0. {
            let ratio = f32::from(max_lh) / f32::from(text_style.line_height);
            text_style.size *= ratio;
            text_style.line_height = max_lh;
        }
        Control::new(self.id, name.clone(), Role::Pill).named(name).own_press().activate(self.on_click).build(MIN_TARGET / 2., window, cx, move |lv, d| {
            let pill = GlassSurface::new(glass)
                .kind(Glass::Pill)
                .flex()
                .items_center()
                .h(pill_h)
                .max_h(MIN_TARGET)
                .overflow_hidden()
                .px(m.side)
                .gap(m.gap)
                .text_color(p.fg)
                .type_style(text_style, None)
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .child(div().flex_none().size(m.dot).rounded_full().bg(p.accent))
                .child(text)
                .child(mono_number(&digits, mono).tabular().font_weight(FontWeight::SEMIBOLD).text_color(p.accent))
                // La pressione si vede sulla pastiglia, non sul bersaglio che la contiene.
                .when(lv.press > 0., |g| g.child(div().absolute().inset_0().rounded_full().bg(p.press_veil(lv.press))));
            d.flex().flex_none().items_center().justify_center().min_w(MIN_TARGET).h(MIN_TARGET).max_h(MIN_TARGET).px(m.target_side).child(pill)
        })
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
    fn activity_measures_follow_the_width_class() {
        let t = respiro();
        for (class, text) in [(Narrow, 12.), (Medium, 13.), (Wide, 13.)] {
            let m = metrics(&t, class);
            assert_eq!((m.height, m.side, m.gap, m.dot, m.target_side), (px(32.), px(15.), px(7.), px(8.), px(4.)), "{class:?}");
            assert_eq!(m.text.size, px(text), "{class:?}");
        }
    }
}
