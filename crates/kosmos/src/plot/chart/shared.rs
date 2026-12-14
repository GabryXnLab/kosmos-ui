//! Pezzi comuni ai grafici: stato vuoto, legenda che accende e spegne le voci, scheda al passaggio.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::components::interact::Control;
use crate::inspect::{Probe, Role};
use crate::{Button, EmptyState, IconName, Labels, OverlayCard, Palette, TypeRole, TypeStyled};

pub(super) type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// Stato vuoto configurato dall'app (`empty_state(..)`).
pub(super) struct Empty {
    title: SharedString,
    detail: Option<SharedString>,
    action: Option<(SharedString, Action)>,
}

impl Empty {
    pub(super) fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { title: title.into(), detail: Some(detail.into()), action: Some((label.into(), Rc::new(f))) }
    }
}

/// Lo stato vuoto a tutta area (senza configurazione: `DataViewLabels::empty`).
pub(super) fn empty_view(empty: Option<&Empty>, id: EntityId, cx: &App) -> AnyElement {
    let state = EmptyState::new(empty.map_or_else(|| Labels::get(cx).data_view.empty.clone(), |e| e.title.clone())).icon(IconName::ChartLine);
    let state = state.when_some(empty.and_then(|e| e.detail.clone()), |s, d| s.detail(d));
    let state = state.when_some(empty.and_then(|e| e.action.clone()), |s, (label, f)| {
        s.action(Button::new(("kosmos-chart-empty", id), label).on_click(move |_, w, cx| f(w, cx))) // componente: Button
    });
    div().size_full().flex().items_center().justify_center().child(state).into_any_element()
}

/// Legenda sopra il grafico: `(nome, tinta, spenta)`; un clic chiama `toggle(vista, indice)`.
#[allow(clippy::too_many_arguments)]
pub(super) fn legend<V: 'static>(
    items: impl Iterator<Item = (SharedString, Hsla, bool)>,
    indices: impl Iterator<Item = usize>,
    id: EntityId,
    p: &Palette,
    radius: Pixels,
    window: &mut Window,
    cx: &mut Context<V>,
    toggle: fn(&mut V, usize, &mut Context<V>),
) -> Div {
    let p = *p;
    let me = cx.entity();
    let chips: Vec<_> = items
        .zip(indices)
        .map(|((name, color, off), i)| {
            let me = me.clone();
            let activate: crate::components::OnClick = Box::new(move |_, _, cx| me.update(cx, |this, cx| toggle(this, i, cx)));
            let id = ElementId::named_usize(format!("kosmos-chart-legend-{}", id.as_u64()), i);
            let inner = div()
                .role(TypeRole::Small, cx) // componente: TypeStyled::role (stile del testo, non accessibilità)
                .flex()
                .items_center()
                .gap_2()
                .text_color(if off { p.fg3 } else { p.fg2 })
                .child(div().w(px(10.)).h(px(3.)).rounded_full().bg(if off { p.fg3 } else { color }))
                .child(name.clone());
            Control::new(id, name, Role::Toggle).selected(!off).activate(Some(activate)).build(radius, window, cx, |lv, d| {
                d.px_2().py_1().rounded(radius).bg(p.hover.opacity(lv.hover)).child(inner)
            })
        })
        .collect();
    div().flex().flex_wrap().gap_1().children(chips)
}

/// Scheda al passaggio: intestazione `fg3` e una riga `(tinta, nome, valore)` per voce.
pub(super) fn card(header: String, rows: Vec<(Hsla, SharedString, String)>, p: &Palette, mono: &'static str) -> OverlayCard {
    let rows = rows.into_iter().map(|(color, name, value)| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().size(px(8.)).rounded_full().bg(color))
            .child(div().flex_1().text_color(p.fg2).child(name))
            .child(div().pl_3().text_color(p.fg).child(crate::mono_number(&value, mono)))
    });
    OverlayCard::new().child(div().pb_1().text_color(p.fg3).child(header)).children(rows)
}

/// Scheda assoluta a `reach` px dall'ancora `x` (dal bordo sinistro del grafico) e a `top` dall'alto; con `flip_right`
/// e `x` oltre metà larghezza si ribalta a sinistra dell'ancora, per restare dentro.
pub(super) fn floating(card: OverlayCard, x: f32, reach: f32, top: f32, width: Pixels, flip_right: bool, cx: &App) -> AnyElement {
    let flip = flip_right && x > f32::from(width) * 0.5;
    div()
        .absolute()
        .top(px(top))
        .when(flip, |d| d.right(width - px(x) + px(reach)))
        .when(!flip, |d| d.left(px(x + reach)))
        .role(TypeRole::Small, cx) // componente: TypeStyled::role (stile del testo, non accessibilità)
        .child(card)
        .into_any_element()
}

/// Nodo dell'ispettore di un grafico: un'immagine il cui nome dice cosa mostra, dai nomi delle serie
/// (`ChartLabels::figure`), o `ChartLabels::figure_plain` se non ne ha. Da chiamare dentro `.probe(|| ..)`: gira solo
/// con l'ispettore attivo.
pub(crate) fn figure_probe<'a>(names: impl IntoIterator<Item = &'a SharedString>, cx: &App) -> Probe {
    let l = &Labels::get(cx).chart;
    let names: Vec<&str> = names.into_iter().map(|n| n.as_ref()).filter(|n| !n.is_empty()).collect();
    let text = if names.is_empty() { l.figure_plain.to_string() } else { crate::labels::fill(&l.figure, "series", names.join(", ")) };
    Probe::new(Role::Image).text(text)
}
