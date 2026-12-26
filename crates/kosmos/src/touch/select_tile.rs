//! Riquadro di scelta (un tema, un profilo): quello scelto ha filetto e fondo d'accento.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::components::interact::Control;
use crate::components::{OnClick, TypeStyled, mix};
use crate::inspect::{self, Role};
use crate::tokens::pick::{TILE_DOT, TILE_EDGE, TILE_MIN_H};
use crate::Kosmos;

/// Campioni di colore, titolo e riga di spiegazione, centrati; il bersaglio è tutto il riquadro. Si dispone in una
/// riga o griglia dell'app (riempie la sua cella), e in un `interact::FocusGroup` le frecce passano fra i riquadri.
#[derive(IntoElement)]
pub struct SelectTile {
    id: ElementId,
    title: SharedString,
    detail: Option<SharedString>,
    colors: Vec<Hsla>,
    selected: bool,
    disabled: bool,
    on_press: Option<OnClick>,
}

impl SelectTile {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), detail: None, colors: Vec::new(), selected: false, disabled: false, on_press: None }
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Pallini di anteprima sopra il titolo (fondo e accento del tema offerto); solo decorativi.
    pub fn colors(mut self, colors: impl IntoIterator<Item = Hsla>) -> Self {
        self.colors = colors.into_iter().collect();
        self
    }

    /// Lo stato lo tiene l'app.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Tocco, clic, Invio o Spazio.
    pub fn on_press(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Box::new(f));
        self
    }
}

impl RenderOnce for SelectTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, ty) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.type_scale);
        let (title, detail, colors, on) = (self.title, self.detail, self.colors, self.selected);
        let base = if on { mix(p.raised, p.accent, p.state.soft) } else { p.raised };
        let edge = if on { p.accent } else if k.high_contrast { p.line_strong } else { p.line };
        let radius = s.r_md;
        // Il nome annunciato comprende la spiegazione.
        let name: SharedString = match &detail {
            Some(d) => format!("{title}, {d}").into(),
            None => title.clone(),
        };
        Control::new(self.id, title.clone(), Role::Radio)
            .named(name)
            .roving()
            .disabled(self.disabled)
            .selected(on)
            .checked(on)
            .activate(self.on_press)
            .build(radius, window, cx, move |lv, d| {
                d.flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(sp.s1_5)
                    .w_full()
                    .min_w_0()
                    .min_h(TILE_MIN_H)
                    .px(sp.s1_5)
                    .py(sp.s2)
                    .rounded(radius)
                    .border(TILE_EDGE)
                    .border_color(edge)
                    .bg(mix(base, p.hover, if on { 0. } else { lv.hover }))
                    .text_color(if on { p.accent } else { p.fg })
                    .when(lv.disabled, |d| d.opacity(p.state.disabled))
                    .when(!colors.is_empty(), |d| {
                        d.child(div().flex().gap(sp.s1).children(
                            colors.into_iter().map(|c| div().size(TILE_DOT).rounded_full().bg(c).border_1().border_color(p.line_strong)),
                        ))
                    })
                    .child(div().type_style(ty.small, None).font_weight(FontWeight::SEMIBOLD).child(inspect::text(title)))
                    .when_some(detail, |d, t| d.child(div().type_style(ty.caption, None).text_color(p.fg2).child(inspect::text(t))))
            })
    }
}
