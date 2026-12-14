use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::components::OnClick;
use crate::components::interact::{Control, FocusGroup};
use crate::inspect::Role;
use crate::{IconName, Kosmos, Labels, icon, mix};

type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Schede con sottolineatura d'accento sulla attiva; `.closable(..)` le rende schede-documento con la «x».
#[derive(IntoElement)]
pub struct Tabs {
    id: SharedString,
    labels: Vec<SharedString>,
    selected: usize,
    on_select: Option<OnIndex>,
    on_close: Option<OnIndex>,
}

impl Tabs {
    pub fn new(id: impl Into<SharedString>, labels: impl IntoIterator<Item = impl Into<SharedString>>, selected: usize) -> Self {
        Self { id: id.into(), labels: labels.into_iter().map(Into::into).collect(), selected, on_select: None, on_close: None }
    }

    pub fn on_select(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    pub fn closable(mut self, on_close: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let indicator = k.theme.controls.focus_ring_w; // spessore del segno di selezione: l'anello interno lo lascia libero
        let close_label = Labels::get(cx).common.close.clone();
        let mut group = FocusGroup::new(ElementId::NamedInteger(self.id.clone(), u64::MAX));
        let tabs: Vec<_> = group.within(window, cx, |window, cx| self.labels.into_iter().enumerate().map(|(i, label)| {
            let on = self.selected == i;
            let (sel, close) = (self.on_select.clone(), self.on_close.clone());
            let id = ElementId::from((self.id.clone(), i));
            let close_id = ElementId::from((self.id.clone(), 1000 + i));
            let close_label = close_label.clone();
            let x = close.map(|f| {
                Control::new(close_id, close_label, Role::Button)
                    .activate(Some(Box::new(move |_, w, cx| {
                        cx.stop_propagation();
                        f(i, w, cx)
                    })))
                    .build(s.r_xs, window, cx, |lv, d| {
                        d.flex()
                            .items_center()
                            .justify_center()
                            .size(s.icon + sp.s1_5)
                            .rounded(s.r_xs)
                            .bg(mix(gpui_kit::transparent_black(), p.hover, lv.hover))
                            .child(icon(IconName::X).size(s.icon * 0.75).color(p.fg3))
                    })
            });
            Control::new(id, label.clone(), Role::Tab)
                .roving()
                .ring_inside(indicator + k.theme.space.s0_5)
                .selected(on)
                .activate(sel.map(|f| -> OnClick { Box::new(move |_, w, cx| f(i, w, cx)) }))
                .build(s.r_xs, window, cx, |lv, d| {
                    let off = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
                    let fg = off(mix(if on { p.fg } else { p.fg2 }, p.fg, lv.hover));
                    let d = d
                        .flex()
                        .items_center()
                        .gap(sp.s2)
                        .h(s.control_h)
                        .px(sp.s3)
                        .border_b(indicator)
                        .border_color(if on { off(p.accent) } else { gpui_kit::transparent_black() })
                        .type_style(k.theme.type_scale.body, None)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .child(label);
                    match x {
                        Some(x) => d.child(x),
                        None => d,
                    }
                })
        }).collect());
        group.flex().items_end().border_b_1().border_color(p.line).children(tabs)
    }
}
