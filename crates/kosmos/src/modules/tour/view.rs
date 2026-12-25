//! Disegno del tour: velo a quattro rettangoli attorno al bersaglio, anello, scheda con freccia.

use gpui_kit::base::{POPUP_PRIORITY, Placement, Positioner};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::anchor::anchor_bounds_in;
use crate::modules::layout::insets;
use super::place::{card_width, center_coach, place_coach, scrim_rects};
use super::Tour;
use crate::{Button, ButtonSize, IconName, Kosmos, Palette, Pill, Tone, TypeStyled};

/// Distanza fra bersaglio e scheda, margine dal bordo finestra, respiro dell'anello attorno al bersaglio.
const GAP: f32 = 16.;
const MARGIN: f32 = 12.;
const RING_PAD: f32 = 4.;
/// Lunghezza e profondità della freccia.
const ARROW_L: f32 = 16.;
const ARROW_D: f32 = 8.;

fn triangle(side: Placement, origin: Point<Pixels>, shift: f32) -> [Point<Pixels>; 3] {
    let (l, d) = (ARROW_L, ARROW_D);
    // (punta, base1, base2) nel riquadro della freccia; `shift` sposta di 1 px verso la scheda.
    let (tip, a, b, dx, dy) = match side {
        Placement::Bottom => ((l / 2., 0.), (0., d), (l, d), 0., shift),
        Placement::Top => ((l / 2., d), (0., 0.), (l, 0.), 0., -shift),
        Placement::Right => ((0., l / 2.), (d, 0.), (d, l), shift, 0.),
        Placement::Left => ((d, l / 2.), (0., 0.), (0., l), -shift, 0.),
    };
    let p = |(x, y): (f32, f32)| point(origin.x + px(x + dx), origin.y + px(y + dy));
    [p(tip), p(a), p(b)]
}

fn arrow(side: Placement, at: Pixels, p: &Palette) -> impl IntoElement {
    let (fill_c, line_c) = (p.float, p.line_strong);
    let (w, h) = if matches!(side, Placement::Top | Placement::Bottom) { (ARROW_L, ARROW_D) } else { (ARROW_D, ARROW_L) };
    let half = px(ARROW_L / 2.);
    let d = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            for (color, shift) in [(line_c, 0.), (fill_c, 1.)] {
                let mut path = PathBuilder::fill();
                path.add_polygon(&triangle(side, b.origin, shift), true);
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .absolute()
    .w(px(w))
    .h(px(h));
    match side {
        Placement::Bottom => d.top(px(-ARROW_D)).left(at - half),
        Placement::Top => d.bottom(px(-ARROW_D)).left(at - half),
        Placement::Right => d.left(px(-ARROW_D)).top(at - half),
        Placement::Left => d.right(px(-ARROW_D)).top(at - half),
    }
}

impl Render for Tour {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.flow.is_active() {
            return div().into_any_element();
        }
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, ty) = (*k.palette(), k.theme.shape, k.theme.type_scale);
        let at = self.flow.at();
        let (step, total) = (self.steps[at].clone(), self.steps.len());
        let win = window.viewport_size();
        let target = anchor_bounds_in(cx, window.window_handle().window_id(), &step.anchor).map(|b| b.dilate(px(RING_PAD)));
        if target.is_some() {
            // Se in questo fotogramma il bersaglio sparisce lo si sa solo dopo: un altro disegno porta la scheda al centro.
            let key = step.anchor.clone();
            window.on_next_frame(move |window, cx| {
                if anchor_bounds_in(cx, window.window_handle().window_id(), &key).is_none() {
                    window.refresh();
                }
            });
        }
        let width = card_width(s.inspector_w, win.width, px(MARGIN));
        let measured = self.card.get();
        // Prima misura: altezza stimata dalla larghezza, poi la scheda rimanda un fotogramma con quella vera.
        let card = size(width, if measured.height > Pixels::ZERO { measured.height } else { width * 0.6 });
        let (origin, coach) = match target {
            Some(t) => {
                let usable = size(win.width, (win.height - insets(cx).bottom).max(Pixels::ZERO));
                let c = place_coach(t, card, step.placement, usable, px(GAP), px(MARGIN));
                (c.origin, Some(c))
            }
            None => (center_coach(card, win), None),
        };
        let scrim = |ix: usize, b: Bounds<Pixels>| div().id(("tour-scrim", ix)).absolute().left(b.origin.x).top(b.origin.y).w(b.size.width).h(b.size.height).bg(p.scrim).occlude();
        let mut layer = div()
            .id("tour-layer")
            .key_context("KosmosTour")
            .track_focus(&self.focus)
            .w(win.width)
            .h(win.height)
            .relative()
            .on_key_down(cx.listener(|t, ev: &KeyDownEvent, w, cx| match ev.keystroke.key.as_str() {
                "escape" => t.skip(w, cx),
                // Con un bottone a fuoco Invio è suo.
                "enter" if !t.focus.is_focused(w) => {}
                "enter" | "right" => t.next(w, cx),
                "left" => t.back(w, cx),
                _ => {}
            }));
        match target {
            Some(t) => {
                for (ix, b) in scrim_rects(t, win).into_iter().enumerate() {
                    layer = layer.child(scrim(ix, b));
                }
                layer = layer
                    // Il bersaglio resta visibile ma non cliccabile durante il tour.
                    .child(div().id("tour-hole").absolute().left(t.origin.x).top(t.origin.y).w(t.size.width).h(t.size.height).occlude())
                    .child(div().absolute().left(t.origin.x).top(t.origin.y).w(t.size.width).h(t.size.height).rounded(s.r_md).border_2().border_color(p.accent));
            }
            None => layer = layer.child(scrim(0, Bounds::new(point(Pixels::ZERO, Pixels::ZERO), win))),
        }
        let probe = self.card.clone();
        let measure = canvas(
            move |b, window, _| {
                let old = probe.replace(b.size);
                if (old.height - b.size.height).abs() > s.hairline / 2. {
                    window.refresh();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let l = self.labels.clone();
        let id = |name: &'static str| ElementId::NamedInteger(name.into(), at as u64);
        let first = at == 0;
        let last = at + 1 == total;
        let body = div()
            .id(("tour-card", at))
            .occlude()
            .absolute()
            .left(origin.x)
            .top(origin.y)
            .w(width)
            .p(s.page_pad)
            .rounded(s.r_xl)
            .bg(p.float)
            .border_1()
            .border_color(p.line_strong)
            .shadow(p.shadow(crate::Elevation::Modal, s.card_shadow))
            .flex()
            .flex_col()
            .gap(sp.s3)
            .child(measure)
            .when_some(coach, |d, c| d.child(arrow(c.side, c.arrow, &p)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s2)
                    .child(Pill::new(format!("{} {} {}", at + 1, l.of, total)).tone(Tone::Accent).mono(true))
                    .child(div().flex().gap(sp.s1).children((0..total).map(|i| div().size(s.r_sm * 0.75).rounded_full().bg(if i == at { p.accent } else { p.line_strong }))))
                    .child(div().ml_auto().child(Button::new(id("tour-skip"), l.skip.clone()).ghost().size(ButtonSize::Sm).on_click(cx.listener(|t, _, w, cx| t.skip(w, cx))))), // componente: Button
            )
            .child(div().type_style(ty.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(step.title.clone()))
            .child(div().type_style(ty.body, None).text_color(p.fg2).child(step.text.clone()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(div().when(first, |d| d.invisible()).child(Button::new(id("tour-back"), l.back.clone()).ghost().icon(IconName::ArrowLeft).on_click(cx.listener(|t, _, w, cx| t.back(w, cx))))) // componente: Button
                    .child(div().ml_auto().child(Button::new(id("tour-next"), if last { l.done.clone() } else { l.next.clone() }).primary().on_click(cx.listener(|t, _, w, cx| t.next(w, cx))))), // componente: Button
            );
        let body = if cx.reduce_motion() {
            body.into_any_element()
        } else {
            body.with_animation(ElementId::NamedInteger("tour-in".into(), at as u64), k.theme.motion.appear(), |el, t| el.opacity(t.clamp(0., 1.))).into_any_element()
        };
        deferred(Positioner::corner(Anchor::TopLeft, point(Pixels::ZERO, Pixels::ZERO)).child(layer.child(body))).with_priority(POPUP_PRIORITY).into_any_element()
    }
}
