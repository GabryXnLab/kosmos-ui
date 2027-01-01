//! Scheda di notifica di vetro per blocco e tendina: distintivo, app, ora, titolo e testo di seguito, azioni.
//! Senza stato: l'elenco è dell'app. La variante nascosta non porta titolo, testo né azioni nel disegno, e quindi
//! nemmeno nell'ispettore o nell'accessibilità.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::GlassSurface;
use crate::components::interact::Control;
use crate::components::{IconName, IconSource, OnClick, TypeStyled, icon};
use crate::inspect::{Inspect, Probe, Role};
use crate::tokens::glass::Glass;
use crate::tokens::notif_card::{
    ACTION_GAP, ACTION_SIDE, ACTION_TOP, BADGE, BADGE_GLYPH, BODY_GAP, GAP, PILL_PAD, PROGRESS_H, PROGRESS_TOP, STACK_PEEK, notif_metrics,
};
use crate::touch::layer::settle;
use crate::touch::{AxisDrag, DragLayer, MIN_TARGET, drag_frame, drag_state};
use crate::tokens::WidthClass;
use crate::{IconButton, Kosmos, Labels};

/// Righe di titolo e testo se l'app non ne chiede altre.
const LINES: usize = 3;

type OnDismiss = Box<dyn Fn(&mut Window, &mut App)>;

struct GroupState {
    more: usize,
    expanded: bool,
    on_toggle: OnClick,
}

/// Scheda di notifica in vetro, da mettere su un [`Backdrop`](super::Wallpaper).
///
/// Con [`on_dismiss`](Self::on_dismiss) si scarta trascinandola di lato. Da tastiera o con un lettore di schermo compare
/// il pulsante che fa lo stesso; al tocco non si vede.
#[derive(IntoElement)]
pub struct NotificationCard {
    id: ElementId,
    icon: Option<IconSource>,
    series: usize,
    app: SharedString,
    time: SharedString,
    countdown: Option<SharedString>,
    title: SharedString,
    body: SharedString,
    lines: usize,
    progress: Option<f32>,
    actions: Vec<(SharedString, OnClick)>,
    group: Option<GroupState>,
    hidden: Option<SharedString>,
    on_open: Option<OnClick>,
    on_dismiss: Option<OnDismiss>,
}

impl NotificationCard {
    pub fn new(id: impl Into<ElementId>, app: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            series: 0,
            app: app.into(),
            time: SharedString::default(),
            countdown: None,
            title: SharedString::default(),
            body: SharedString::default(),
            lines: LINES,
            progress: None,
            actions: Vec::new(),
            group: None,
            hidden: None,
            on_open: None,
            on_dismiss: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Colore del glifo: `Palette::series(i)`.
    pub fn series(mut self, i: usize) -> Self {
        self.series = i;
        self
    }

    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = time.into();
        self
    }

    /// Conto alla rovescia in cifre tabulari grandi in alto a destra (timer, attività in corso).
    pub fn countdown(mut self, value: impl Into<SharedString>) -> Self {
        self.countdown = Some(value.into());
        self
    }

    /// Barra di avanzamento compatta (0..=1) sotto il testo, lontana dagli angoli curvi.
    pub fn progress(mut self, value: Option<f32>) -> Self {
        self.progress = value.map(|v| v.clamp(0., 1.));
        self
    }

    /// In grassetto, davanti al testo.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = body.into();
        self
    }

    /// Righe oltre cui titolo e testo si troncano coi puntini.
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    pub fn action(mut self, label: impl Into<SharedString>, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.actions.push((label.into(), Box::new(f)));
        self
    }

    /// Gruppo di notifiche: mostra un contorno arrotondato concentrico di scheda sottostante quando compresso e un
    /// pulsante compatto in vetro allineato al testo per espandere o comprimere.
    pub fn group(mut self, more: usize, expanded: bool, on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.group = Some(GroupState { more, expanded, on_toggle: Box::new(on_toggle) });
        self
    }

    /// Contenuto nascosto (schermo bloccato): `placeholder`, dato dall'app, prende il posto di titolo e testo; azioni,
    /// avanzamento, conto alla rovescia e gruppo vengono rimossi.
    pub fn hidden(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.hidden = Some(placeholder.into());
        self
    }

    /// Tocco sulla scheda, fuori dalle azioni.
    pub fn on_open(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Box::new(f));
        self
    }

    /// Scartata: chi lo riceve toglie la scheda dall'elenco.
    pub fn on_dismiss(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(f));
        self
    }
}

fn child(parent: &ElementId, name: impl Into<SharedString>) -> ElementId {
    ElementId::NamedChild(parent.clone().into(), name.into())
}

impl RenderOnce for NotificationCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let sp = k.theme.space;
        let radius = k.theme.shape.control_radius();
        let m = notif_metrics(WidthClass::of_window(window));

        // Da qui in poi la scheda nascosta non espone titolo, testo, azioni, avanzamento, conto alla rovescia né gruppo.
        let (title, body, actions, progress, countdown, group) = match self.hidden {
            Some(placeholder) => (SharedString::default(), placeholder, Vec::new(), None, None, None),
            None => (self.title, self.body, self.actions, self.progress, self.countdown, self.group),
        };
        let separator = if title.is_empty() || body.is_empty() { "" } else { " · " };
        let message: SharedString = format!("{title}{separator}{body}").into();
        let right_text = countdown.as_ref().unwrap_or(&self.time);
        let summary: SharedString = [&self.app, right_text, &message].into_iter().filter(|s| !s.is_empty()).map(|s| s.as_ref()).collect::<Vec<_>>().join(", ").into();

        let badge = self.icon.map(|name| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(BADGE)
                .rounded(BADGE / 2.)
                .bg(p.raised)
                .child(icon(name).size(BADGE_GLYPH).color(p.series(self.series)))
        });
        let indent = if badge.is_some() { BADGE + GAP } else { Pixels::ZERO };

        let trailing = match countdown {
            Some(digits) => div()
                .flex_none()
                .tabular()
                .type_style(m.countdown, None)
                .text_color(p.fg)
                .child(crate::inspect::text(digits))
                .into_any_element(),
            None => div()
                .flex_none()
                .tabular()
                .text_color(p.fg3)
                .child(crate::inspect::text(self.time))
                .into_any_element(),
        };
        let top = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(ACTION_GAP)
            .type_style(m.cap, None)
            .child(div().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).text_color(p.fg2).child(crate::inspect::text(self.app)))
            .child(trailing);
        let bold = HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() };
        let styled = StyledText::new(message.clone()).with_highlights((!title.is_empty()).then(|| (0..title.len(), bold)));
        let text = div()
            .type_style(m.text, None)
            .text_color(p.fg)
            .text_ellipsis()
            .line_clamp(self.lines)
            .child(crate::inspect::styled(message, styled));
        let bar = progress.map(|value| {
            let tone = p.series(self.series);
            div()
                .w_full()
                .pt(PROGRESS_TOP)
                .child(
                    div()
                        .w_full()
                        .h(PROGRESS_H)
                        .rounded(PROGRESS_H / 2.)
                        .bg(p.line_strong)
                        .overflow_hidden()
                        .child(div().h_full().w(relative(value)).rounded(PROGRESS_H / 2.).bg(tone)),
                )
        });
        let main = div()
            .flex()
            .items_start()
            .gap(GAP)
            .w_full()
            .min_w_0()
            .children(badge)
            .child(div().flex().flex_col().flex_1().min_w_0().gap(BODY_GAP).child(top).child(text).children(bar));

        let main_id = child(&self.id, "main");
        let main = match self.on_open {
            Some(f) => Control::new(main_id, summary, Role::Card)
                .activate(Some(f))
                .build(radius.min(MIN_TARGET / 2.), window, cx, move |_, d| d.flex().w_full().min_w_0().min_h(MIN_TARGET).items_start().justify_start().child(main))
                .into_any_element(),
            None => div().w_full().min_w_0().probe(|| Probe::new(Role::Card).id(&main_id).text(summary)).child(main).into_any_element(),
        };

        let mut action_els: Vec<AnyElement> = actions
            .into_iter()
            .enumerate()
            .map(|(i, (label, f))| {
                let id = child(&self.id, format!("action-{i}"));
                Control::new(id, label.clone(), Role::Button)
                    .activate(Some(f))
                    .build(radius, window, cx, move |_, d| {
                        d.flex()
                            .items_center()
                            .justify_center()
                            .min_w(MIN_TARGET)
                            .min_h(MIN_TARGET)
                            .px(ACTION_SIDE)
                            .rounded(radius)
                            .child(
                                div()
                                    .py(PILL_PAD.0)
                                    .px(PILL_PAD.1)
                                    .rounded(radius)
                                    .bg(p.raised)
                                    .border_1()
                                    .border_color(p.line_strong)
                                    .type_style(m.action, None)
                                    .text_color(p.fg)
                                    .child(label),
                            )
                    })
                    .into_any_element()
            })
            .collect();
        let show_stack = group.as_ref().is_some_and(|g| g.more > 0 && !g.expanded);
        if let Some(g) = group.filter(|g| g.more > 0) {
            let nl = &Labels::get(cx).notification;
            let label: SharedString = if g.expanded {
                nl.collapse.clone()
            } else {
                nl.more.replace("{n}", &g.more.to_string()).into()
            };
            let id = child(&self.id, "group-toggle");
            action_els.push(
                Control::new(id, label.clone(), Role::Button)
                    .activate(Some(g.on_toggle))
                    .build(radius, window, cx, move |_, d| {
                        d.flex()
                            .items_center()
                            .justify_center()
                            .min_w(MIN_TARGET)
                            .min_h(MIN_TARGET)
                            .px(ACTION_SIDE)
                            .rounded(radius)
                            .child(
                                div()
                                    .py(PILL_PAD.0)
                                    .px(PILL_PAD.1)
                                    .rounded(radius)
                                    .bg(p.surface)
                                    .border_1()
                                    .border_color(p.line_strong)
                                    .type_style(m.action, None)
                                    .text_color(p.fg2)
                                    .child(label),
                            )
                    })
                    .into_any_element(),
            );
        }
        let actions = (!action_els.is_empty()).then(|| div().flex().flex_wrap().gap(ACTION_GAP).pl(indent).pt(ACTION_TOP).children(action_els));

        let surface = GlassSurface::new(child(&self.id, "glass"))
            .kind(Glass::Card)
            .flex()
            .flex_col()
            .w_full()
            .py(m.pad.0)
            .px(m.pad.1)
            .child(main)
            .children(actions);

        // Scheda sottostante reale dietro `surface` così gli angoli restano arrotondati come le altre schede.
        let card = if show_stack {
            let back = div()
                .absolute()
                .top(STACK_PEEK)
                .bottom_0()
                .left(sp.s3)
                .right(sp.s3)
                .rounded(radius)
                .bg(p.raised)
                .border_1()
                .border_color(p.line_strong);
            div().relative().w_full().pb(STACK_PEEK).child(back).child(surface)
        } else {
            div().w_full().child(surface)
        };

        let Some(dismiss) = self.on_dismiss else { return div().id(self.id).w_full().child(card).into_any_element() };
        let dismiss = std::rc::Rc::new(dismiss);

        // Arresti: scartata a sinistra, a posto, scartata a destra.
        let (now, settle) = (cx.background_executor().now(), settle(cx));
        let state = drag_state(&self.id, window, cx, || AxisDrag::new(1).one_step());
        let width = f32::from(state.read(cx).size().width);
        state.update(cx, |s, _| s.drag.layout(&[-width, 0., width], width, settle, now));
        let position = drag_frame(&state, window, cx);
        let button = (window.last_input_was_keyboard() || window.is_a11y_active()).then(|| {
            let (dismiss, label) = (dismiss.clone(), Labels::get(cx).notification.dismiss.clone());
            let x = IconButton::new(child(&self.id, "dismiss"), IconName::X, label).side(Some(MIN_TARGET)).on_click(move |_, w, cx| dismiss(w, cx)); // componente: IconButton
            div().absolute().top_0().right_0().child(x)
        });
        let layer = DragLayer::new(&state, Axis::Horizontal)
            .can_start(move |_, _| width > 0.)
            .on_release(move |stop, w, cx| {
                if stop != 1 {
                    dismiss(w, cx)
                }
            });
        div().id(self.id).relative().left(px(position)).w_full().child(card).children(button).child(layer).into_any_element()
    }
}
