//! Vista agenda: una riga per evento, la data compare sulla prima del giorno; lista virtualizzata (`uniform_list`).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::event_view::look;
use super::types::format_time;
use super::Calendar;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{IconTile, Kosmos, TileSize, TypeStyled};

const ROW_H: f32 = 60.;
const DATE_W: f32 = 78.;
/// Colonna dell'orario «hh:mm – hh:mm» in cifre mono.
const WHEN_W: Pixels = px(116.);

impl Calendar {
    pub(super) fn render_agenda(&self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        if self.agenda.is_empty() {
            return div().flex_1().flex().items_center().justify_center().type_style(ty.body, None).text_color(p.fg3).child(self.labels.empty_agenda.clone()).into_any_element();
        }
        let this = cx.entity();
        let list = uniform_list("cal-agenda", self.agenda.len(), move |range, window, cx| {
            let (today, now) = this.read(cx).today.map_or((None, 0), |(d, m)| (Some(d), m));
            range
                .map(|r| {
                    // Copia i dati della riga: il nucleo vuole `cx` in scrittura, quindi niente prestiti di `this.read(cx)`.
                    let (e, first, sel, all_day_label, weekday) = {
                        let c = this.read(cx);
                        let (i, first) = c.agenda[r];
                        let e = c.events[i].clone();
                        let sel = c.selected.as_ref() == Some(&e.id);
                        let weekday = c.labels.weekdays[usize::from(e.range.start.date.weekday())].to_uppercase();
                        (e, first, sel, c.labels.all_day.clone(), weekday)
                    };
                    let e = &e;
                    let day = e.range.start.date;
                    let is_today = Some(day) == today;
                    let past = today.is_some_and(|t| e.range.end.date < t || (e.range.end.date == t && !e.all_day && e.range.end.minute <= now));
                    let l = look(e.kind, e.tint, &p);
                    let l = if past { super::event_view::faded(l, &p, p.surface) } else { l };
                    let id = e.id.clone();
                    let t2 = this.clone();
                    let when = if e.all_day { all_day_label.to_string() } else { format!("{} – {}", format_time(e.range.start.minute), format_time(e.range.end.minute)) };
                    let date_col = div().w(px(DATE_W)).flex_none().flex().flex_col().items_center().when(first, |d| {
                        d.child(div().type_style(ty.eyebrow, None).text_color(if is_today { p.accent } else { p.fg3 }).child(weekday))
                            .child(div().type_style(ty.heading, None).text_color(if is_today { p.accent } else { p.fg }).child(day.d.to_string()))
                    });
                    let activate: crate::components::OnClick = Box::new(move |ev, _, cx| {
                        let id = id.clone();
                        let double = ev.click_count() >= 2;
                        t2.update(cx, |c, cx| c.select_or_open(id, double, cx))
                    });
                    let row = Control::new(("cal-ag-row", r).into(), e.title.clone(), Role::ListItem).selected(sel).activate(Some(activate)).build(s.r_sm, window, cx, |_, d| {
                        d.flex_1()
                            .min_w_0()
                            .h(px(ROW_H - 12.))
                            .flex()
                            .items_center()
                            .gap(sp.s3)
                            .px(sp.s2)
                            .rounded(s.r_sm)
                            .border_1()
                            .border_color(if sel { p.accent } else if l.border.is_some() { crate::mix(p.surface, l.tint, 0.55) } else { p.line })
                            .when(l.border.is_some(), |d| d.border_dashed())
                            .when(l.border.is_none(), |d| d.bg(p.raised))
                            .child(div().w(WHEN_W).flex_none().font_family(k.theme.fonts.mono).type_style(ty.small, None).text_color(p.fg2).child(when))
                            .child(IconTile::new(e.icon.clone().unwrap_or_else(|| crate::IconName::Calendar.into())).series(e.tint).size(TileSize::Xs))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().truncate().type_style(ty.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(crate::inspect::text(e.title.clone())))
                                    .children(e.subtitle.clone().map(|t| div().truncate().type_style(ty.small, None).text_color(p.fg3).child(crate::inspect::text(t)))),
                            )
                    });
                    div()
                        .id(("cal-ag", r))
                        .h(px(ROW_H))
                        .flex()
                        .gap(sp.s3)
                        .px(sp.s4)
                        .pt(sp.s1_5)
                        .when(first, |d| d.border_t_1().border_color(p.line))
                        .child(date_col)
                        .child(row)
                        .into_any_element()
                })
                .collect::<Vec<_>>()
        })
        .track_scroll(&self.agenda_scroll)
        .flex_1()
        .min_h_0();
        div().flex().flex_col().flex_1().min_h_0().child(crate::inspect::scroll_area(list, "cal-agenda", crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Handle(self.agenda_scroll.0.borrow().base_handle.clone()))).into_any_element()
    }
}
