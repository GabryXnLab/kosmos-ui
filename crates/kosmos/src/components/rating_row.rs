use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{OnClick, Tone, mix};
use crate::inspect::Role;
use crate::{Elevation, Kosmos};

type OnPick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Una scelta della riga: etichetta in colore del tono e sottotitolo `fg3` sotto.
pub struct RatingOption {
    label: SharedString,
    hint: SharedString,
    tone: Tone,
}

impl RatingOption {
    pub fn new(label: impl Into<SharedString>, hint: impl Into<SharedString>, tone: Tone) -> Self {
        Self { label: label.into(), hint: hint.into(), tone }
    }
}

/// Riga di pulsanti pari larghezza a due righe (etichetta colorata + sottotitolo), per scegliere un voto o una
/// difficoltà. Con `.enabled(false)` è attenuata e non risponde. `Button` ha solo un'etichetta: per questo non si compone.
///
/// ```ignore
/// RatingRow::new("voti", [RatingOption::new("Bene", "1 g", Tone::Ok)]).enabled(girata).on_pick(|i, _, _| ..)
/// ```
#[derive(IntoElement)]
pub struct RatingRow {
    id: SharedString,
    options: Vec<RatingOption>,
    enabled: bool,
    on_pick: Option<OnPick>,
}

impl RatingRow {
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = RatingOption>) -> Self {
        Self { id: id.into(), options: options.into_iter().collect(), enabled: true, on_pick: None }
    }

    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }

    pub fn on_pick(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for RatingRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let enabled = self.enabled;
        let off = |c: Hsla| if enabled { c } else { p.disabled_of(c, p.surface) };
        div().w_full().flex().gap(sp.s2).children(self.options.into_iter().enumerate().map(|(i, o)| {
            let id = ElementId::NamedInteger(self.id.clone(), i as u64);
            let act: Option<OnClick> = self.on_pick.clone().map(|f| Box::new(move |_: &ClickEvent, w: &mut Window, cx: &mut App| f(i, w, cx)) as OnClick);
            let (label, hint, tone) = (o.label, o.hint, o.tone);
            Control::new(id, label.clone(), Role::Button).disabled(!enabled).activate(act).build(s.r_lg, window, cx, move |lv, d| {
            d.flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .gap(sp.s0_5)
                .py(sp.s2_5)
                .rounded(s.r_lg)
                .type_style(k.theme.type_scale.small, None)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(off(tone.color(&p)))
                .bg(mix(p.surface, p.hover, lv.hover))
                .shadow(p.shadow(Elevation::Card, s.card_shadow))
                .child(label)
                .child(div().font_weight(FontWeight::MEDIUM).text_color(off(p.fg3)).child(hint))
            })
        }))
    }
}
