//! Pezzi in coda a un campo: l'unità e «Usa l'esempio». Li condividono `Field` e `MathField`, così hanno lo stesso aspetto.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{OnClick, mix};
use crate::inspect::Role;
use crate::tokens::Palette;
use crate::{Kosmos, TypeStyled};

/// Unità di misura attenuata, in mono.
pub(crate) fn unit_chip(unit: SharedString, k: &Kosmos, p: &Palette) -> Div {
    div().flex_none().type_style(k.theme.type_scale.small, None).font_family(k.theme.fonts.mono).text_color(p.fg3).child(unit)
}

/// Pulsante «Usa l'esempio»: `id` distingue i campi della stessa finestra, `label` è il testo di `FieldLabels::use_example`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn example_chip(id: usize, label: SharedString, k: &Kosmos, p: &Palette, window: &mut Window, cx: &mut App, on_click: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement {
    let sp = k.theme.space;
    let p = *p;
    let type_style = k.theme.type_scale.small;
    let act: OnClick = Box::new(move |_, w, cx| on_click(w, cx));
    Control::new(("campo-esempio", id).into(), label.clone(), Role::Button).activate(Some(act)).build(k.theme.shape.r_md, window, cx, move |lv, d| {
        d.flex_none()
            .px(sp.s2)
            .py(sp.s1)
            .rounded_full()
            .type_style(type_style, None)
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.accent)
            .bg(mix(transparent_black(), p.soft(p.accent), lv.hover))
            .child(label)
    })
}
