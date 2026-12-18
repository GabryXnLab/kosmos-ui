//! Disegno di `Chart`: costruzione dei path, pittura, scheda del mirino e `Render`.

use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::*;
use super::gaps::{GAP_ALPHA, gap_spans, time_ticks};
use crate::plot::ticks::tick_step;

impl<K: Kind> Chart<K> {
    fn rebuild(&mut self, area: Bounds<Pixels>, xs: &Scale, ys: &Scale) {
        let key = (area, self.version);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
        let built: Vec<Built> = self
            .visible()
            .map(|(index, s)| {
                let tracts = runs(s, xs, ys, w.ceil() as usize);
                let lines = tracts.iter().filter_map(|r| line_path(r, area.origin, w, LINE_WIDTH)).collect();
                let fills = if K::FILL { tracts.iter().filter_map(|r| fill_path(r, area.origin, w, h)).collect() } else { Vec::new() };
                let end = tracts.last().and_then(|r| r.last()).map(|&(x, y)| point(area.origin.x + px(x), area.origin.y + px(y)));
                Built { index, lines, fills, end }
            })
            .collect();
        let mut ends = Vec::new();
        if self.ends.is_some() {
            let at: Vec<(usize, f32)> = built.iter().filter_map(|b| Some((b.index, f32::from(b.end?.y)))).collect();
            let half = END_LINE_H * 0.5;
            let pos = spread(&at.iter().map(|a| a.1).collect::<Vec<_>>(), END_LINE_H, f32::from(area.origin.y) + half, f32::from(area.bottom()) - half);
            ends = at.iter().zip(pos).map(|(a, y)| (a.0, px(y))).collect();
        }
        self.cache = Some(Cache { key, built, ends });
    }

    fn paint(&mut self, b: Bounds<Pixels>, ink: &Ink, m: Motion, w: &mut Window, cx: &mut Context<Self>) {
        if self.frame.is_none_or(|f| f.size != b.size) && self.hover_x.is_some() {
            cx.notify();
        }
        self.frame = Some(b);
        let dec = Labels::get(cx).decimal;
        self.sync_ends(w, ink, dec);
        let area = self.area(b);
        let Some((xs, ys)) = self.scales(area) else { return };
        let p = ink.p;
        let x_step = self.x_step.or_else(|| self.x_time.then(|| tick_step(&time_ticks(xs.data, f32::from(area.size.width) as usize / 96 + 1))).filter(|s| *s > 0.));
        draw_axes(w, cx, ink, area, (&xs, &ys), (self.y_step, (x_step, if self.x_end.is_some() { X_END_ROOM } else { 0. })), (&|v, st| self.x_text(v, st, dec), &|v, st| self.y_text(v, st, dec)));
        if let Some(t) = &self.x_end {
            text(w, cx, ink, t, point(area.right(), area.bottom() + px(6.)), p.accent, Align::Right);
        }

        self.rebuild(area, &xs, &ys);
        if self.gaps {
            for (_, s) in self.visible() {
                for (a, z) in gap_spans(&s.xs, &s.ys) {
                    let (x0, x1) = (area.origin.x + px(xs.to_px(a)), area.origin.x + px(xs.to_px(z)));
                    w.paint_quad(fill(Bounds::new(point(x0, area.origin.y), size((x1 - x0).max(px(1.)), area.size.height)), p.fg3.opacity(GAP_ALPHA)));
                }
            }
        }
        let born = *self.born.get_or_insert_with(Instant::now);
        let t = if cx.reduce_motion() { 1. } else { born.elapsed().as_secs_f32() / m.slow.as_secs_f32() };
        let done = t >= 1.;
        if !done {
            w.request_animation_frame();
        }
        let reveal = if done { 1. } else { m.appear.apply(t).clamp(0., 1.) };
        let clip = Bounds::new(point(area.origin.x, area.origin.y - px(4.)), size(area.size.width * reveal, area.size.height + px(8.)));
        let Some(cache) = &self.cache else { return };
        let (top, bottom) = fill_alpha(cache.built.len());
        w.with_content_mask(Some(ContentMask { bounds: clip }), |w| {
            for built in &cache.built {
                let c = self.series[built.index].color.unwrap_or_else(|| p.series(built.index));
                let gradient = linear_gradient(180., linear_color_stop(c.opacity(top), 0.), linear_color_stop(c.opacity(bottom), 1.));
                for f in &built.fills {
                    w.paint_path(f.clone(), gradient);
                }
            }
            for built in &cache.built {
                let c = self.series[built.index].color.unwrap_or_else(|| p.series(built.index));
                for l in &built.lines {
                    w.paint_path(l.clone(), c);
                }
            }
        });
        if done {
            for built in &cache.built {
                if let Some(e) = built.end {
                    dot(w, e, self.color(built.index, p), p);
                }
            }
        }
        if done && let Some(e) = &self.ends {
            let x = area.right() + px(END_GAP);
            for &(i, y) in &cache.ends {
                if let Some((_, t)) = e.labels.iter().find(|(s, _)| *s == i) {
                    text(w, cx, ink, t, point(x, y - ink.size * 0.65), self.color(i, p), Align::Left);
                }
            }
        }
        if let Some(hx) = self.hover_x {
            let x = area.origin.x + px(xs.to_px(hx));
            crosshair(w, area, x, p.fg3);
            for (i, s) in self.visible() {
                if let Some(v) = value_at(&s.xs, &s.ys, hx) {
                    dot(w, point(x, area.origin.y + px(ys.to_px(v))), self.color(i, p), p);
                }
            }
        }
    }

    /// Scheda del mirino: valore di ogni serie visibile alla x agganciata, a destra del mirino o a sinistra se non c'è posto.
    fn tooltip(&self, p: &Palette, mono: &'static str, cx: &App) -> Option<AnyElement> {
        let (hx, frame) = (self.hover_x?, self.frame?);
        let (xs, _) = self.scales(self.area(frame))?;
        let dec = Labels::get(cx).decimal;
        let rows: Vec<_> = self
            .visible()
            .filter_map(|(i, s)| {
                let known = value_at(&s.xs, &s.ys, hx);
                let inside = s.xs.first().zip(s.xs.last()).is_some_and(|(a, z)| (*a..=*z).contains(&hx));
                let text = match known {
                    Some(v) => self.y_text(v, None, dec),
                    None if self.gaps && inside => "—".to_string(),
                    None => return None,
                };
                Some((self.color(i, p), s.name.clone(), text))
            })
            .collect();
        if rows.is_empty() {
            return None;
        }
        let sx = MARGIN_L + xs.to_px(hx);
        Some(floating(card(self.x_text(hx, None, dec), rows, p, mono), sx, 12., MARGIN_T + 6., frame.size.width, true, cx))
    }
}

impl<K: Kind> Render for Chart<K> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let id = cx.entity_id();
        if self.series.iter().all(|s| s.is_empty()) {
            return empty_view(self.empty.as_ref(), id, cx);
        }
        let me = cx.entity();
        let leave = cx.entity();
        let ink = Ink { p: &p, font: font(k.theme.fonts.mono), size: k.theme.type_scale.small.size };
        let (ink_font, ink_size) = (ink.font.clone(), ink.size);
        let shown = self.series.iter().enumerate().filter(|(_, ser)| ser.in_legend);
        let items = shown.clone().map(|(i, ser)| (ser.name.clone(), self.color(i, &p), self.hidden[i]));
        let legend = legend(items, shown.map(|(i, _)| i), id, &p, s.r_sm, window, cx, Self::toggle_series);
        div()
            .probe(|| shared::figure_probe(self.series.iter().map(|s| &s.name), cx))
            .w_full()
            .map(|d| match self.height {
                Some(h) => d.h(h.pixels(&k.theme.space)),
                None => d.h_full(),
            })
            .flex()
            .flex_col()
            .gap_1()
            .when(self.legend, |d| d.child(legend))
            .child(
                div()
                    .id(("kosmos-chart", id))
                    .relative()
                    .flex_1()
                    .min_h(px(80.))
                    .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| this.hover_at(e.position, cx)))
                    .on_hover(move |inside, _, cx| {
                        if !*inside {
                            leave.update(cx, |c, cx| {
                                if c.hover_x.take().is_some() {
                                    cx.notify();
                                }
                            });
                        }
                    })
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |b, _, w, cx| {
                                let ink = Ink { p: &p, font: ink_font.clone(), size: ink_size };
                                me.update(cx, |c, cx| c.paint(b, &ink, m, w, cx));
                            },
                        )
                        .absolute()
                        .size_full(),
                    )
                    .children(self.tooltip(&p, k.theme.fonts.mono, cx)),
            )
            .into_any_element()
    }
}
