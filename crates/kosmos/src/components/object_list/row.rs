//! `ObjectRow`: una riga dell'elenco. Il colore viene da un indice di palette (`series`), mai da un colore libero.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::state::{RowEdge, RowMarker, RowOutline, RowState, RowStatus};
use crate::components::interact::Control;
use crate::components::{IconButton, IconName, OnClick, icon, mix};
use crate::inspect::Role;
use crate::panels::{MenuEntry, menu_dropdown, menu_from_entries};
use crate::tokens::Palette;
use crate::{Kosmos, Labels, TypeStyled};

/// Riga d'oggetto: pastiglia colore-visibilità, slot di testo, valore, errore, slider e menu.
#[derive(IntoElement)]
pub struct ObjectRow {
    pub(super) id: ElementId,
    pub(super) series: usize,
    pub(super) state: RowState,
    command: Option<SharedString>,
    slot: Option<AnyElement>,
    note: Option<SharedString>,
    exact: Option<SharedString>,
    value: Option<SharedString>,
    message: Option<SharedString>,
    fix: Option<(SharedString, OnClick)>,
    slider: Option<(SharedString, SharedString, AnyElement, Option<IconButton>)>,
    menu: Vec<MenuEntry>,
    action: Option<IconButton>,
    on_toggle: Option<OnClick>,
    on_select: Option<OnClick>,
    on_dismiss: Option<OnClick>,
}

fn child_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(id.clone().into(), name.into())
}

/// Il clic di un controllo interno non deve arrivare alla riga.
fn isolated(el: impl IntoElement) -> Div {
    div().flex_none().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(el)
}

impl ObjectRow {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            series: 0,
            state: RowState::default(),
            command: None,
            slot: None,
            note: None,
            exact: None,
            value: None,
            message: None,
            fix: None,
            slider: None,
            menu: Vec::new(),
            action: None,
            on_toggle: None,
            on_select: None,
            on_dismiss: None,
        }
    }

    /// Colore della pastiglia: indice nella palette `series` dell'app.
    pub fn series(mut self, i: usize) -> Self {
        self.series = i;
        self
    }

    /// Stato completo in un colpo (di norma calcolato dall'app); i setter sotto ne cambiano un campo.
    pub fn state(mut self, s: RowState) -> Self {
        self.state = s;
        self
    }

    pub fn hidden(mut self, h: bool) -> Self {
        self.state.hidden = h;
        self
    }

    pub fn selected(mut self, s: bool) -> Self {
        self.state.selected = s;
        self
    }

    /// Il pulsante «⋯» sempre visibile, non solo al passaggio e sulla riga selezionata (default `false`).
    pub fn actions_always(mut self, a: bool) -> Self {
        self.state.actions_always = a;
        self
    }

    /// Riga costruita da altre righe: barra del colore a sinistra e fondo `raised`.
    pub fn dependent(mut self, d: bool) -> Self {
        self.state.dependent = d;
        self
    }

    /// Errore: il messaggio sta in `message`, al posto del menu c'è «annulla» (`on_dismiss`).
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.state.status = RowStatus::Error;
        self.message = Some(message.into());
        self
    }

    /// Non definita (si legge ma non ha valore): contorno tratteggiato; `message` spiega perché.
    pub fn undefined(mut self, message: impl Into<SharedString>) -> Self {
        self.state.status = RowStatus::Undefined;
        self.message = Some(message.into());
        self
    }

    /// Riga compatta di sola lettura (per un `ObjectGroup`): una riga sola, senza menu né slider.
    pub fn read_only(mut self) -> Self {
        self.state.read_only = true;
        self
    }

    /// Comando che ha prodotto l'oggetto, in un chip mono sopra lo slot.
    pub fn command(mut self, c: impl Into<SharedString>) -> Self {
        self.command = Some(c.into());
        self
    }

    /// **Slot** del testo modificabile: qualunque elemento dell'app (oggi un `Field`, domani un campo matematico).
    pub fn content(mut self, el: impl IntoElement) -> Self {
        self.slot = Some(el.into_any_element());
        self
    }

    /// Nota sotto lo slot (es. «derivabile su ℝ»).
    pub fn note(mut self, n: impl Into<SharedString>) -> Self {
        self.note = Some(n.into());
        self
    }

    /// Spunta verde con un'etichetta (es. «esatto»).
    pub fn exact(mut self, label: impl Into<SharedString>) -> Self {
        self.exact = Some(label.into());
        self
    }

    /// Valore in mono (es. «≈ 1,23»).
    pub fn value(mut self, v: impl Into<SharedString>) -> Self {
        self.value = Some(v.into());
        self
    }

    /// Azione di correzione sotto un errore (es. «Correggi in sin(x²)»).
    pub fn fix(mut self, label: impl Into<SharedString>, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.fix = Some((label.into(), Box::new(f)));
        self
    }

    /// Slider in riga: estremi come testo, slider (di norma un `ControlledSlider`) e un'azione opzionale (anima).
    pub fn slider(mut self, min: impl Into<SharedString>, max: impl Into<SharedString>, slider: impl IntoElement, action: Option<IconButton>) -> Self {
        self.slider = Some((min.into(), max.into(), slider.into_any_element(), action));
        self
    }

    /// Voci del menu «⋯» (colore, tratteggio, togli…): le decide l'app.
    pub fn menu(mut self, entries: Vec<MenuEntry>) -> Self {
        self.menu = entries;
        self
    }

    /// Azione a destra di una riga di sola lettura (es. un'icona informativa).
    pub fn action(mut self, a: IconButton) -> Self {
        self.action = Some(a);
        self
    }

    /// Clic sulla pastiglia: l'app inverte `hidden` (vedi `RowState::hidden_after_toggle`).
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }

    pub fn on_select(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Box::new(f));
        self
    }

    /// «Annulla» di una riga in errore.
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(f));
        self
    }
}

fn marker(row: &mut ObjectRow, p: &Palette, s: &crate::Shape, hint: SharedString, window: &mut Window, cx: &mut App) -> AnyElement {
    let s = *s;
    let m = row.state.marker();
    let color = p.series(row.series);
    let shape = match m {
        RowMarker::Filled => div().size(s.icon_xs).rounded_full().bg(color).into_any_element(),
        RowMarker::Hollow => div().size(s.icon_xs).rounded_full().border(s.stroke).border_color(color).into_any_element(),
        RowMarker::Dashed => div().size(s.icon_xs).rounded_full().border(s.stroke).border_dashed().border_color(p.fg3).into_any_element(),
        RowMarker::Alert => icon(IconName::TriangleAlert).color(p.err).into_any_element(),
    };
    let on_toggle = row.on_toggle.take().filter(|_| row.state.toggles());
    let id = child_id(&row.id, "visibility");
    let frame = |d: Div| d.flex().flex_none().items_center().justify_center().size(s.control_h_xs);
    match on_toggle {
        Some(f) => Control::new(id, hint.clone(), Role::Toggle)
            .selected(!row.state.hidden)
            .activate(Some(f))
            .build(s.tile_radius[0], window, cx, |_, d| {
                d.flex().flex_none().items_center().justify_center().size(s.control_h_xs).tooltip(crate::tooltip(hint, None)).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(shape)
            })
            .into_any_element(),
        None => frame(div()).id(id).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(shape).into_any_element(),
    }
}

impl RenderOnce for ObjectRow {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, ty) = (*k.palette(), k.theme.shape, k.theme.type_scale);
        let l = Labels::get(cx).object_list.clone();
        let st = self.state;
        let label = row_label(&self);
        let color = p.series(self.series);
        let group: SharedString = format!("{}-row", self.id).into();
        let hint = if st.hidden { l.show.clone() } else { l.hide.clone() };

        if st.read_only {
            return read_only(self, &p, &s, &ty, k.theme.fonts.mono, &sp, window, cx).into_any_element();
        }

        let status_tone = match st.status {
            RowStatus::Error => p.err,
            RowStatus::Undefined => p.warn,
            RowStatus::Normal => p.fg3,
        };
        let mono = k.theme.fonts.mono;
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(sp.s1)
            .pt(s.hairline)
            .when_some(self.command.take(), |d, c| {
                d.child(
                    div()
                        .self_start()
                        .px(sp.s1_5)
                        .rounded(s.tile_radius[0])
                        .border_1()
                        .border_color(p.line)
                        .bg(if st.dependent { p.surface } else { p.raised })
                        .font_family(mono)
                        .type_style(ty.small, Some(ty.eyebrow.size))
                        .text_color(p.fg2)
                        .child(c),
                )
            })
            .children(self.slot.take())
            .when_some(self.note.take(), |d, n| d.child(div().type_style(ty.small, None).text_color(p.fg3).child(n)))
            .when(self.exact.is_some() || self.value.is_some(), |d| {
                let undefined = st.status == RowStatus::Undefined;
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(sp.s2)
                        .when_some(self.exact.take(), |d, e| {
                            d.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(sp.s1)
                                    .type_style(ty.small, Some(ty.eyebrow.size))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.ok)
                                    .child(icon(IconName::Check).size(s.icon_xs).color(p.ok))
                                    .child(e),
                            )
                        })
                        .when_some(self.value.take(), |d, v| {
                            d.child(
                                div()
                                    .font_family(mono)
                                    .type_style(ty.small, undefined.then_some(ty.body.size))
                                    .text_color(if undefined { p.fg3 } else { p.fg2 })
                                    .child(v),
                            )
                        }),
                )
            })
            .when_some(self.message.take(), |d, m| d.child(div().type_style(ty.small, Some(ty.eyebrow.size)).text_color(status_tone).child(m)))
            .when_some(self.fix.take(), |d, (label, f)| {
                let fix_label = label.clone();
                d.child(Control::new(child_id(&self.id, "fix"), label, Role::Button).activate(Some(f)).build(s.tile_radius[0], window, cx, move |lv, d| {
                    d.self_start()
                        .flex()
                        .items_center()
                        .gap(sp.s1_5)
                        .h(s.control_h_xs)
                        .px(sp.s2)
                        .rounded(s.tile_radius[0])
                        .bg(mix(p.soft_of(p.err, p.surface), p.hover, lv.hover))
                        .type_style(ty.small, None)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.fg)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(icon(IconName::Sparkles).size(s.icon_xs).color(p.err))
                        .child(fix_label)
                }))
            })
            .when_some(self.slider.take(), |d, (min, max, slider, anim)| {
                let lim = |t: SharedString| div().min_w(sp.s3_5).flex().justify_center().font_family(mono).type_style(ty.small, Some(ty.eyebrow.size)).text_color(p.fg3).child(t);
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(sp.s2)
                        .h(s.control_h_xs)
                        .child(lim(min))
                        .child(div().flex_1().min_w_0().child(slider))
                        .child(lim(max))
                        .children(anim.map(isolated)),
                )
            });

        let trailing = if st.status == RowStatus::Error {
            self.on_dismiss.take().map(|f| IconButton::new(child_id(&self.id, "dismiss"), IconName::X, l.dismiss.clone()).on_click(move |e, w, cx| f(e, w, cx)).into_any_element()) // componente: IconButton
        } else if !self.menu.is_empty() {
            let trigger = div()
                .id(child_id(&self.id, "more"))
                .flex()
                .items_center()
                .justify_center()
                .size(s.control_h_xs)
                .rounded(s.r_sm)
                .tooltip(crate::tooltip(l.more.clone(), None))
                .child(icon(IconName::Ellipsis).color(p.fg2));
            Some(menu_dropdown(trigger, l.more.clone(), Anchor::TopRight, menu_from_entries(std::mem::take(&mut self.menu))).into_any_element())
        } else {
            None
        };
        let visible = st.actions_visible(false);
        let g = group.clone();

        let edge = match st.edge() {
            RowEdge::None => None,
            RowEdge::Series => Some(color),
            RowEdge::Err => Some(p.err),
            RowEdge::Warn => Some(p.warn),
        };
        let (border, dashed) = match st.outline() {
            RowOutline::Line => (p.line, false),
            RowOutline::Accent => (p.accent, false),
            RowOutline::Err => (mix(p.line, p.err, 0.45), false),
            RowOutline::UndefinedDashed => (mix(p.line_strong, p.warn, 0.45), true),
        };
        let bg = match st.status {
            RowStatus::Error => mix(p.surface, p.err, 0.07),
            _ if st.dependent => p.raised,
            _ => p.surface,
        };
        let ring = BoxShadow { color: p.accent.opacity(0.28), offset: point(Pixels::ZERO, Pixels::ZERO), blur_radius: Pixels::ZERO, spread_radius: s.bar, inset: false };
        let no_hover = crate::components::hover_off(window);
        let kids = [
            edge.map(|c| div().absolute().left_0().top_0().bottom_0().w(s.bar).bg(c).into_any_element()),
            Some(marker(&mut self, &p, &s, hint, window, cx)),
            Some(body.into_any_element()),
            trailing.map(|t| isolated(t).mt(-s.stroke).when(!visible, |d| d.opacity(0.)).group_hover(g, |s| if !no_hover { s.opacity(1.) } else { s }).into_any_element()),
        ]
        .into_iter()
        .flatten();
        let surface = RowLook { bg, border, dashed, ring: st.selected.then_some(ring), radius: s.r_md };
        match self.on_select.take() {
            Some(f) => Control::new(self.id.clone(), label, Role::ListItem).roving().selected(st.selected).activate(Some(f)).build(s.r_md, window, cx, move |_, d| main_frame(d.group(group), &k, surface).children(kids)).into_any_element(),
            None => main_frame(div().id(self.id.clone()).group(group), &k, surface).children(kids).into_any_element(),
        }
    }
}

struct RowLook {
    bg: Hsla,
    border: Hsla,
    dashed: bool,
    ring: Option<BoxShadow>,
    radius: Pixels,
}

/// Nome accessibile della riga: comando, nota o, in mancanza, l'id.
fn row_label(r: &ObjectRow) -> SharedString {
    r.command.clone().or_else(|| r.note.clone()).unwrap_or_else(|| format!("{}", r.id).into())
}

fn main_frame<E: Styled + ParentElement + InteractiveElement + FluentBuilder>(d: E, k: &Kosmos, look: RowLook) -> E {
    let (sp, s) = (k.theme.space, k.theme.shape);
    d.relative()
        .overflow_hidden()
        .flex()
        .items_start()
        .gap(sp.s2)
        .min_h(s.row_h)
        .py(sp.s2)
        .pr(sp.s2)
        .pl(sp.s2_5)
        .rounded(look.radius)
        .bg(look.bg)
        .border_1()
        .border_color(look.border)
        .when(look.dashed, |d| d.border_dashed())
        .when_some(look.ring, |d, r| d.shadow(vec![r]))
}

/// Riga compatta (32 px) dei gruppi di sola lettura: pastiglia piccola, slot, nota, valore, azione a destra.
#[allow(clippy::too_many_arguments)]
fn read_only(mut r: ObjectRow, p: &Palette, s: &crate::Shape, ty: &crate::TypeScale, mono: &'static str, sp: &crate::Space, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let color = p.series(r.series);
    let (p, s, ty, sp) = (*p, *s, *ty, *sp);
    let kids = [
        Some(div().size(sp.s2_5).flex_none().rounded_full().bg(color).into_any_element()),
        r.slot.take(),
        r.note.take().map(|n| div().min_w_0().overflow_hidden().text_ellipsis().type_style(ty.small, None).text_color(p.fg3).child(crate::inspect::text(n)).into_any_element()),
        r.value.take().map(|v| div().font_family(mono).type_style(ty.small, Some(ty.eyebrow.size)).text_color(p.fg2).child(v).into_any_element()),
        r.action.take().map(|a| isolated(a).ml_auto().into_any_element()),
    ]
    .into_iter()
    .flatten();
    match r.on_select.take() {
        Some(f) => Control::new(r.id.clone(), row_label(&r), Role::ListItem).roving().activate(Some(f)).build(s.r_sm, window, cx, move |_, d| compact_frame(d, &p, &s, &sp).children(kids)).into_any_element(),
        None => compact_frame(div().id(r.id.clone()), &p, &s, &sp).children(kids).into_any_element(),
    }
}

fn compact_frame<E: Styled + FluentBuilder>(d: E, p: &Palette, s: &crate::Shape, sp: &crate::Space) -> E {
    d.flex()
        .items_center()
        .gap(sp.s2)
        .h(s.control_h_sm)
        .pl(sp.s2_5)
        .pr(sp.s1_5)
        .rounded(s.r_sm)
        .bg(mix(p.bg, p.raised, 0.25))
        .border_1()
        .border_dashed()
        .border_color(p.line_strong)
        .whitespace_nowrap()
}
