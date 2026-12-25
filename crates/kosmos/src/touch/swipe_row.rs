use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layer::settle;
use super::{AxisDrag, DragLayer, DragState, MIN_TARGET, drag_frame, drag_state};
use crate::components::interact::Control;
use crate::components::{IconSource, icon, mix};
use crate::inspect::Role;
use crate::{IconButton, IconName, Kosmos, Labels, TypeStyled};

type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// Azione scoperta trascinando una [`SwipeRow`]: icona con il suo nome sotto.
pub struct SwipeAction {
    label: SharedString,
    icon: IconSource,
    danger: bool,
    on_click: Option<OnAction>,
}

impl SwipeAction {
    pub fn new(label: impl Into<SharedString>, icon: impl Into<IconSource>) -> Self {
        Self { label: label.into(), icon: icon.into(), danger: false, on_click: None }
    }

    /// Azione distruttiva, in `err`.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }
}

/// Riga con azioni ai lati: trascinandola si scoprono e restano aperte finché se ne sceglie una o la si richiude.
/// L'equivalente senza gesto è il bottone «…» in fondo alla riga, che le mostra una alla volta per lato e le rende
/// raggiungibili da Tab. Lo stato aperto è della riga.
#[derive(IntoElement)]
pub struct SwipeRow {
    id: ElementId,
    content: AnyElement,
    leading: Vec<SwipeAction>,
    trailing: Vec<SwipeAction>,
}

impl SwipeRow {
    pub fn new(id: impl Into<ElementId>, content: impl IntoElement) -> Self {
        Self { id: id.into(), content: content.into_any_element(), leading: Vec::new(), trailing: Vec::new() }
    }

    /// Azioni a sinistra, scoperte trascinando verso destra.
    pub fn leading(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
        self.leading = actions.into_iter().collect();
        self
    }

    /// Azioni a destra, scoperte trascinando verso sinistra.
    pub fn trailing(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
        self.trailing = actions.into_iter().collect();
        self
    }
}

fn go(state: &Entity<DragState>, ix: usize, cx: &mut App) {
    let (now, animate) = (cx.background_executor().now(), !cx.reduce_motion());
    state.update(cx, |st, cx| {
        st.drag.settle_to(ix, animate, now);
        cx.notify();
    });
}

impl RenderOnce for SwipeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, sp) = (*k.palette(), k.theme.space);
        let (now, settle) = (cx.background_executor().now(), settle(cx));
        let action_w = MIN_TARGET + sp.s6;
        let (lead_w, trail_w) = (action_w * self.leading.len() as f32, action_w * self.trailing.len() as f32);
        // Arresti: azioni a destra scoperte, chiusa, azioni a sinistra scoperte (i lati vuoti non ci sono).
        let rest = usize::from(!self.trailing.is_empty());
        let mut stops = Vec::with_capacity(3);
        if rest == 1 {
            stops.push(-f32::from(trail_w));
        }
        stops.push(0.);
        if !self.leading.is_empty() {
            stops.push(f32::from(lead_w));
        }
        let last = stops.len() - 1;

        let state = drag_state(&self.id, window, cx, || AxisDrag::new(rest).one_step());
        state.update(cx, |st, _| st.drag.layout(&stops, f32::from(action_w), settle, now));
        let position = drag_frame(&state, window, cx);
        let current = state.read(cx).drag.current();

        let mut side = |name: &'static str, actions: Vec<SwipeAction>| -> Vec<AnyElement> {
            actions
                .into_iter()
                .enumerate()
                .map(|(i, a)| {
                    let (state, ink, caption) = (state.clone(), if a.danger { p.err } else { p.fg }, a.label.clone());
                    let run = a.on_click;
                    Control::new(ElementId::NamedChild(self.id.clone().into(), format!("{name}-{i}").into()), a.label, Role::Button)
                        .ring_inside(Pixels::ZERO)
                        .activate(Some(Box::new(move |_, w, cx| {
                            go(&state, rest, cx);
                            if let Some(f) = &run {
                                f(w, cx)
                            }
                        })))
                        .build(Pixels::ZERO, window, cx, |lv, d| {
                            d.flex()
                                .flex_col()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .gap(sp.s0_5)
                                .w(action_w)
                                .h_full()
                                .bg(mix(p.raised, p.hover, lv.hover))
                                .type_style(k.theme.type_scale.caption, None)
                                .text_color(ink)
                                .child(icon(a.icon).size(k.theme.shape.icon).color(ink))
                                .child(div().max_w_full().px(sp.s1).truncate().child(crate::inspect::text(caption)))
                        })
                        .into_any_element()
                })
                .collect()
        };
        // Coperte non si disegnano: non sono raggiungibili da Tab finché non si vedono.
        let leading = (position > 0.).then(|| side("lead", self.leading));
        let trailing = (position < 0.).then(|| side("trail", self.trailing));

        let l = Labels::get(cx).touch.clone();
        let toggle = (last > 0).then(|| {
            let state = state.clone();
            let closed = current == rest;
            // Giro: chiusa, lato destro, lato sinistro (quelli che ci sono), chiusa.
            let next = if !closed && (current == last || last < 2) { rest } else if closed && rest == 1 { 0 } else { last };
            IconButton::new(ElementId::NamedChild(self.id.clone().into(), "actions".into()), IconName::Ellipsis, if next == rest { l.hide_row_actions } else { l.row_actions })
                .side(Some(MIN_TARGET))
                .active(!closed)
                .on_click(move |_, _, cx| go(&state, next, cx)) // componente: IconButton
        });
        let content = div()
            .relative()
            .left(px(position))
            .flex()
            .items_center()
            .w_full()
            .min_h(MIN_TARGET)
            .bg(p.surface)
            .child(div().flex_1().min_w_0().child(self.content))
            .children(toggle);
        div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .overflow_hidden()
            .children(leading.map(|a| div().absolute().top_0().bottom_0().left_0().flex().children(a)))
            .children(trailing.map(|a| div().absolute().top_0().bottom_0().right_0().flex().children(a)))
            .child(content)
            .child(DragLayer::new(&state, Axis::Horizontal).can_start(move |start, _| {
                // Verso un lato senza azioni il gesto è di chi contiene la riga (pagine), salvo che la stia richiudendo.
                last > 0 && if start.delta > 0. { current < last } else { current > 0 }
            }))
    }
}
