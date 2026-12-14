use std::rc::Rc;

use gpui_kit::base::{Align, Placement};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::anchored::Anchored;
use super::hover_machine::{Delays, HoverMachine, Zone};
use crate::{Kosmos, OverlayCard};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct HoverState {
    machine: HoverMachine,
    delays: Delays,
    timer: Option<Task<()>>,
}

impl Render for HoverState {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl HoverState {
    fn pointer(&mut self, zone: Zone, inside: bool, cx: &mut Context<Self>) {
        self.timer = self.machine.pointer(zone, inside).map(|armed| {
            let wait = armed.after(self.delays);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                let _ = this.update(cx, |s, cx| {
                    if s.machine.fire(armed) {
                        cx.notify();
                    }
                });
            })
        });
    }

    fn escape(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        if self.machine.escape() {
            cx.notify();
        }
    }
}

/// Scheda che compare dopo una sosta del puntatore sull'innesco (700 ms) e resta finché il puntatore è sull'innesco o
/// sulla scheda (poi 300 ms di tolleranza): per spiegare senza chiedere un clic (icona ⓘ, anteprima di un
/// riferimento). Attese dai token `Motion::hover_open/hover_close`; Esc la chiude; non ruba il focus. Se dal lato
/// scelto non c'è spazio si ribalta. Contenuto ricco, cliccabile e selezionabile.
/// `HoverCard::new(id, trigger, |w, cx| contenuto)` `.placement(Placement::Top) .align(Align::Center)`.
#[derive(IntoElement)]
pub struct HoverCard {
    id: ElementId,
    trigger: AnyElement,
    content: Content,
    placement: Placement,
    align: Align,
}

impl HoverCard {
    pub fn new<E: IntoElement>(id: impl Into<ElementId>, trigger: impl IntoElement, content: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            content: Rc::new(move |w, cx| content(w, cx).into_any_element()),
            placement: Placement::Bottom,
            align: Align::Center,
        }
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

impl RenderOnce for HoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let m = Kosmos::get(cx).theme.motion;
        let delays = Delays { open: m.hover_open, close: m.hover_close };
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| HoverState { machine: HoverMachine::default(), delays, timer: None });
        state.update(cx, |s, _| s.delays = delays);
        let open = state.read(cx).machine.is_open();

        let root = div().id((self.id.clone(), "trigger")).on_hover(window.listener_for(&state, |s, hovered: &bool, _, cx| s.pointer(Zone::Trigger, *hovered, cx)));
        let content = crate::overlays::presence::sample((self.id.clone(), "presence"), open, window, cx).map(|t| {
            let esc = state.clone();
            div()
                .id((self.id.clone(), "card"))
                .opacity(t)
                .on_hover(window.listener_for(&state, |s, hovered: &bool, _, cx| s.pointer(Zone::Content, *hovered, cx)))
                .child(OverlayCard::new().child((self.content)(window, cx)))
                .child(canvas(
                    |_, _, _| {},
                    move |_, _, window, _| {
                        let esc = esc.clone();
                        window.on_key_event(move |e: &KeyDownEvent, phase, _, cx| {
                            if phase.bubble() && e.keystroke.key == "escape" {
                                esc.update(cx, |s, cx| s.escape(cx));
                            }
                        });
                    },
                ))
                .into_any_element()
        });
        Anchored { id: self.id, root, trigger: self.trigger, content, placement: self.placement, align: self.align, resolved: None }
    }
}
