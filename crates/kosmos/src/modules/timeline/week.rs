//! `Timeline::week_grid`: gli stessi giorni e le stesse voci in colonne affiancate (briefing dei prossimi giorni). Ogni
//! giorno ha l'intestazione (numero grande, eyebrow, oggi con bordo accent) e le voci come tessere tinte del loro colore.
//! Sotto `MIN_COL` px per colonna (misurati sul contenitore, fotogramma precedente) i giorni diventano una lista
//! verticale: intestazione del giorno e sotto le sue voci a tutta larghezza, senza scorrimento orizzontale.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Timeline, TimelineDay, TimelineItem};
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{EventKind, IconName, Kosmos, Palette, TypeScale, TypeStyled, icon, mix};

/// Larghezza minima di una colonna: con 7 giorni e lo spazio fra colonne `sp.s3`, 7·MIN_COL + 6·gap ≈ 900 px di contenitore.
pub(super) const MIN_COL: f32 = 124.;
/// Barra di tinta a sinistra della tessera.
const BAR_W: f32 = 3.;

/// Larghezza sotto la quale `n` colonne separate da `gap` non entrano più e i giorni passano in lista verticale.
pub(super) fn min_width(n: usize, gap: f32) -> f32 {
    n as f32 * MIN_COL + n.saturating_sub(1) as f32 * gap
}

/// Lista verticale per un contenitore misurato di `width` px (0 = non ancora misurato: colonne).
pub(super) fn stacked(width: f32, n: usize, gap: f32) -> bool {
    width > 0. && width < min_width(n, gap)
}

pub(super) fn render(t: Timeline, window: &mut Window, cx: &mut App) -> AnyElement {
    let width = window.use_keyed_state((t.id.clone(), "week-width"), cx, |_, _| 0f32);
    let w = *width.read(cx);
    let measure = canvas(
        {
            let width = width.clone();
            move |bounds, window, cx| {
                let now = f32::from(bounds.size.width);
                if (now - *width.read(cx)).abs() > 0.5 {
                    width.update(cx, |w, _| *w = now);
                    window.request_animation_frame();
                }
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
    .top_0()
    .left_0();
    let k = Kosmos::get(cx);
    let (p, ty, sp) = (*k.palette(), k.theme.type_scale, k.theme.space);
    let vertical = stacked(w, t.days.len(), f32::from(sp.s3));
    let cols = t.days.iter().enumerate().map(|(di, day)| column(&t.id, di, day, vertical, &p, &ty, window, cx)).collect::<Vec<_>>();
    div()
        .id((t.id.clone(), "week"))
        .relative()
        .w_full()
        .child(measure)
        .child(div().flex().when(vertical, |d| d.flex_col()).when(!vertical, |d| d.items_start()).gap(if vertical { sp.s5 } else { sp.s3 }).children(cols))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn column(id: &ElementId, di: usize, day: &TimelineDay, vertical: bool, p: &Palette, ty: &TypeScale, window: &mut Window, cx: &mut App) -> AnyElement {
    let sp = Kosmos::get(cx).theme.space;
    let head = div()
        .flex()
        .items_baseline()
        .gap(sp.s2)
        .pb(sp.s2)
        .border_b_1()
        .border_color(p.line)
        .when(day.today, |d| d.border_b_2().border_color(p.accent))
        .child(div().type_style(ty.title, None).tabular().text_color(p.fg).child(day.label.clone()))
        .child(div().type_style(ty.eyebrow, None).text_color(if day.today { p.accent } else { p.fg3 }).child(day.sub.to_uppercase()));
    div()
        .when(!vertical, |d| d.flex_1().min_w(px(MIN_COL)))
        .flex()
        .flex_col()
        .gap(sp.s2)
        .child(head)
        .children(day.items.iter().enumerate().map(|(i, item)| tile(id, di, i, item, p, ty, window, cx)).collect::<Vec<_>>())
        .when(day.items.is_empty(), |d| d.child(div().pt(sp.s1).type_style(ty.small, None).text_color(p.disabled_of(p.fg3, p.surface)).child("—")))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn tile(id: &ElementId, di: usize, i: usize, item: &TimelineItem, p: &Palette, ty: &TypeScale, window: &mut Window, cx: &mut App) -> AnyElement {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let c = p.series(item.tint);
    let (bg, border, ink, ink2) = match item.kind {
        EventKind::Block => (Some(p.soft(c)), mix(p.surface, c, 0.22), p.fg, p.fg3),
        EventKind::Outline => (None, mix(p.surface, c, 0.55), p.fg, p.fg3),
        EventKind::Emphasis => (Some(c), p.highlight, p.on_accent, p.on_accent),
    };
    let top = item.time.is_some() || item.label.is_some() || item.icon.is_some();
    let action = item.action.clone().map(|(label, f)| {
        let activate: crate::components::OnClick = Box::new(move |_, w, cx| f(w, cx));
        Control::new((id.clone(), format!("wk-act-{di}-{i}")).into(), label.clone(), Role::Button).activate(Some(activate)).build(k.theme.shape.r_xs, window, cx, |lv, d| {
            d.mt(sp.s0_5)
                .flex()
                .items_center()
                .gap(sp.s1)
                .type_style(ty.small, None)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(mix(ink2, c, lv.hover))
                .child(label)
                .child(icon(IconName::ArrowRight).size(k.theme.shape.icon_sm))
        })
    });
    let tile_id: ElementId = (id.clone(), format!("wk-{di}-{i}")).into();
    let (hover, on_hover) = crate::components::hover_level(&tile_id, window, cx);
    div()
        .id(tile_id)
        .relative()
        .flex()
        .flex_col()
        .gap(sp.s1_5)
        .min_w_0()
        .pt(sp.s2_5)
        .pb(sp.s2_5)
        .pr(sp.s2_5)
        .pl(sp.s4)
        .rounded(k.theme.shape.r_md)
        .when_some(bg, |d, b| d.bg(b))
        .border_1()
        .border_color(mix(border, mix(p.surface, c, 0.5), hover))
        .on_hover(on_hover)
        .when(item.kind == EventKind::Outline, |d| d.border_dashed())
        .child(div().absolute().left(sp.s1_5).top(sp.s2_5).bottom(sp.s2_5).w(px(BAR_W)).rounded_full().bg(if item.kind == EventKind::Emphasis { ink } else { c }))
        .when(top, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(sp.s1_5)
                    .child(div().flex_none().whitespace_nowrap().type_style(ty.small, None).font_family(k.theme.fonts.mono).tabular().font_weight(FontWeight::SEMIBOLD).text_color(if item.kind == EventKind::Emphasis { ink } else { c }).children(item.time.clone()))
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(sp.s1)
                            .text_color(ink2)
                            .children(item.icon.clone().map(|ic| icon(ic).size(k.theme.shape.icon_sm).color(ink2)))
                            .children(item.label.clone().map(|l| div().min_w_0().truncate().type_style(ty.eyebrow, None).child(crate::inspect::text(l.to_uppercase())))),
                    ),
            )
        })
        .child(div().type_style(ty.body, None).font_weight(FontWeight::SEMIBOLD).text_color(ink).child(item.title.clone()))
        .children(item.subtitle.clone().map(|t| div().type_style(ty.small, None).text_color(ink2).child(t)))
        .children(action)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{min_width, stacked};

    #[test]
    fn stacks_only_when_measured_and_too_narrow() {
        assert!(!stacked(0., 7, 12.), "non misurato: colonne");
        assert!(stacked(min_width(7, 12.) - 1., 7, 12.));
        assert!(!stacked(min_width(7, 12.), 7, 12.));
    }

    #[test]
    fn seven_columns_scroll_below_about_900_px() {
        let w = min_width(7, 12.);
        assert!((880.0..=940.0).contains(&w), "{w}");
        assert_eq!(min_width(1, 12.), super::MIN_COL);
        assert_eq!(min_width(0, 12.), 0.);
    }
}
