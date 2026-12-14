use std::rc::Rc;

use gpui_kit::base::actions::Cancel;
use gpui_kit::base::{Align, FocusTrapElement as _, Placement};
use gpui_kit::component::popover::PopoverState;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::anchored::Anchored;
use crate::OverlayCard;

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
/// Innesco che dipende dallo stato: riceve «aperto» e la funzione che apre o chiude (per l'Invio da tastiera).
pub(super) type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;
pub(crate) type TriggerFn = Box<dyn FnOnce(bool, Toggle) -> AnyElement>;
type Content = Rc<dyn Fn(&PopoverClose, &mut Window, &mut App) -> AnyElement>;

/// Chiude il popover da dentro il suo contenuto (bottone «Applica»).
#[derive(Clone)]
pub struct PopoverClose(Entity<PopoverState>);

impl PopoverClose {
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.0.update(cx, |s, cx| s.dismiss(window, cx));
    }

    /// Aperto adesso (durante l'uscita è già `false`).
    pub(crate) fn is_open(&self, cx: &App) -> bool {
        self.0.read(cx).is_open()
    }
}

/// Contenuto ancorato a un elemento, aperto da un clic sull'innesco. Si chiude con clic fuori o Esc; il focus passa al
/// contenuto (Tab resta dentro) e torna dov'era alla chiusura. Se dal lato scelto non c'è spazio si ribalta.
/// `Popover::new(id).trigger(el).content(|w, cx| el).placement(Placement::Bottom)` `.align(Align::End)`;
/// `.content_closable(|close, w, cx| ..)` per un contenuto che si chiude da solo; `.open_initially(true)` parte aperto.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<AnyElement>,
    trigger_fn: Option<TriggerFn>,
    bare: bool,
    content: Option<Content>,
    placement: Placement,
    align: Align,
    open: bool,
    on_open_change: Option<OpenChange>,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), trigger: None, trigger_fn: None, bare: false, content: None, placement: Placement::Bottom, align: Align::Start, open: false, on_open_change: None }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Innesco che si ridisegna con lo stato aperto/chiuso (`crate` per il menu).
    pub(crate) fn trigger_with(mut self, f: impl FnOnce(bool, Toggle) -> AnyElement + 'static) -> Self {
        self.trigger_fn = Some(Box::new(f));
        self
    }

    /// Senza la scheda attorno: il contenuto disegna da sé superficie e bordo (il menu).
    pub(crate) fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    pub fn content<E: IntoElement>(mut self, content: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        self.content = Some(Rc::new(move |_, w, cx| content(w, cx).into_any_element()));
        self
    }

    pub fn content_closable<E: IntoElement>(mut self, content: impl Fn(&PopoverClose, &mut Window, &mut App) -> E + 'static) -> Self {
        self.content = Some(Rc::new(move |c, w, cx| content(c, w, cx).into_any_element()));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Allineamento lungo il bordo dell'innesco (sopra e sotto; ai lati il contenuto è centrato).
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Stato iniziale aperto (collaudi e catture).
    pub fn open_initially(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Popover {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.open;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopoverState::new(default_open, cx));
        state.update(cx, |s, _| s.set_on_open_change(self.on_open_change));
        let open = state.read(cx).is_open();
        let focus = state.read(cx).focus_handle(cx);
        let parent = window.current_view();

        // `open` è quello disegnato: se «clic fuori» ha già chiuso, il clic sull'innesco non riapre.
        let root = div().id((self.id.clone(), "trigger")).on_mouse_down(MouseButton::Left, {
            let state = state.clone();
            move |_, window, cx| {
                cx.stop_propagation();
                state.update(cx, |s, cx| {
                    if s.is_open() == open {
                        s.toggle_open(window, cx);
                    }
                });
                cx.notify(parent);
            }
        });
        let trigger = match self.trigger_fn.take() {
            Some(f) => {
                let toggle: Toggle = {
                    let state = state.clone();
                    Rc::new(move |window, cx| {
                        state.update(cx, |s, cx| s.toggle_open(window, cx));
                        cx.notify(parent);
                    })
                };
                Some(f(open, toggle))
            }
            None => self.trigger.take(),
        };
        let bare = self.bare;
        let content = crate::overlays::presence::sample((self.id.clone(), "presence"), open, window, cx).map(|t| {
            let close = PopoverClose(state.clone());
            let body = self.content.as_ref().map(|c| c(&close, window, cx));
            div()
                .id((self.id.clone(), "content"))
                .opacity(t)
                .role(Role::Dialog)
                .tab_group()
                .key_context("Popover")
                .on_action(window.listener_for(&state, PopoverState::on_action_cancel as fn(&mut PopoverState, &Cancel, &mut Window, &mut Context<PopoverState>)))
                .on_mouse_down_out({
                    let state = state.clone();
                    move |_, window, cx| {
                        state.update(cx, |s, cx| s.dismiss(window, cx));
                        cx.notify(parent);
                    }
                })
                .map(|d| if bare { d.children(body) } else { d.child(OverlayCard::new().children(body)) })
                // Tab e Maiusc+Tab restano dentro; alla chiusura `PopoverState` rende il focus a chi ha aperto.
                .focus_trap((self.id.clone(), "trap"), &focus)
                .into_any_element()
        });
        Anchored {
            id: self.id,
            root,
            trigger: trigger.unwrap_or_else(|| div().into_any_element()),
            content,
            placement: self.placement,
            align: self.align,
            resolved: None,
        }
    }
}
