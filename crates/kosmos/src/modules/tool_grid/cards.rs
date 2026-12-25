//! Card del launcher: piena (con descrizione ed esempio) e compatta (Recenti, Preferiti).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::plan::{Tint, ToolEntry};
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::TypeStyled;
use crate::overlays::match_marks;
use crate::{Card, IconName, Kosmos, MarkedText, TileSize, icon, mix};

/// Testo con le parti trovate da `query` evidenziate; senza ricerca, il testo semplice.
fn marked(text: &SharedString, query: &str, subsequence: bool) -> AnyElement {
    let marks = if query.trim().is_empty() { Vec::new() } else { match_marks(query, text, subsequence) };
    if marks.is_empty() { crate::inspect::text(text.clone()) } else { MarkedText::new(text.clone(), &marks).into_any_element() }
}

/// Anello d'accento intorno alla card raggiunta con la tastiera: bordo pieno più un alone di `bar` px che non sposta il layout.
fn ringed(card: Card, active: bool, ring: Hsla, radius: Pixels, spread: Pixels, rest: Vec<BoxShadow>) -> Card {
    let card = card.rounded(radius);
    if !active {
        return card;
    }
    let halo = BoxShadow { color: ring.opacity(0.28), offset: point(Pixels::ZERO, Pixels::ZERO), blur_radius: Pixels::ZERO, spread_radius: spread, inset: false };
    card.border_color(ring).shadow(std::iter::once(halo).chain(rest).collect::<Vec<_>>())
}

/// Stella dei preferiti: in alto a destra della card piena, `highlight` quando accesa.
pub(super) fn star(id: ElementId, on: bool, label: SharedString, window: &mut Window, cx: &mut App, toggle: impl Fn(&mut Window, &mut App) + 'static) -> AnyElement {
    let k = *Kosmos::get(cx);
    let (p, s) = (*k.palette(), k.theme.shape);
    let activate: crate::components::OnClick = Box::new(move |_, w, cx| {
        cx.stop_propagation();
        toggle(w, cx);
    });
    Control::new(id, label, Role::Toggle).selected(on).activate(Some(activate)).build(s.r_xs, window, cx, |lv, d| {
        d.absolute()
            .top(k.theme.space.s3)
            .right(k.theme.space.s3)
            .size(s.control_h_sm)
            .flex()
            .items_center()
            .justify_center()
            .rounded(s.r_xs)
            .bg(mix(transparent_black(), p.hover, lv.hover))
            .child(icon(IconName::Star).color(if on { p.highlight } else { p.fg2 }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }).into_any_element()
}

/// Card piena: riquadro colorato, nome, categoria, descrizione di due righe, esempio in mono e stella.
#[allow(clippy::too_many_arguments)]
pub(super) fn full_card(
    id: ElementId,
    t: &ToolEntry,
    (category, tint): (&str, Tint),
    query: &str,
    active: bool,
    star_el: impl IntoElement,
    cx: &App,
    open: impl Fn(&mut Window, &mut App) + 'static,
) -> Card {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let (p, s) = (*k.palette(), k.theme.shape);
    let ty = k.theme.type_scale;
    let top = div()
        .flex()
        .items_center()
        .gap(sp.s3)
        .child(tint.tile(t.icon.clone()).size(TileSize::Md))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                // Il nome riserva solo l'icona della stella (a `sp.s3` dal bordo) e va su due righe invece di troncarsi.
                .child(div().pr(s.control_h_sm + sp.s1).text_ellipsis().line_clamp(2).type_style(ty.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(marked(&t.name, query, true)))
                .child(div().type_style(ty.small, None).text_color(p.fg3).child(SharedString::from(category.to_string()))),
        );
    let example = div()
        .flex()
        .items_center()
        .gap(sp.s2)
        .min_w_0()
        .px(sp.s2_5)
        .py(sp.s2)
        .rounded(s.r_xs)
        .bg(p.raised)
        .border_1()
        .border_color(p.line)
        .font_family(k.theme.fonts.mono)
        .type_style(ty.small, None)
        .text_color(p.fg2)
        .child(icon(IconName::CornerDownRight).size(s.icon_sm).color(tint.color(&p)))
        .child(div().truncate().child(marked(&t.example, query, false)));
    let card = Card::new()
        .id(id)
        .padding(sp.s4)
        .relative()
        .gap(sp.s3)
        .child(top)
        .child(div().min_h(s.control_h).type_style(ty.small, None).text_color(p.fg2).child(marked(&t.summary, query, false)))
        .when(!t.example.is_empty(), |c| c.child(example))
        .child(star_el)
        .on_click(move |_, w, cx| open(w, cx)); // componente: Card
    ringed(card, active, p.accent, s.r_lg, s.bar, p.shadow(crate::Elevation::Card, s.card_shadow))
}

/// Card compatta (una riga): riquadro, nome e categoria.
pub(super) fn mini_card(
    id: ElementId,
    t: &ToolEntry,
    (category, tint): (&str, Tint),
    active: bool,
    cx: &App,
    open: impl Fn(&mut Window, &mut App) + 'static,
) -> Card {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let (p, s) = (*k.palette(), k.theme.shape);
    let ty = k.theme.type_scale;
    let card = Card::new()
        .id(id)
        .padding(sp.s2_5)
        .flex_row()
        .items_center()
        .gap(sp.s3)
        .child(tint.tile(t.icon.clone()).size(TileSize::Md))
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(div().truncate().type_style(ty.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(crate::inspect::text(t.name.clone())))
                .child(div().truncate().type_style(ty.small, None).text_color(p.fg3).child(crate::inspect::text(category.to_string()))),
        )
        .on_click(move |_, w, cx| open(w, cx)); // componente: Card
    ringed(card, active, p.accent, s.r_lg, s.bar, p.shadow(crate::Elevation::Card, s.card_shadow))
}

#[cfg(test)]
mod tests {
    #[test]
    fn title_clears_the_star() {
        // la stella (control_h_sm) sta a s3 dal bordo, il padding della card è s4: il titolo riserva control_h_sm + s1
        for sp in [crate::Space::comfortable(), crate::Space::compact()] {
            let (clear, needed) = (sp.s1, sp.s3 - sp.s4 + sp.s1_5);
            assert!(clear >= needed);
        }
    }
}
