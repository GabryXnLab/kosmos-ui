//! Barra superiore: ◀ ▶ Oggi, titolo del periodo e selettore di vista.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{CalView, Calendar};
use crate::{Button, IconButton, IconName, Kosmos, Segmented, TypeStyled};

impl Calendar {
    fn title(&self) -> String {
        match self.view {
            CalView::Month => self.labels.month_title(self.anchor),
            CalView::Week => self.labels.week_title(self.anchor.week_start()),
            CalView::Agenda => self.labels.agenda_title(self.anchor.week_start()),
        }
    }

    pub(super) fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty) = (*k.palette(), k.theme.type_scale);
        let this = cx.entity();
        let (t_prev, t_next, t_today, t_view) = (this.clone(), this.clone(), this.clone(), this);
        let today = self.today.map(|(d, _)| d);
        let meta = self.labels.week_number.replace("{n}", &self.anchor.iso_week().to_string());
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(sp.s3)
            .px(sp.s4)
            .pt(sp.s3)
            .pb(sp.s2_5)
            .border_b_1()
            .border_color(p.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s0_5)
                    .child(IconButton::new("cal-prev", IconName::ChevronLeft, self.labels.previous.clone()).on_click(move |_, _, cx| t_prev.update(cx, |c, cx| c.step(-1, cx)))) // componente: IconButton
                    .child(IconButton::new("cal-next", IconName::ChevronRight, self.labels.next.clone()).on_click(move |_, _, cx| t_next.update(cx, |c, cx| c.step(1, cx)))), // componente: IconButton
            )
            .child(Button::new("cal-today", self.labels.today.clone()).disabled(today.is_none()).on_click(move |_, _, cx| { // componente: Button
                t_today.update(cx, |c, cx| {
                    if let Some((d, _)) = c.today {
                        c.go(d, cx);
                    }
                })
            }))
            .child(div().type_style(ty.title, None).text_color(p.fg).child(self.title()))
            .child(div().type_style(ty.small, None).text_color(p.fg3).child(meta))
            .child(div().flex_1())
            .child(
                Segmented::new("cal-view", self.labels.views.clone(), CalView::ALL.iter().position(|v| *v == self.view).unwrap_or(1)).on_select(move |i, _, cx| {
                    t_view.update(cx, |c, cx| c.select_view(CalView::ALL[i], cx));
                }),
            )
    }
}
