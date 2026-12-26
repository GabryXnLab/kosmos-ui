//! Notifica da tocco: icona, app, titolo, testo, ora, avanzamento facoltativo, azioni e gruppo espandibile.
//! Senza stato (`RenderOnce`): lo stato (espansione, elenco) lo possiede l'app.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::MIN_TARGET;
use crate::components::interact::Control;
use crate::components::{IconName, IconSource, IconTile, OnClick, ProgressBar, TileSize, Tone, TypeStyled, icon, mix};
use crate::inspect::{Inspect, Probe, Role};
use crate::labels::fill;
use crate::{Elevation, Kosmos, Labels, Shape};

/// Azione secondaria (o primaria) in fondo a una [`Notification`].
pub struct NotificationAction {
    label: SharedString,
    icon: Option<IconSource>,
    primary: bool,
    on_click: OnClick,
}

impl NotificationAction {
    pub fn new(label: impl Into<SharedString>, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self { label: label.into(), icon: None, primary: false, on_click: Box::new(on_click) }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Azione in evidenza (piena `primary`): al più una per notifica.
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
}

/// Scheda di notifica per pannelli e tendine da tocco.
/// Tutti i bersagli interattivi (corpo se cliccabile, ignora, espandi gruppo, azioni) sono separati e alti almeno [`MIN_TARGET`].
#[derive(IntoElement)]
pub struct Notification {
    id: ElementId,
    icon: Option<IconSource>,
    tone: Tone,
    series: Option<usize>,
    app: Option<SharedString>,
    title: SharedString,
    body: Option<SharedString>,
    time: Option<SharedString>,
    progress: Option<Option<f32>>,
    actions: Vec<NotificationAction>,
    group: Option<(usize, bool)>,
    on_toggle: Option<OnClick>,
    on_dismiss: Option<OnClick>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl Notification {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            tone: Tone::Accent,
            series: None,
            app: None,
            title: title.into(),
            body: None,
            time: None,
            progress: None,
            actions: Vec::new(),
            group: None,
            on_toggle: None,
            on_dismiss: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Tono dell'icona (senza [`Self::series`]) e dell'eventuale barra di avanzamento.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Tinta `Palette::series(i)` per il riquadro icona (prevale sul tono).
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    pub fn app(mut self, app: impl Into<SharedString>) -> Self {
        self.app = Some(app.into());
        self
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// Avanzamento in `0..=1`; `None` mostra la traccia vuota (valore ignoto, mai uno zero finto).
    pub fn progress(mut self, fraction: Option<f32>) -> Self {
        self.progress = Some(fraction);
        self
    }

    pub fn action(mut self, action: NotificationAction) -> Self {
        self.actions.push(action);
        self
    }

    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Stato raggruppato: `more` notifiche aggiuntive e se il gruppo è espanso (deciso dall'app).
    pub fn group(mut self, more: usize, expanded: bool) -> Self {
        self.group = (more > 0).then_some((more, expanded));
        self
    }

    /// Callback del pulsante espandi/comprimi del gruppo.
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }

    /// Callback del pulsante di chiusura (sempre visibile, mai solo al passaggio).
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(f));
        self
    }

    /// Callback del tocco sul corpo della notifica.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl Styled for Notification {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn child_id(parent: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(parent.clone().into(), name.into())
}

fn action_id(parent: &ElementId, index: usize) -> ElementId {
    ElementId::NamedInteger(format!("{parent}-act").into(), index as u64)
}

fn accessible_summary(app: Option<&SharedString>, title: &SharedString, time: Option<&SharedString>, body: Option<&SharedString>) -> SharedString {
    let mut parts: Vec<&str> = Vec::new();
    if let Some(a) = app.filter(|s| !s.is_empty()) {
        parts.push(a.as_ref());
    }
    if !title.is_empty() {
        parts.push(title.as_ref());
    }
    if let Some(t) = time.filter(|s| !s.is_empty()) {
        parts.push(t.as_ref());
    }
    if let Some(b) = body.filter(|s| !s.is_empty()) {
        parts.push(b.as_ref());
    }
    parts.join(", ").into()
}

impl RenderOnce for Notification {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let l = Labels::get(cx).notification.clone();
        let rad = s.r_xl;
        let ctrl_rad = s.control_radius();
        let inner_rad = s.r_lg;

        let summary = accessible_summary(self.app.as_ref(), &self.title, self.time.as_ref(), self.body.as_ref());
        let has_meta = self.app.is_some() || self.time.is_some();

        let leading = self.icon.map(|ic| {
            let tile = IconTile::new(ic).size(TileSize::Md);
            match self.series {
                Some(i) => tile.series(i),
                None => tile.tone(self.tone),
            }
        });

        let ts = k.theme.type_scale;
        let text_col = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(sp.s0_5)
            .when(has_meta, |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(sp.s2)
                        .min_w_0()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .type_style(ts.caption, None)
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.fg2)
                                .children(self.app.clone().map(crate::inspect::text)),
                        )
                        .children(self.time.clone().map(|t| {
                            div()
                                .flex_none()
                                .type_style(ts.caption, None)
                                .tabular()
                                .text_color(p.fg3)
                                .child(t)
                        })),
                )
            })
            .child(
                div()
                    .type_style(ts.body, None)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.fg)
                    .child(self.title.clone()),
            )
            .when_some(self.body.clone(), |d, b| {
                d.child(div().type_style(ts.small, None).text_color(p.fg2).child(b))
            })
            .when_some(self.progress, |d, frac| {
                d.child(div().w_full().pt(sp.s2).child(ProgressBar::new(frac).tone(self.tone)))
            });

        let main_content = div()
            .flex()
            .items_start()
            .gap(sp.s3)
            .w_full()
            .min_w_0()
            .children(leading.map(|tile| div().flex_none().pt(sp.s0_5).child(tile)))
            .child(text_col);

        let body_id = child_id(&self.id, "body");
        let main_el = match self.on_click {
            Some(f) => Control::new(body_id, summary, Role::Card)
                .ring_inside(Pixels::ZERO)
                .activate(Some(f))
                .build(inner_rad, window, cx, move |lv, d| {
                    d.flex_1()
                        .min_w_0()
                        .min_h(MIN_TARGET)
                        .items_start()
                        .justify_start()
                        .px(sp.s3)
                        .py(sp.s3)
                        .rounded(inner_rad)
                        .bg(mix(transparent_black(), p.hover, lv.hover))
                        .child(main_content)
                })
                .into_any_element(),
            None => div()
                .flex_1()
                .min_w_0()
                .min_h(MIN_TARGET)
                .px(sp.s3)
                .py(sp.s3)
                .probe(|| Probe::new(Role::Card).id(&body_id).text(summary))
                .child(main_content)
                .into_any_element(),
        };

        let dismiss_el = self.on_dismiss.map(|f| {
            let dismiss_id = child_id(&self.id, "dismiss");
            Control::new(dismiss_id, l.dismiss.clone(), Role::Button)
                .ring_inside(Pixels::ZERO)
                .activate(Some(f))
                .build(ctrl_rad, window, cx, move |lv, d| {
                    d.flex_none()
                        .size(MIN_TARGET)
                        .rounded(ctrl_rad)
                        .bg(mix(transparent_black(), p.hover, lv.hover))
                        .child(icon(IconName::X).size(s.icon).color(p.fg2))
                })
        });

        let header = div()
            .flex()
            .items_start()
            .w_full()
            .min_w_0()
            .child(main_el)
            .when_some(dismiss_el, |d, x| d.child(div().flex_none().pr(sp.s1).pt(sp.s1).child(x)));

        let group_el = self.group.map(|(more, expanded)| {
            let toggle_id = child_id(&self.id, "toggle");
            let text: SharedString = fill(&l.more, "n", more).into();
            let a11y: SharedString = if expanded {
                format!("{}, {text}", l.collapse).into()
            } else {
                format!("{}, {text}", l.expand).into()
            };
            let chevron = if expanded { IconName::ChevronUp } else { IconName::ChevronDown };
            let bg = if expanded { p.soft_of(p.accent, p.surface) } else { p.raised };
            let hover_bg = if expanded { p.hover_of(bg, p.accent) } else { p.hover };
            let fg = if expanded { p.accent } else { p.fg2 };
            let border = if expanded { p.accent } else if k.high_contrast { p.line_strong } else { p.line };
            let small_style = k.theme.type_scale.small;
            Control::new(toggle_id, a11y, Role::Button)
                .selected(expanded)
                .activate(self.on_toggle)
                .build(ctrl_rad, window, cx, move |lv, d| {
                    d.flex_initial()
                        .min_w_0()
                        .gap(sp.s1_5)
                        .min_h(MIN_TARGET)
                        .px(sp.s3_5)
                        .py(sp.s1_5)
                        .rounded(ctrl_rad)
                        .border_1()
                        .border_color(border)
                        .bg(mix(bg, hover_bg, lv.hover))
                        .type_style(small_style, None)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .child(div().min_w_0().child(text))
                        .child(icon(chevron).size(s.icon_sm).color(fg))
                })
        });

        let has_footer = !self.actions.is_empty() || group_el.is_some();
        let footer = has_footer.then(|| {
            let small_style = k.theme.type_scale.small;
            let acts: Vec<_> = self
                .actions
                .into_iter()
                .enumerate()
                .map(|(i, act)| {
                    let id = action_id(&self.id, i);
                    let (base_bg, hover_bg, fg, border) = if act.primary {
                        (p.primary, p.hover_of(p.primary, p.surface), p.on_primary, transparent_black())
                    } else {
                        (p.raised, p.hover_of(p.raised, p.fg), p.fg, if k.high_contrast { p.line_strong } else { p.line })
                    };
                    Control::new(id, act.label.clone(), Role::Button)
                        .activate(Some(act.on_click))
                        .build(ctrl_rad, window, cx, move |lv, d| {
                            // Un'etichetta più larga della scheda (testo al 200%) va a capo dentro il pulsante.
                            d.flex_initial()
                                .min_w_0()
                                .gap(sp.s2)
                                .min_h(MIN_TARGET)
                                .px(sp.s4)
                                .py(sp.s1_5)
                                .rounded(ctrl_rad)
                                .border_1()
                                .border_color(border)
                                .bg(mix(base_bg, hover_bg, lv.hover))
                                .type_style(small_style, None)
                                .font_weight(k.theme.controls.strong_weight)
                                .text_color(fg)
                                .when_some(act.icon, |d, ic| d.child(icon(ic).size(s.icon_sm).color(fg)))
                                .child(div().min_w_0().child(act.label))
                        })
                })
                .collect();
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(sp.s2)
                .px(sp.s3)
                .pb(sp.s3)
                .child(div().flex().flex_wrap().items_center().min_w_0().gap(sp.s2).children(acts))
                .children(group_el)
        });

        let stacked_peek = matches!(self.group, Some((_, false)));
        let mut card = div()
            .id(self.id)
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .rounded(rad)
            .border_1()
            .border_color(if k.high_contrast { p.line_strong } else { p.line })
            .when(p.has_surface_gradient(), |d| {
                d.bg(linear_gradient(180., linear_color_stop(p.gradient_top, 0.), linear_color_stop(p.gradient_bottom, 1.)))
            })
            .when(!p.has_surface_gradient(), |d| d.bg(p.surface))
            .shadow(p.shadow(Elevation::Card, s.card_shadow))
            .when(p.top_highlight.a > 0., |d| {
                d.child(div().absolute().top_0().left(rad).right(rad).h(s.hairline).bg(p.top_highlight))
            })
            .child(header)
            .children(footer);

        if !stacked_peek {
            card.style().refine(&self.style);
            return card.into_any_element();
        }

        let mut wrapper = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .child(card)
            .child(
                div()
                    .mx(sp.s3)
                    .h(sp.s1_5)
                    .rounded_bl(Shape::inner(rad, sp.s1))
                    .rounded_br(Shape::inner(rad, sp.s1))
                    .border_l_1()
                    .border_r_1()
                    .border_b_1()
                    .border_color(if k.high_contrast { p.line_strong } else { p.line })
                    .bg(p.bg),
            );
        wrapper.style().refine(&self.style);
        wrapper.into_any_element()
    }
}
