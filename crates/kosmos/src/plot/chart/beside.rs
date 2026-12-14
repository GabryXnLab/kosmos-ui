//! Legenda a lato dei grafici ad archi: una voce per riga (tinta, nome in grassetto, dettaglio sotto), che si accoda
//! al disegno se la larghezza basta e va a capo sotto altrimenti. Un clic accende o spegne la voce.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{Palette, TypeRole, TypeStyled};

/// Larghezza minima della colonna: sotto questa la legenda va a capo; con i valori a destra serve di più.
const MIN_W: f32 = 150.;
const MIN_W_VALUES: f32 = 190.;

/// Spazio fra il disegno e la legenda quando stanno sulla stessa riga.
pub(super) const GAP: f32 = 16.;
/// Quota della larghezza disponibile che il disegno può prendere: il resto è della legenda, così i nomi lunghi non si tagliano.
const RING_SHARE: f32 = 0.45;
/// Il disegno non scende sotto questa frazione del lato richiesto.
const RING_MIN: f32 = 0.6;

/// Lato del disegno con la legenda a lato: quello richiesto se la card è larga, altrimenti proporzionale alla larghezza
/// disponibile (mai sotto `RING_MIN` del richiesto). `avail` 0 = non ancora misurata.
pub(super) fn ring_side(side: f32, avail: f32) -> f32 {
    if avail <= 0. {
        return side;
    }
    side.min(RING_SHARE * (avail - GAP)).max(side * RING_MIN)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn legend<V: 'static>(
    entries: Vec<(SharedString, Hsla)>,
    details: Vec<Option<SharedString>>,
    values: Vec<Option<SharedString>>,
    hidden: &[bool],
    id: EntityId,
    p: &Palette,
    radius: Pixels,
    mono: &'static str,
    window: &mut Window,
    cx: &mut Context<V>,
    toggle: fn(&mut V, usize, &mut Context<V>),
) -> Div {
    let p = *p;
    let min_w = if values.iter().any(Option::is_some) { MIN_W_VALUES } else { MIN_W };
    let me = cx.entity();
    let rows: Vec<_> = entries.into_iter().enumerate().map(|(i, (name, color))| {
        let off = hidden.get(i).copied().unwrap_or(false);
        let detail = details.get(i).cloned().flatten();
        let value = values.get(i).cloned().flatten();
        let me = me.clone();
        let activate: crate::components::OnClick = Box::new(move |_, _, cx| me.update(cx, |this, cx| toggle(this, i, cx)));
        let ctl_id = ElementId::named_usize(format!("kosmos-round-legend-{}", id.as_u64()), i);
        let (name_el, detail_el, value_el) = (
            div().role(TypeRole::Body, cx).min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().font_weight(FontWeight::SEMIBOLD).text_color(if off { p.fg3 } else { p.fg }).child(name.clone()), // componente: TypeStyled::role (stile del testo, non accessibilità)
            detail.map(|d| div().role(TypeRole::Small, cx).min_w_0().text_color(p.fg3).child(d)), // componente: TypeStyled::role (stile del testo, non accessibilità)
            value.map(|v| div().flex_none().role(TypeRole::Small, cx).font_family(mono).tabular().font_weight(FontWeight::SEMIBOLD).text_color(if off { p.fg3 } else { p.fg }).child(v)), // componente: TypeStyled::role (stile del testo, non accessibilità)
        );
        Control::new(ctl_id, name, Role::Toggle).selected(!off).activate(Some(activate)).build(radius, window, cx, |lv, d| {
            d.flex()
                .min_w_0()
                .items_start()
                .gap_2()
                .px_2()
                .py_1()
                .rounded(radius)
                .bg(p.hover.opacity(lv.hover))
                .child(div().mt(px(5.)).size(px(8.)).flex_none().rounded(px(3.)).bg(if off { p.fg3 } else { color }))
                .child(div().min_w_0().flex_1().flex().flex_col().child(name_el).children(detail_el))
                .children(value_el)
        })
    }).collect();
    div().flex().flex_col().gap_1().flex_1().min_w(px(min_w)).children(rows)
}

#[cfg(test)]
mod tests {
    use super::ring_side;

    #[test]
    fn ring_shrinks_with_the_card_but_not_below_the_floor() {
        assert_eq!(ring_side(170., 0.), 170.);
        assert_eq!(ring_side(170., 700.), 170.);
        let narrow = ring_side(170., 335.);
        assert!(narrow < 170. && narrow > 170. * 0.6, "{narrow}");
        assert!(335. - 16. - narrow > 170., "alla legenda resta più del disegno: {narrow}");
        assert!((ring_side(170., 100.) - 102.).abs() < 1e-3);
    }
}
