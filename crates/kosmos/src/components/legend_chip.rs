use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{OnClick, Tone, mix};
use crate::inspect::Role;
use crate::{Kosmos, TypeStyled};

/// Chip di legenda a pillola (28 px): quadratino di colore, nome e, a destra, un valore in mono grassetto. Per le
/// intestazioni dei grafici; con `.on(false)` si attenua e il quadratino diventa neutro (serie spenta).
#[derive(IntoElement)]
pub struct LegendChip {
    name: SharedString,
    series: Option<usize>,
    tone: Option<Tone>,
    value: Option<SharedString>,
    on: bool,
    id: Option<ElementId>,
    on_click: Option<OnClick>,
}

impl LegendChip {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self { name: name.into(), series: None, tone: None, value: None, on: true, id: None, on_click: None }
    }

    /// Colore `series(i)` del quadratino.
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    /// Colore di un tono (al posto della serie).
    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }

    /// Valore corrente, in mono grassetto dopo il nome.
    pub fn value(mut self, v: impl Into<SharedString>) -> Self {
        self.value = Some(v.into());
        self
    }

    /// `false` = voce spenta (opacità ridotta, quadratino `fg3`).
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for LegendChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (sp, sh) = (k.theme.space, k.theme.shape);
        let (p, ty) = (*k.palette(), k.theme.type_scale);
        let color = if !self.on {
            p.fg3
        } else if let Some(t) = self.tone {
            t.color(&p)
        } else {
            p.series(self.series.unwrap_or(0))
        };
        let (name, value, label, on) = (self.name.clone(), self.value, self.name, self.on);
        let mono = k.theme.fonts.mono;
        let frame = move |hover: f32| {
            let off = |c: Hsla| if on { c } else { p.disabled_of(c, p.surface) };
            (off(mix(p.raised, p.hover, hover)), off(p.line), off(p.fg2), off(p.fg), off(color))
        };
        let body = move |(bg, line, fg2, fg, dot): (Hsla, Hsla, Hsla, Hsla, Hsla)| {
            let kids = [Some(div().size(sp.s2).flex_none().rounded(sp.s1).bg(dot).into_any_element()), Some(crate::inspect::text(name)), value.map(|v| div().font_family(mono).font_weight(FontWeight::SEMIBOLD).text_color(fg).child(crate::inspect::text(v)).into_any_element())];
            (bg, line, fg2, kids.into_iter().flatten())
        };
        match (self.id, self.on_click) {
            (Some(id), Some(f)) => Control::new(id, label, Role::Toggle).selected(on).activate(Some(f)).build(sh.control_h_sm / 2., window, cx, move |lv, d| {
                let (bg, line, fg2, kids) = body(frame(lv.hover));
                chip_frame(d, sp, sh, ty.small, bg, line, fg2).children(kids)
            }).into_any_element(),
            _ => {
                let (bg, line, fg2, kids) = body(frame(0.));
                chip_frame(div(), sp, sh, ty.small, bg, line, fg2).children(kids).into_any_element()
            }
        }
    }
}

fn chip_frame<E: Styled + FluentBuilder>(d: E, sp: crate::tokens::Space, sh: crate::tokens::Shape, small: crate::tokens::TypeStyle, bg: Hsla, line: Hsla, fg2: Hsla) -> E {
    d.flex()
        .flex_none()
        .items_center()
        .gap(sp.s2)
        .h(sh.control_h_sm)
        .pl(sp.s2_5)
        .pr(sp.s2_5)
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(line)
        .type_style(small, None)
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg2)
        .whitespace_nowrap()
}
