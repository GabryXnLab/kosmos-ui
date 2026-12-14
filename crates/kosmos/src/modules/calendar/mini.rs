//! Mini-mese: navigazione per data, settimana scelta evidenziata e giorni marcati con la tinta della categoria.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::date::CalDate;
use super::geom::month_grid;
use super::types::CalLabels;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{IconButton, IconName, Kosmos, TypeStyled, mix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiniMonthEvent {
    /// Clic su un giorno.
    Select(CalDate),
    /// ◀ ▶: il mese mostrato è cambiato.
    Navigate(CalDate),
}

/// Utilizzabile da solo o accanto a un `Calendar` (l'app gira `Select` in `Calendar::set_anchor`).
pub struct MiniMonth {
    month: CalDate,
    selected: Option<CalDate>,
    today: Option<CalDate>,
    /// (giorno, tinta `series`), ordinato per giorno.
    marks: Vec<(CalDate, usize)>,
    labels: CalLabels,
}

impl EventEmitter<MiniMonthEvent> for MiniMonth {}

impl MiniMonth {
    pub fn new(month: CalDate, cx: &mut Context<Self>) -> Self {
        Self { month: month.month_start(), selected: None, today: None, marks: Vec::new(), labels: crate::labels::Labels::get(cx).calendar.clone() }
    }

    pub fn set_month(&mut self, d: CalDate, cx: &mut Context<Self>) {
        self.month = d.month_start();
        cx.notify();
    }

    /// Giorno scelto: la sua settimana è evidenziata e il mese mostrato lo contiene.
    pub fn set_selected(&mut self, d: Option<CalDate>, cx: &mut Context<Self>) {
        self.selected = d;
        if let Some(d) = d {
            self.month = d.month_start();
        }
        cx.notify();
    }

    pub fn set_today(&mut self, d: CalDate, cx: &mut Context<Self>) {
        self.today = Some(d);
        cx.notify();
    }

    pub fn set_marks(&mut self, mut marks: Vec<(CalDate, usize)>, cx: &mut Context<Self>) {
        marks.sort_by_key(|m| m.0);
        self.marks = marks;
        cx.notify();
    }

    pub fn set_labels(&mut self, labels: CalLabels, cx: &mut Context<Self>) {
        self.labels = labels;
        cx.notify();
    }

    pub fn month(&self) -> CalDate {
        self.month
    }

    fn step(&mut self, dir: i32, cx: &mut Context<Self>) {
        self.month = self.month.add_months(dir);
        cx.emit(MiniMonthEvent::Navigate(self.month));
        cx.notify();
    }

    fn mark(&self, d: CalDate) -> Option<usize> {
        let i = self.marks.partition_point(|m| m.0 < d);
        self.marks.get(i).filter(|m| m.0 == d).map(|m| m.1)
    }
}

impl Render for MiniMonth {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty) = (*k.palette(), k.theme.type_scale);
        let grid = month_grid(self.month);
        let week = self.selected.map(|d| d.week_start());
        let (prev, next) = (cx.entity(), cx.entity());
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(div().type_style(ty.title, None).text_color(p.fg).child(self.labels.month_title(self.month)))
            .child(
                div()
                    .flex()
                    .gap(sp.s0_5)
                    .child(IconButton::new("mini-prev", IconName::ChevronLeft, self.labels.previous.clone()).on_click(move |_, _, cx| prev.update(cx, |m, cx| m.step(-1, cx)))) // componente: IconButton
                    .child(IconButton::new("mini-next", IconName::ChevronRight, self.labels.next.clone()).on_click(move |_, _, cx| next.update(cx, |m, cx| m.step(1, cx)))), // componente: IconButton
            );
        let initials = div().flex().children(self.labels.weekday_initials.iter().map(|w| div().flex_1().flex().justify_center().type_style(ty.eyebrow, None).text_color(p.fg3).child(w.clone())));
        let rows = (0..6).map(|r| {
            let in_week = week.is_some_and(|w| grid[r * 7] == w);
            div().flex().rounded(k.theme.shape.r_sm).when(in_week, |d| d.bg(mix(p.surface, p.accent, 0.1))).children((0..7).map(|c| {
                let ix = r * 7 + c;
                let day = grid[ix];
                let this = cx.entity();
                let is_today = Some(day) == self.today;
                let out = day.m != self.month.m;
                let sel = Some(day) == self.selected;
                let activate: crate::components::OnClick = Box::new(move |_, _, cx| {
                    this.update(cx, |m, cx| {
                        m.selected = Some(day);
                        m.month = day.month_start();
                        cx.emit(MiniMonthEvent::Select(day));
                        cx.notify();
                    })
                });
                let label = format!("{} {}", day.d, self.labels.months[usize::from(day.m) - 1]);
                let mark = self.mark(day);
                Control::new(("mini-day", ix).into(), label.into(), Role::Button).selected(sel).activate(Some(activate)).build(k.theme.shape.r_sm, window, cx, |lv, d| {
                    d.flex_1()
                        .h(k.theme.shape.control_h_xs + sp.s2)
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(sp.s0_5)
                        .child(
                            div()
                                .size(k.theme.shape.control_h_xs)
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_full()
                                .type_style(ty.small, None)
                                .when(is_today, |d| d.bg(p.accent).text_color(p.on_accent))
                                .when(!is_today && sel, |d| d.border_1().border_color(p.accent).text_color(p.fg))
                                .when(!is_today && !sel, |d| d.text_color(if out { p.disabled_of(p.fg3, p.surface) } else { p.fg }).when(lv.hover > 0., |d| d.bg(p.hover)))
                                .child(day.d.to_string()),
                        )
                        .child(div().size(sp.s1).rounded_full().when_some(mark, |d, t| d.bg(p.series(t))))
                })
            }))
        });
        div().flex().flex_col().gap(sp.s2).p(sp.s3).child(head).child(initials).children(rows)
    }
}
