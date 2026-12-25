//! Disegno della timeline: solo token; la tinta è `Palette::series`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::logic::{next_item, now_line_index, visible_days};
use super::{Timeline, TimelineDay, TimelineItem, lanes, week};
use crate::{Button, ButtonSize, EmptyState, EventKind, IconName, Kosmos, Palette, Pill, Tone, TypeStyled, icon, mix};

const TIME_W: f32 = 84.;
/// Colonna dell'ora in forma piana: solo «hh:mm», senza fine.
const TIME_W_PLAIN: f32 = 54.;
const RAIL_W: f32 = 22.;
const DOT: f32 = 10.;
const DOT_NOW: f32 = 14.;
/// Pallino di una voce `done`: più grande, perché ci stia la spunta.
const DOT_DONE: f32 = 18.;
/// Distanza del centro del pallino dal bordo alto della voce.
const DOT_TOP: f32 = 16.;
const LINE_W: f32 = 2.;
/// Forma piana: cerchio di 20 px per ogni voce (vuoto, corrente con alone e punto, fatto con la spunta) e centro a 18 px.
const DOT_PLAIN: f32 = 20.;
const DOT_TOP_PLAIN: f32 = 19.;

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        if self.lanes.is_some() {
            return lanes::render(self, cx);
        }
        if self.week {
            return week::render(self, window, cx);
        }
        let empty = self.days.iter().all(|d| d.items.is_empty());
        if empty {
            let (title, action) = self.empty.unwrap_or_else(|| (crate::labels::Labels::get(cx).timeline.empty.clone(), None));
            return div().child(EmptyState::new(title).icon(IconName::Calendar).when_some(action, |e, a| e.action(a))).into_any_element();
        }
        let expanded = window.use_keyed_state((self.id.clone(), "expanded"), cx, |_, _| false);
        let (shown, hidden) = visible_days(self.days.len(), self.max_days, *expanded.read(cx));
        let now = self.now.clone().or_else(|| self.upcoming.and_then(|m| next_item(&self.days, m)));
        let mut col = div().flex().flex_col().gap(sp.s5).w_full();
        for (di, day) in self.days.iter().take(shown).enumerate() {
            let line = self.now_line.as_ref().filter(|_| day.today);
            let opts = Opts { headers: self.day_headers, plain: self.plain };
            col = col.child(day_block(&self.id, di, day, now.as_ref(), line, opts, &p, &k.theme.type_scale, cx));
        }
        if hidden > 0 {
            let tl = &crate::labels::Labels::get(cx).timeline;
            let label = if hidden == 1 { tl.show_more_one.to_string() } else { crate::labels::fill(&tl.show_more, "n", hidden) };
            col = col.child(
                div().flex().justify_center().child(Button::new((self.id.clone(), "more"), label).ghost().size(ButtonSize::Sm).on_click(move |_, _, cx| { // componente: Button
                    expanded.update(cx, |s, cx| {
                        *s = true;
                        cx.notify();
                    });
                })),
            );
        }
        col.into_any_element()
    }
}

/// Opzioni di disegno comuni a tutti i giorni.
#[derive(Clone, Copy)]
struct Opts {
    headers: bool,
    plain: bool,
}

#[allow(clippy::too_many_arguments)]
fn day_block(id: &ElementId, di: usize, day: &TimelineDay, now: Option<&SharedString>, line: Option<&(i32, SharedString)>, opts: Opts, p: &Palette, ty: &crate::TypeScale, cx: &App) -> impl IntoElement {
    let sp = Kosmos::get(cx).theme.space;
    let n = day.items.len();
    let at = line.map(|(m, _)| now_line_index(&day.items, *m));
    let head = div()
        .flex()
        .items_baseline()
        .gap(sp.s2)
        .pb(sp.s2)
        .border_b_1()
        .border_color(p.line)
        .when(day.today, |d| d.border_b_2().border_color(p.accent))
        .child(div().type_style(ty.heading, None).text_color(if day.today { p.accent } else { p.fg }).child(day.label.clone()))
        .child(div().type_style(ty.eyebrow, None).text_color(if day.today { p.accent } else { p.fg3 }).child(day.sub.to_uppercase()));
    let mut col = div().flex().flex_col().when(!opts.plain, |d| d.gap(sp.s2)).when(opts.headers, |d| d.child(head));
    for (i, item) in day.items.iter().enumerate() {
        if let (Some(a), Some((_, label))) = (at, line)
            && a == i
        {
            col = col.child(now_line_row(label, opts.plain, p, ty, cx));
        }
        let done = |j: Option<usize>| j.and_then(|j| day.items.get(j)).is_some_and(|x| x.done);
        col = col.child(item_row(id, di, i, n, item, now == Some(&item.id), done(i.checked_sub(1)), done(Some(i + 1)), opts.plain, p, ty, cx));
    }
    if let (Some(a), Some((_, label))) = (at, line)
        && a == n
    {
        col = col.child(now_line_row(label, opts.plain, p, ty, cx));
    }
    col
}

/// Riga dell'ora corrente: orario mono nella colonna dell'ora e filo in accento che attraversa colonna linea e voci.
fn now_line_row(label: &SharedString, plain: bool, p: &Palette, ty: &crate::TypeScale, cx: &App) -> impl IntoElement {
    let k = Kosmos::get(cx);
    let sp = k.theme.space;
    div()
        .flex()
        .items_center()
        .pb(sp.s2)
        .child(div().w(px(if plain { TIME_W_PLAIN } else { TIME_W })).pr(sp.s2).flex_none().text_right().font_family(k.theme.fonts.mono).tabular().type_style(ty.small, None).font_weight(FontWeight::SEMIBOLD).text_color(p.accent).child(label.clone()))
        .child(div().flex_1().h(px(LINE_W)).rounded_full().bg(mix(p.surface, p.accent, 0.7)))
}

#[allow(clippy::too_many_arguments)]
fn item_row(id: &ElementId, di: usize, i: usize, n: usize, item: &TimelineItem, is_now: bool, prev_done: bool, next_done: bool, plain: bool, p: &Palette, ty: &crate::TypeScale, cx: &App) -> impl IntoElement {
    let k = Kosmos::get(cx);
    let sp = k.theme.space;
    let s = k.theme.shape;
    let c = p.series(item.tint);
    let (bg, border, fg, fg2) = match item.kind {
        EventKind::Block => (Some(p.soft(c)), Some(mix(p.surface, c, 0.22)), p.fg, p.fg3),
        EventKind::Outline => (None, Some(mix(p.surface, c, 0.75)), p.fg, p.fg3),
        EventKind::Emphasis => (Some(c), Some(p.highlight), p.on_accent, p.on_accent),
    };
    let dot = if plain { DOT_PLAIN } else if item.done { DOT_DONE } else if is_now { DOT_NOW } else { DOT };
    let dot_top = if plain { DOT_TOP_PLAIN } else { DOT_TOP };
    // Linea in due metà (sopra e sotto il pallino): è piena (`ok`) dove la timeline è già arrivata.
    let half = |filled: bool| if filled { p.ok } else { p.line };
    // Forma piana: sulla voce corrente la linea si interrompe (il fondo d'accento sta al suo posto); arrivano solo le
    // mezze linee delle voci vicine.
    let broken = plain && is_now;
    let rail = div()
        .relative()
        .w(px(RAIL_W))
        .flex_none()
        .when(i > 0 && !broken, |d| d.child(div().absolute().left(px((RAIL_W - LINE_W) / 2.)).w(px(LINE_W)).top_0().h(px(dot_top)).bg(half(item.done && prev_done))))
        .when(i + 1 < n && !broken, |d| d.child(div().absolute().left(px((RAIL_W - LINE_W) / 2.)).w(px(LINE_W)).top(px(dot_top)).bottom_0().bg(half(item.done && next_done))))
        .child(
            div()
                .absolute()
                .top(px(dot_top - dot / 2.))
                .left(px((RAIL_W - dot) / 2.))
                .size(px(dot))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .when(!plain, |d| d.bg(if item.done { p.ok } else { c }).border_2().border_color(if is_now { p.accent } else if item.done { p.ok } else { p.bg }))
                .when(plain, |d| {
                    d.border(s.stroke)
                        .border_color(if is_now { p.accent } else if item.done { p.ok } else { p.line_strong })
                        .bg(if item.done { p.ok } else { p.surface })
                        .when(is_now && !item.done, |d| d.shadow(vec![BoxShadow { color: p.soft(p.accent), offset: point(Pixels::ZERO, Pixels::ZERO), blur_radius: Pixels::ZERO, spread_radius: sp.s1, inset: false }]).child(div().size(sp.s2).rounded_full().bg(p.accent)))
                })
                .when(item.done, |d| d.child(icon(IconName::Check).size(s.icon_xs).color(if plain { p.surface } else { p.bg }))),
        );
    // Prima riga dell'orario centrata sul pallino.
    let time_top = px(dot_top) - ty.small.line_height / 2.;
    let time = div()
        .w(px(if plain { TIME_W_PLAIN } else { TIME_W }))
        .when(plain, |d| d.pr(sp.s2))
        .flex_none()
        .pt(time_top)
        .text_right()
        .font_family(k.theme.fonts.mono)
        .tabular()
        .type_style(ty.small, None)
        .text_color(if is_now { p.accent } else { p.fg2 })
        .font_weight(if is_now { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
        .child(time_lines(item.time.as_deref(), is_now, plain, p, ty));
    let pill = is_now && !plain;
    let kind_line = item.label.is_some() || item.icon.is_some() || pill;
    let card = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(sp.s1)
        .px(sp.s3)
        // Forma piana: il padding verticale sta nei figli, così la linea della rotaia attraversa tutta la riga.
        .when(plain, |d| d.py(sp.s2))
        .when(!plain, |d| d.py(sp.s2))
        .rounded(s.r_md)
        .when(!plain, |d| {
            d.when_some(bg, |d, b| d.bg(b))
                .border_1()
                .border_color(if is_now { p.accent } else { border.unwrap_or(p.line) })
                .when(item.kind == EventKind::Outline, |d| d.border_dashed())
                .when(item.kind == EventKind::Emphasis, |d| d.border_2())
        })
        .when(kind_line, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s1_5)
                    .children(item.icon.clone().map(|ic| icon(ic).color(if item.kind == EventKind::Emphasis { fg } else { c })))
                    .children(item.label.clone().map(|l| div().min_w_0().truncate().type_style(ty.eyebrow, None).text_color(fg2).child(crate::inspect::text(l.to_uppercase()))))
                    .when(pill, |d| d.child(div().ml_auto().flex_none().child(Pill::new(crate::labels::Labels::get(cx).timeline.now.clone()).tone(Tone::Accent)))),
            )
        })
        .child(div().type_style(ty.body, None).font_weight(if item.done { FontWeight::NORMAL } else { FontWeight::SEMIBOLD }).text_color(if item.done { fg2 } else { fg }).child(item.title.clone()))
        .children(item.subtitle.clone().map(|t| {
            let sub = div().type_style(ty.small, None).text_color(fg2).child(t);
            if plain { div().flex().items_center().gap(sp.s1_5).child(div().size(sp.s2).flex_none().rounded(sp.s0_5).bg(c)).child(sub).into_any_element() } else { sub.into_any_element() }
        }))
        .children(item.action.clone().map(|(label, f)| {
            // Il bottone fantasma ha un margine interno: lo si toglie perché l'etichetta stia sull'asse del titolo.
            let pad = s.control_h_sm * k.theme.controls.button_pad_x;
            let b = Button::new((id.clone(), format!("act-{di}-{i}")), label).size(ButtonSize::Sm).on_click(move |_, w, cx| f(w, cx)); // componente: Button
            div().pt(sp.s1).flex().child(if plain && is_now { b.primary() } else { b.ghost().ml(-pad) })
        }));
    div()
        .id((id.clone(), format!("item-{di}-{i}")))
        .flex()
        .items_stretch()
        .when(!plain, |d| d.pb(sp.s2))
        // Forma piana: la voce corrente esce dai lati, perché il fondo d'accento copra l'intera riga.
        .when(plain && is_now, |d| d.bg(p.soft(p.accent)).rounded(s.r_md).mx(-sp.s2_5).px(sp.s2_5))
        .child(time).child(rail).child(card)
}

/// Colonna dell'orario: «09:00–10:30» (non in forma piana) si spezza in inizio e fine su due righe, la fine più chiara e senza trattino
/// (a capo, `–10:30` si leggeva come un numero negativo).
fn time_lines(time: Option<&str>, is_now: bool, plain: bool, p: &Palette, ty: &crate::TypeScale) -> impl IntoElement {
    let (start, end) = split_time(time.unwrap_or(""));
    // Forma piana: solo l'inizio, su una riga (la durata sta nella riga di dettaglio).
    let end = end.filter(|_| !plain);
    div().flex().flex_col().child(start).children(end.map(|e| div().type_style(ty.eyebrow, None).text_color(if is_now { p.accent } else { p.fg3 }).font_weight(FontWeight::NORMAL).child(e)))
}

/// (inizio, fine) di un orario scritto «inizio–fine» (trattino lungo, medio o semplice con spazi).
pub(super) fn split_time(time: &str) -> (String, Option<String>) {
    match time.split_once(['–', '—']) {
        Some((a, b)) => (a.trim().to_string(), Some(b.trim().to_string())),
        None => (time.to_string(), None),
    }
}

#[cfg(test)]
mod tests {
    use super::split_time;

    #[test]
    fn orario_si_divide_in_inizio_e_fine() {
        assert_eq!(split_time("09:00–10:30"), ("09:00".into(), Some("10:30".into())));
        assert_eq!(split_time("09:00 – 10:30"), ("09:00".into(), Some("10:30".into())));
        assert_eq!(split_time("14:30"), ("14:30".into(), None));
        assert_eq!(split_time(""), (String::new(), None));
    }
}
