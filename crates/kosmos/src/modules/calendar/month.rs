//! Vista mese: griglia 6×7, giorni fuori mese attenuati, oggi evidenziato, «+N altri» quando gli eventi non entrano.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::event_view::{look, paint};
use super::geom::month_grid;
use super::types::format_time;
use super::Calendar;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{Kosmos, TypeStyled, mix};

const CHIP_H: f32 = 19.;

impl Calendar {
    pub(super) fn render_month(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        let grid = month_grid(self.anchor);
        let today = self.today.map(|(d, _)| d);
        let cell_h = self.probe.body_h.get() / 6.;
        // Testa della cella (pt + numero + pb), poi ogni chip con lo spazio che la precede: le stesse misure del disegno sotto.
        let num_h = f32::from(sp.s1 + s.control_h_xs + sp.s0_5);
        let fit = if cell_h > 0. { (((cell_h - num_h) / (CHIP_H + f32::from(sp.s1))).floor() as usize).max(1) } else { 3 };
        let probe = self.probe.clone();
        let measure = canvas(
            move |b, window, _| {
                let h = f32::from(b.size.height);
                if (probe.body_h.get() - h).abs() > 0.5 {
                    probe.body_h.set(h);
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();

        let head = div().flex().flex_none().border_b_1().border_color(p.line).children(
            (0..7).map(|i| div().flex_1().px(sp.s2_5).py(sp.s2).type_style(ty.eyebrow, None).text_color(p.fg3).child(self.labels.weekdays[i].to_uppercase())),
        );

        let rows = (0..6).map(|r| {
            div().flex().flex_1().min_h_0().children((0..7).map(|c| {
                let ix = r * 7 + c;
                let day = grid[ix];
                let out = day.m != self.anchor.m;
                let is_today = Some(day) == today;
                let all: Vec<usize> = self.events_on(day).map(|(i, _)| i).collect();
                // Se non entrano tutti, l'ultimo posto è per «+N altri».
                let shown = if all.len() > fit { fit.saturating_sub(1) } else { all.len() };
                let more = all.len() - shown;
                let this = cx.entity();
                let chips: Vec<AnyElement> = all.iter().take(shown).map(|&i| {
                    let e = &self.events[i];
                    let l = look(e.kind, e.tint, &p);
                    let l = if out { super::event_view::faded(l, &p, p.surface) } else { l };
                    let sel = self.selected.as_ref() == Some(&e.id);
                    let id = e.id.clone();
                    let this = cx.entity();
                    let time = (!e.all_day && e.range.start.date == day).then(|| format_time(e.range.start.minute));
                    let activate: crate::components::OnClick = Box::new(move |ev, _, cx| {
                        cx.stop_propagation();
                        let id = id.clone();
                        let double = ev.click_count() >= 2;
                        this.update(cx, |c, cx| c.select_or_open(id, double, cx))
                    });
                    Control::new(("cal-mev", ix * 1_000_000 + i).into(), e.title.clone(), Role::Button).selected(sel).activate(Some(activate)).build(s.r_xs, window, cx, |_, d| {
                        paint(d, &l, s.r_xs, s.bar)
                            .h(px(CHIP_H))
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(sp.s1)
                            .px(sp.s1_5)
                            .type_style(ty.small, None)
                            .text_color(l.fg)
                            .when(sel, |d| d.border_color(p.accent))
                            .child(div().truncate().flex_1().child(crate::inspect::text(e.title.clone())))
                            .children(time.map(|t| div().flex_none().text_color(l.fg2).child(t)))
                    }).into_any_element()
                }).collect();
                let label = format!("{} {}", day.d, self.labels.months[usize::from(day.m) - 1]);
                let activate: crate::components::OnClick = Box::new(move |_, _, cx| this.update(cx, |c, cx| c.go(day, cx)));
                Control::new(("cal-cell", ix).into(), label.into(), Role::Button).activate(Some(activate)).build(s.r_xs, window, cx, |lv, d| {
                    d.flex_1()
                        .min_w_0()
                        .min_h_0()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .gap(sp.s1)
                        .px(sp.s1_5)
                        .pt(sp.s1)
                        .pb(sp.s0_5)
                        .border_b_1()
                        .when(c > 0, |d| d.border_l_1())
                        .border_color(p.line)
                        .when(day.is_weekend(), |d| d.bg(mix(p.surface, p.raised, 0.45)))
                        .when(is_today, |d| d.bg(mix(p.surface, p.accent, 0.07)))
                        .when(lv.hover > 0., |d| d.bg(p.hover))
                        .child(
                            div()
                                .h(s.control_h_xs)
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .min_w(s.control_h_xs)
                                        .h(s.control_h_xs)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded_full()
                                        .type_style(ty.small, None)
                                        .font_weight(FontWeight::MEDIUM)
                                        .when(is_today, |d| d.bg(p.accent).text_color(p.on_accent))
                                        .when(!is_today, |d| d.text_color(if out { p.disabled_of(p.fg3, p.surface) } else { p.fg2 }))
                                        .child(day.d.to_string()),
                                ),
                        )
                        .children(chips)
                        .when(more > 0, |d| d.child(div().px(sp.s1_5).type_style(ty.eyebrow, None).text_color(p.fg3).child(self.labels.more.replace("{n}", &more.to_string()))))
                })
            }))
        });
        div().flex().flex_col().flex_1().min_h_0().child(head).child(div().relative().flex().flex_col().flex_1().min_h_0().child(measure).children(rows))
    }
}
