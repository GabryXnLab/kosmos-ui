use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, Textarea};
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconName, OnClick, TextareaState, icon, mix, set_keyboard_target_area};
use crate::inspect::Role;
use crate::{Elevation, Kosmos, Labels};

type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// Barra di scrittura di una chat: campo multilinea che cresce con il testo (fino a sei righe), invio, stop durante lo
/// streaming, slot a sinistra (allegati, selettore) e a destra (dettatura) del campo e riga di chip/azioni rapide sopra.
///
/// Lo stato lo possiede la vista e si crea con [`Composer::state`]; Enter invia e Shift+Enter va a capo, collegando
/// l'invio da tastiera con [`Composer::subscribe_send`] (il bottone usa `on_send`).
#[derive(IntoElement)]
pub struct Composer {
    state: Entity<TextareaState>,
    streaming: bool,
    on_send: Option<OnAction>,
    on_stop: Option<OnAction>,
    above: Vec<AnyElement>,
    leading: Vec<AnyElement>,
    trailing: Vec<AnyElement>,
    keyboard: bool,
}

impl Composer {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self { state: state.clone(), streaming: false, on_send: None, on_stop: None, above: Vec::new(), leading: Vec::new(), trailing: Vec::new(), keyboard: false }
    }

    /// Opt-in alla tastiera a schermo (`KeyboardDock`): con il focus il campo diventa il bersaglio dei tasti.
    pub fn math_keyboard(mut self, on: bool) -> Self {
        self.keyboard = on;
        self
    }

    /// Stato del campo: da tenere in un campo della vista. Enter non va a capo (invia), Shift+Enter sì.
    pub fn state(placeholder: impl Into<SharedString>, window: &mut Window, cx: &mut Context<TextareaState>) -> TextareaState {
        TextareaState::new(window, cx).placeholder(placeholder).submit_on_enter(true).auto_grow(1, 6)
    }

    /// Chiama `f` quando l'utente preme Enter (senza Shift) nel campo; la `Subscription` va tenuta nella vista.
    /// Il testo da inviare si legge dallo stato; svuotarlo dopo l'invio è compito della vista (`state.update(cx, |s, cx| s.clean(window, cx))`).
    pub fn subscribe_send<V: 'static>(
        state: &Entity<TextareaState>,
        window: &Window,
        cx: &mut Context<V>,
        f: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Subscription {
        cx.subscribe_in(state, window, move |this, _, ev: &InputEvent, window, cx| {
            if let InputEvent::PressEnter { shift: false, .. } = ev {
                f(this, window, cx);
            }
        })
    }

    /// Durante lo streaming il bottone d'invio diventa «stop» e chiama `on_stop`.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Clic sul bottone d'invio; disattivato mentre il campo è vuoto.
    pub fn on_send(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_send = Some(Rc::new(f));
        self
    }

    pub fn on_stop(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop = Some(Rc::new(f));
        self
    }

    /// Chip o azioni rapide sopra la barra (es. `Pill` cliccabili); ripetibile.
    pub fn above(mut self, el: impl IntoElement) -> Self {
        self.above.push(el.into_any_element());
        self
    }

    /// A sinistra del campo (allegato, selettore del modello); ripetibile.
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading.push(el.into_any_element());
        self
    }

    /// Fra il campo e il bottone d'invio (dettatura); ripetibile.
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing.push(el.into_any_element());
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.keyboard && self.state.read(cx).focus_handle(cx).contains_focused(window, cx) {
            set_keyboard_target_area(&self.state, window, cx);
        }
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let empty = self.state.read(cx).value().trim().is_empty();
        let (name, action, idle) = if self.streaming { (IconName::Square, self.on_stop, false) } else { (IconName::ArrowUp, self.on_send, empty) };
        let l = &Labels::get(cx).common;
        let label = if self.streaming { l.stop.clone() } else { l.send.clone() };
        let act: Option<OnClick> = action.map(|f| Box::new(move |_: &ClickEvent, w: &mut Window, cx: &mut App| f(w, cx)) as OnClick);
        let button = Control::new("kosmos-composer-send".into(), label, Role::Button).disabled(idle).activate(act).build(s.control_h_lg, window, cx, |lv, d| {
            // Spento: cerchio neutro e freccia `fg3` (con l'opacità, nel tema chiaro restava un azzurro pallido con freccia bianca).
            d.flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(s.control_h_lg)
                .rounded_full()
                .bg(if idle { p.hover } else { mix(p.accent, p.hover_of(p.accent, p.surface), lv.hover) })
                .child(icon(name).size(s.icon).color(if idle { p.fg3 } else { p.on_accent }))
        });
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .when(!self.above.is_empty(), |d| d.child(div().flex().flex_wrap().gap(sp.s2).pb(sp.s2_5).children(self.above)))
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(sp.s1_5)
                    .p(sp.s2)
                    .rounded(s.r_xl)
                    .bg(p.surface)
                    .shadow(p.shadow(Elevation::Float, s.card_shadow))
                    .children(self.leading)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h(s.control_h_lg)
                            .flex()
                            .items_center()
                            .px(sp.s2)
                            .type_style(k.theme.type_scale.body, None)
                            .text_color(p.fg)
                            .child(div().w_full().child(Textarea::new(&self.state).appearance(false).bordered(false))),
                    )
                    .children(self.trailing)
                    .child(button),
            )
    }
}
