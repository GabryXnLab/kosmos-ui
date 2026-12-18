//! `Timeline::hour_lanes`: una corsia oraria per giorno (0-24), le finestre «acceso» come tratti, inizi e fine come
//! pallino pieno e vuoto e la linea del momento (`now_line`) sul giorno di oggi. Si disegna solo ciò che l'app dà: un
//! giorno senza finestre è una corsia vuota, mai una finestra supposta.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Timeline;
use crate::{Kosmos, Labels, TypeStyled};

/// Corsia.
#[derive(Clone)]
pub struct DayLane {
    pub label: SharedString,
    pub today: bool,
    /// Finestre «acceso» `(da, a)`.
    pub windows: Vec<(f32, f32)>,
    /// Inizi (`true`, pallino pieno) e fine (`false`, vuoto).
    pub marks: Vec<(f32, bool)>,
}

impl DayLane {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), today: false, windows: Vec::new(), marks: Vec::new() }
    }

    pub fn today(mut self, t: bool) -> Self {
        self.today = t;
        self
    }

    pub fn window(mut self, from: f32, to: f32) -> Self {
        self.windows.push((from, to));
        self
    }

    pub fn mark(mut self, at: f32, start: bool) -> Self {
        self.marks.push((at, start));
        self
    }
}

const LABEL_W: f32 = 74.;
const LANE_H: f32 = 16.;
const TRACK_PAD: f32 = 3.;
const MARK: f32 = 8.;
const NOW_W: f32 = 2.;
const NOW_OVER: f32 = 2.;
/// Larghezza minima di un tratto: una finestra cortissima resta visibile.
const MIN_WINDOW: f32 = 0.004;
const WINDOW_ALPHA: f32 = 0.4;

/// Frazione del giorno di un minuto (0..1440), tenuta dentro la corsia.
pub(super) fn day_fraction(minute: i32) -> f32 {
    (minute as f32 / 1440.).clamp(0., 1.)
}

pub(super) fn render(t: Timeline, cx: &mut App) -> AnyElement {
    let k = *Kosmos::get(cx);
    let (p, ty, sp, mono) = (*k.palette(), k.theme.type_scale, k.theme.space, k.theme.fonts.mono);
    let l = Labels::get(cx).timeline.clone();
    let (label_w, half) = (px(LABEL_W), px(MARK / 2.));
    let now = t.now_line.as_ref().map(|(m, _)| day_fraction(*m));
    let axis = div().flex().gap(sp.s2).child(div().w(px(LABEL_W)).flex_none()).child(
        div().relative().flex_1().h(px(LANE_H)).children([0u8, 6, 12, 18, 24].map(|h| {
            let at = f32::from(h) / 24.;
            div().absolute().top(Pixels::ZERO).when(h == 24, |d| d.right(Pixels::ZERO)).when(h < 24, |d| d.left(relative(at))).type_style(ty.small, None).font_family(mono).text_color(p.fg3).child(format!("{h:02}"))
        })),
    );
    let rows: Vec<_> = t
        .lanes
        .iter()
        .flatten()
        .map(|d| {
            let mut track = div().relative().flex_1().h(px(LANE_H)).rounded_full().bg(p.press).overflow_hidden();
            for &(a, b) in &d.windows {
                track = track.child(div().absolute().top(px(TRACK_PAD)).bottom(px(TRACK_PAD)).left(relative(a)).w(relative((b - a).max(MIN_WINDOW))).rounded_full().bg(p.fg2.opacity(WINDOW_ALPHA)));
            }
            let mut host = div().relative().flex_1().h(px(LANE_H)).child(track);
            for &(at, start) in &d.marks {
                let dot = div().absolute().top(px((LANE_H - MARK) / 2.)).left(relative(at)).ml(-half).size(px(MARK)).rounded_full();
                host = host.child(if start { dot.bg(p.fg) } else { dot.border_2().border_color(p.fg).bg(p.surface) });
            }
            if let (true, Some(n)) = (d.today, now) {
                host = host.child(div().absolute().top(px(-NOW_OVER)).bottom(px(-NOW_OVER)).left(relative(n)).w(px(NOW_W)).rounded_full().bg(p.accent));
            }
            div().flex().items_center().gap(sp.s2).child(div().w(px(LABEL_W)).flex_none().type_style(ty.small, None).font_family(mono).text_color(if d.today { p.fg } else { p.fg3 }).child(d.label.clone())).child(host)
        })
        .collect();
    let key = |swatch: Div, text: SharedString| div().flex().items_center().gap(sp.s1_5).child(swatch).child(text);
    let legend = div()
        .flex()
        .items_center()
        .gap(sp.s3)
        .pl(label_w + sp.s2)
        .type_style(ty.small, None)
        .text_color(p.fg3)
        .child(key(div().w(px(MARK * 1.75)).h(px(MARK * 0.75)).rounded_full().bg(p.fg2.opacity(WINDOW_ALPHA)), l.lane_on.clone()))
        .child(key(div().size(px(MARK)).rounded_full().bg(p.fg), l.lane_start.clone()))
        .child(key(div().size(px(MARK)).rounded_full().border_2().border_color(p.fg), l.lane_end.clone()))
        .when_some(t.now_line.as_ref().map(|(_, s)| s.clone()), |d, s| d.child(key(div().w(px(NOW_W)).h(px(MARK * 1.25)).rounded_full().bg(p.accent), s)));
    div().flex().flex_col().gap(sp.s2).child(axis).children(rows).child(div().pt(sp.s1).child(legend)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{DayLane, day_fraction};

    #[test]
    fn minutes_map_to_the_lane_and_stay_inside() {
        assert_eq!(day_fraction(720), 0.5);
        assert_eq!(day_fraction(-5), 0.);
        assert_eq!(day_fraction(2000), 1.);
    }

    #[test]
    fn a_lane_without_windows_is_empty_not_guessed() {
        let l = DayLane::new("lun").today(true).window(0.25, 0.5).mark(0.25, true).mark(0.5, false);
        assert!(l.today && l.windows == [(0.25, 0.5)] && l.marks == [(0.25, true), (0.5, false)]);
        assert!(DayLane::new("mar").windows.is_empty());
    }
}
