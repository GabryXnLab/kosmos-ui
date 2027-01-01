//! Vista settimana: colonne dei giorni, ore, eventi affiancati, riga «tutto il giorno», linea dell'ora; gesti del mouse.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::date::{CalDate, CalRange, DAY_MIN};
use super::drag::Drag;
use super::event_view::{look, paint};
use super::geom::{card_fit, layout_overlaps, minutes_to_y, y_to_minutes};
use super::types::{CalEvent, CalendarEvent, format_time};
use super::Calendar;
use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};
use crate::{Elevation, Kosmos, TypeStyled, icon, mix};

pub(super) const MIN_HOUR_H: f32 = 40.;
const GUTTER: f32 = 52.;
const ALL_DAY_ROW_H: f32 = 22.;
const ALL_DAY_MAX: usize = 3;

impl Calendar {
    /// Giorno e minuto (grezzo) sotto il puntatore, dalle misure dell'ultimo fotogramma.
    fn locate(&self, pos: Point<Pixels>) -> (CalDate, f32) {
        let b = self.probe.cols.get();
        let (w, x, y) = (f32::from(b.size.width).max(1.), f32::from(pos.x - b.origin.x), f32::from(pos.y - b.origin.y));
        let ix = ((x / (w / 7.)).floor() as i64).clamp(0, 6);
        (self.anchor.week_start().add_days(ix), y_to_minutes(y, self.hour_h(), self.hours.0).clamp(0., DAY_MIN as f32))
    }

    fn begin(&mut self, d: Drag, cx: &mut Context<Self>) {
        self.drag = Some(d);
        cx.notify();
    }

    fn pointer_moved(&mut self, pos: Point<Pixels>, pressed: bool, cx: &mut Context<Self>) {
        if self.drag.is_none() {
            return;
        }
        if !pressed {
            // Il rilascio è avvenuto fuori dalla finestra: il gesto si annulla senza notifiche.
            self.drag = None;
        } else {
            let (day, min) = self.locate(pos);
            if let Some(d) = self.drag.as_mut() {
                d.update(day, min);
            }
        }
        cx.notify();
    }

    fn pointer_up(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.drag.take() else { return };
        if let Some(ev) = d.finish(self.snap_cfg()) {
            if let CalendarEvent::Select(id) = &ev {
                self.selected = Some(id.clone());
            }
            cx.emit(ev);
        }
        cx.notify();
    }

    fn pointer_down_event(&mut self, id: &SharedString, pos: Point<Pixels>, clicks: usize, resize: bool, cx: &mut Context<Self>) {
        // Per id: gli eventi possono cambiare fra il disegno della scheda e il gesto.
        let Some(e) = self.events.iter().find(|e| &e.id == id) else { return };
        let (id, orig, movable) = (e.id.clone(), e.range, e.movable);
        self.selected = Some(id.clone());
        if movable && clicks >= 2 && !resize {
            cx.emit(CalendarEvent::Open(id));
            cx.notify();
            return;
        }
        if !movable {
            cx.emit(CalendarEvent::Select(id));
            cx.notify();
            return;
        }
        let (day, min) = self.locate(pos);
        let d = if resize { Drag::Resize { id, orig, end: orig.end.minute as f32 } } else { Drag::Move { id, orig, day0: day, min0: min, day, min } };
        self.begin(d, cx);
    }

    pub(super) fn render_week(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        let (from, to) = self.hours;
        let no_hover = crate::components::hover_off(window);
        let hh = self.hour_h();
        let monday = self.anchor.week_start();
        let days: Vec<CalDate> = (0..7).map(|i| monday.add_days(i)).collect();
        let today = self.today.map(|(d, _)| d);

        let heads = days.iter().map(|&d| {
            let is_today = Some(d) == today;
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .gap(sp.s0_5)
                .py(sp.s2)
                .border_l_1()
                .border_color(p.line)
                .child(div().type_style(ty.eyebrow, None).text_color(if is_today { p.accent } else { p.fg3 }).child(self.labels.weekdays[usize::from(d.weekday())].to_uppercase()))
                .child(
                    div()
                        .min_w(s.control_h_sm)
                        .h(s.control_h_sm)
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .type_style(ty.heading, None)
                        .when(is_today, |x| x.bg(p.accent).text_color(p.on_accent))
                        .when(!is_today, |x| x.text_color(if d.is_weekend() { p.fg3 } else { p.fg }))
                        .child(d.d.to_string()),
                )
        });
        let header = div().flex().flex_none().border_b_1().border_color(p.line).child(div().w(px(GUTTER)).flex_none()).children(heads);

        // Riga «tutto il giorno».
        let all_day: Vec<Vec<usize>> = days.iter().map(|&d| self.events_on(d).filter(|(_, e)| e.all_day).map(|(i, _)| i).collect()).collect();
        let all_day_row = all_day.iter().any(|v| !v.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .border_b_1()
                .border_color(p.line)
                .child(div().w(px(GUTTER)).flex_none().pr(sp.s2).py(sp.s1_5).type_style(ty.eyebrow, None).text_color(p.fg3).text_right().whitespace_nowrap().child(self.labels.all_day.to_uppercase()))
                .children(all_day.iter().enumerate().map(|(ci, ids)| {
                    div().flex_1().min_w_0().flex().flex_col().gap(sp.s0_5).p(sp.s0_5).border_l_1().border_color(p.line).children(ids.iter().take(ALL_DAY_MAX).map(|&i| {
                        let e = &self.events[i];
                        let l = look(e.kind, e.tint, &p);
                        let sel = self.selected.as_ref() == Some(&e.id);
                        let this = cx.entity();
                        let radius = k.theme.shape.r_xs * 0.5;
                        let id = e.id.clone();
                        let activate: crate::components::OnClick = Box::new(move |_, _, cx| this.update(cx, |c, cx| c.pointer_select(&id, cx)));
                        // Un id per giorno: un evento di più giorni ha più chip, ognuna col suo fuoco.
                        Control::new(("cal-allday", ci * 1_000_000 + i).into(), e.title.clone(), Role::Button).selected(sel).activate(Some(activate)).build(radius, window, cx, |_, d| {
                            paint(d, &l, radius, s.bar)
                                .h(px(ALL_DAY_ROW_H))
                                .px(sp.s1_5)
                                .flex()
                                .items_center()
                                .type_style(ty.small, None)
                                .text_color(l.fg)
                                .when(sel, |x| x.border_color(p.accent))
                                .child(div().min_w_0().flex_1().truncate().child(crate::inspect::text(e.title.clone())))
                        })
                    }))
                    .when(ids.len() > ALL_DAY_MAX, |d| {
                        let more = self.labels.more.replace("{n}", &(ids.len() - ALL_DAY_MAX).to_string());
                        let text = SharedString::from(more.clone());
                        d.child(div().probe(move || Probe::new(Role::ListItem).text(text)).px(sp.s1_5).type_style(ty.eyebrow, None).text_color(p.fg3).child(more))
                    })
                }))
        });

        let preview = self.drag.as_ref().map(|d| (d.preview(self.snap_cfg()), d.id().cloned()));
        let dragged = preview.as_ref().and_then(|(_, id)| id.as_ref()).and_then(|id| self.events.iter().position(|e| &e.id == id));
        let hours = (to - from) as usize;
        let total_h = hh * (to - from) as f32;
        let now = self.today.filter(|(d, _)| days.contains(d)).map(|(_, m)| m).filter(|m| (from * 60..to * 60).contains(m));

        let columns = days.iter().enumerate().map(|(ci, &day)| {
            let is_today = Some(day) == today;
            let mut shown: Vec<(usize, CalRange)> = self.events_on(day).filter(|(i, e)| !e.all_day && Some(*i) != dragged).map(|(i, e)| (i, e.range)).collect();
            if let (Some(i), Some((r, _))) = (dragged, preview.as_ref()) && r.touches_day(day, false) {
                shown.push((i, *r));
            }
            // Minuti del giorno coperti da ciascun evento, ritagliati alle ore visibili.
            let clipped: Vec<(usize, i32, i32, CalRange)> = shown
                .into_iter()
                .filter_map(|(i, r)| {
                    let s = if r.start.date < day { 0 } else { r.start.minute }.max(from * 60);
                    let e = if r.end.date > day { DAY_MIN } else { r.end.minute }.min(to * 60);
                    // Un evento senza durata non copre minuti ma si vede, se l'inizio è fra le ore mostrate.
                    let instant = r.minutes() <= 0 && r.start.date == day && (from * 60..to * 60).contains(&r.start.minute);
                    (e > s || instant).then_some((i, s, e.max(s), r))
                })
                .collect();
            let lanes = layout_overlaps(&clipped.iter().map(|c| (c.1, c.2)).collect::<Vec<_>>());
            let mut cards: Vec<(bool, Div)> = clipped.iter().zip(&lanes).map(|(&(i, s, e, r), lane)| {
                let top = minutes_to_y(s, hh, from) + 1.;
                // La scheda non scende sotto `s2`: i brevissimi avrebbero altezza nulla o negativa.
                let h = (e - s) as f32 / 60. * hh - 2.;
                let live = dragged == Some(i);
                let front = live || self.selected.as_ref() == Some(&self.events[i].id);
                (front, div()
                    .absolute()
                    .top(px(top))
                    .h(px(h.max(f32::from(sp.s2))))
                    .left(relative(lane.col as f32 / lane.cols as f32))
                    .w(relative(1. / lane.cols as f32))
                    .px(sp.s0_5)
                    .child(self.event_card(i, r, h, live, lane.cols, no_hover, cx)))
            }).collect();
            // L'evento preso o scelto si disegna per ultimo: sta sopra i vicini.
            cards.sort_by_key(|c| c.0);
            let create = match (&self.drag, &preview) {
                (Some(d @ Drag::Create { date, .. }), Some((r, _))) if *date == day && d.is_real_create(self.snap_cfg()) => {
                    let (s, e) = (r.start.minute.max(from * 60), r.end.minute.min(to * 60));
                    Some(
                        div()
                            .absolute()
                            .left(sp.s0_5)
                            .right(sp.s0_5)
                            .top(px(minutes_to_y(s, hh, from)))
                            .h(px((e - s).max(0) as f32 / 60. * hh))
                            .rounded(k.theme.shape.r_sm)
                            .bg(mix(p.surface, p.accent, 0.18))
                            .border_1()
                            .border_color(p.accent)
                            .px(sp.s1_5)
                            .type_style(ty.small, None)
                            .text_color(p.fg)
                            .child(format!("{}–{}", format_time(r.start.minute), format_time(r.end.minute))),
                    )
                }
                _ => None,
            };
            div()
                .id(("cal-col", ci))
                .flex_1()
                .min_w_0()
                .relative()
                .h_full()
                .border_l_1()
                .border_color(p.line)
                .cursor_crosshair()
                .when(day.is_weekend(), |d| d.bg(mix(p.surface, p.raised, 0.45)))
                .when(is_today, |d| d.bg(mix(p.surface, p.accent, 0.06)))
                .children(cards.into_iter().map(|c| c.1))
                .children(create)
                .when_some(now.filter(|_| is_today), |d, m| {
                    let (y, dot) = (px(minutes_to_y(m, hh, from)), sp.s2_5);
                    // Pallino centrato sul filo: metà fuori dal bordo sinistro, centro sull'asse del filo.
                    d.child(div().absolute().left_0().right_0().top(y).h(s.stroke).bg(p.err))
                        .child(div().absolute().left(-(dot / 2.)).top(y + (s.stroke - dot) / 2.).size(dot).rounded_full().bg(p.err))
                })
                .when_some(now.filter(|_| !is_today), |d, m| d.child(div().absolute().left_0().right_0().top(px(minutes_to_y(m, hh, from))).h(s.hairline).bg(mix(p.surface, p.err, 0.4))))
        });

        let lines = (0..=hours).map(|i| div().absolute().left_0().right_0().top(px(i as f32 * hh)).h(s.hairline).bg(p.line));
        let labels = (0..hours).map(|i| {
            div().absolute().right(sp.s2).top(px((i as f32 * hh - 6.).max(2.))).font_family(k.theme.fonts.mono).type_style(ty.eyebrow, None).text_color(p.fg3).child(format!("{:02}:00", from as usize + i))
        });
        let now_label = now.map(|m| {
            div()
                .absolute()
                .right(sp.s1)
                .top(px(minutes_to_y(m, hh, from) - 8.))
                .px(sp.s1)
                .rounded(k.theme.shape.r_xs)
                .bg(p.surface)
                .font_family(k.theme.fonts.mono)
                .type_style(ty.eyebrow, None)
                .text_color(p.err)
                
                .child(format_time(m))
        });

        let probe = self.probe.clone();
        let body_probe = self.probe.clone();
        let cols_probe = canvas(move |b, _, _| probe.cols.set(b), |_, _, _, _| {}).absolute().size_full();
        let body_measure = canvas(
            move |b, window, _| {
                let h = f32::from(b.size.height);
                if (body_probe.body_h.get() - h).abs() > 0.5 {
                    body_probe.body_h.set(h);
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();

        let grid = div()
            .id("cal-grid")
            .flex_1()
            .relative()
            .h_full()
            .flex()
            .child(cols_probe)
            .children(lines)
            .children(columns)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                let (date, min) = this.locate(ev.position);
                this.selected = None;
                let d = Drag::Create { date, a: min, b: min };
                if ev.click_count >= 2 {
                    let range = d.preview(this.snap_cfg());
                    cx.emit(CalendarEvent::Create(range));
                    cx.notify();
                } else {
                    this.begin(d, cx);
                }
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.pointer_moved(ev.position, ev.pressed_button == Some(MouseButton::Left), cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.pointer_up(cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _: &MouseUpEvent, _, cx| this.pointer_up(cx)));

        let body = div()
            .id("cal-week-body")
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(body_measure)
            .child(div().relative().flex().h(px(total_h + 8.)).child(div().relative().w(px(GUTTER)).flex_none().h_full().children(labels).children(now_label)).child(grid));

        div().flex().flex_col().flex_1().min_h_0().child(header).children(all_day_row).child(crate::inspect::tracked(body, "cal-week-body", crate::inspect::ScrollAxis::Y))
    }

    /// Clic su un evento di mese o agenda: lo seleziona; al doppio clic, se è modificabile, chiede di aprirlo.
    pub(super) fn select_or_open(&mut self, id: SharedString, double: bool, cx: &mut Context<Self>) {
        let movable = self.events.iter().any(|e| e.id == id && e.movable);
        self.selected = Some(id.clone());
        cx.emit(if double && movable { CalendarEvent::Open(id) } else { CalendarEvent::Select(id) });
        cx.notify();
    }

    fn pointer_select(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        let Some(id) = self.events.iter().find(|e| &e.id == id).map(|e| e.id.clone()) else { return };
        self.selected = Some(id.clone());
        cx.emit(CalendarEvent::Select(id));
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    fn event_card(&self, i: usize, range: CalRange, h: f32, live: bool, cols: usize, no_hover: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let grip_w = sp.s5;
        let (p, ty, s) = (*k.palette(), k.theme.type_scale, k.theme.shape);
        let e: &CalEvent = &self.events[i];
        let l = look(e.kind, e.tint, &p);
        let grip = mix(l.bg.unwrap_or(p.surface), l.fg2, 0.75);
        let sel = self.selected.as_ref() == Some(&e.id);
        let fit = card_fit(cols, h);
        let group = SharedString::from(format!("cal-ev-{i}"));
        let (id_resize, id_move) = (e.id.clone(), e.id.clone());
        // `h` è l'altezza della durata: sotto `s2` il disegno la porta a `s2` e la maniglia coprirebbe tutta la scheda.
        let handle = (e.movable && h >= f32::from(sp.s2)).then(|| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(sp.s2)
                .cursor_row_resize()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.pointer_down_event(&id_resize, ev.position, ev.click_count, true, cx);
                }))
                .child(div().absolute().left_1_2().ml(-grip_w / 2.).bottom(sp.s0_5).w(grip_w).h(s.bar).rounded_full().bg(gpui_kit::transparent_black()).group_hover(group.clone(), move |x| if !no_hover { x.bg(grip) } else { x }))
        });
        paint(div().id(("cal-ev", i)).group(group), &l, s.r_sm, s.bar)
            .size_full()
            .relative()
            .px(if fit.compact { sp.s0_5 } else { sp.s1_5 })
            .py(sp.s0_5)
            .flex()
            .flex_col()
            .type_style(if fit.compact { ty.eyebrow } else { ty.small }, None)
            .text_color(l.fg)
            .cursor_pointer()
            .when(e.kind == super::EventKind::Outline && !sel, |d| d.bg(p.surface))
            .when(sel, |d| d.border_color(p.accent).shadow(p.shadow(Elevation::Float, true)))
            .when(live, |d| d.shadow(p.shadow(Elevation::Float, true)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.pointer_down_event(&id_move, ev.position, ev.click_count, false, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s1)
                    .min_w_0()
                    .font_weight(FontWeight::SEMIBOLD)
                    .children(e.icon.clone().filter(|_| fit.icon).map(|ic| icon(ic).size(s.icon_xs).color(l.tint)))
                    // Il titolo è un blocco con il proprio taglio: dentro un contenitore flex il puntini non scattano.
                    .child(div().min_w_0().flex_1().when(fit.title_lines > 1, |d| d.text_ellipsis().line_clamp(fit.title_lines)).when(fit.title_lines == 1, |d| d.truncate()).child(crate::inspect::text(e.title.clone()))),
            )
            .when(fit.time, |d| {
                let time = if fit.start_only { format_time(range.start.minute) } else { format!("{}–{}", format_time(range.start.minute), format_time(range.end.minute)) };
                d.child(div().truncate().text_color(l.fg2).child(crate::inspect::text(time)))
            })
            .when(fit.subtitle, |d| d.children(e.subtitle.clone().map(|t| div().truncate().text_color(l.fg2).child(crate::inspect::text(t)))))
            .children(handle)
    }
}
