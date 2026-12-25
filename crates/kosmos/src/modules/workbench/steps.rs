//! Disegno dei passaggi di calcolo e della vista di un risultato.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{ResultView, Step};
use crate::labels::{Labels, WorkbenchLabels};
use crate::{Kosmos, Pill, Plot, TypeStyled, Tone};

/// Etichetta e tono della pill di verifica; `None` non mostra nulla.
pub(super) fn verification(v: Option<bool>, l: &WorkbenchLabels) -> Option<(SharedString, Tone)> {
    v.map(|ok| if ok { (l.step_verified.clone(), Tone::Ok) } else { (l.step_unverified.clone(), Tone::Warn) })
}

/// La pillola di un passaggio: il `badge` esplicito, altrimenti quella di `verified`.
pub(super) fn step_badge(st: &Step, l: &WorkbenchLabels) -> Option<(SharedString, Tone)> {
    st.badge.clone().or_else(|| verification(st.verified, l))
}

pub(super) fn step_number(i: usize) -> String {
    (i + 1).to_string()
}

/// `scroll`: nelle schede i passaggi riempiono l'altezza e scorrono; in un pannello della griglia l'altezza è quella del contenuto.
pub(super) fn steps_list(steps: &[Step], scroll: bool, cx: &App) -> AnyElement {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let (p, s) = (*k.palette(), k.theme.shape);
    let mono = k.theme.fonts.mono;
    let list = div().id("wb-steps").flex().flex_col().gap(sp.s4);
    let list = if scroll { list.size_full().overflow_y_scroll() } else { list.w_full() };
    let list = list.children(steps.iter().enumerate().map(|(i, st)| {
        let pill = step_badge(st, &Labels::get(cx).workbench).map(|(l, t)| Pill::new(l).tone(t));
        div()
            .flex()
            .gap(sp.s3)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(s.icon + sp.s2)
                    .rounded(s.r_xs)
                    .bg(p.raised)
                    .type_style(k.theme.type_scale.small, None)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.accent)
                    .child(step_number(i)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(sp.s1)
                    .flex_1()
                    .min_w_0()
                    .child(div().flex().items_center().gap(sp.s2).child(div().font_weight(FontWeight::SEMIBOLD).child(st.title.clone())).children(pill))
                    .child(div().font_family(mono).type_style(k.theme.type_scale.small, None).text_color(p.fg2).child(st.detail.clone())),
            )
    }));
    if scroll { crate::inspect::tracked(list, "wb-steps", crate::inspect::ScrollAxis::Y) } else { list.into_any_element() }
}

/// Il contenuto di un risultato; `scroll` come in [`steps_list`].
pub(super) fn view_body(view: &ResultView, scroll: bool, cx: &App) -> AnyElement {
    match view {
        ResultView::Plot(st) => Plot::new(st).into_any_element(),
        ResultView::Table(t) => t.clone().into_any_element(),
        ResultView::Custom(v) => v.clone().into_any_element(),
        ResultView::Steps(steps) => steps_list(steps, scroll, cx),
    }
}
