use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::host::{OverlayRoot, with_host};
use super::presence;
use crate::inspect::{Inspect, Probe, Role};
use crate::{Button, ButtonSize, Dot, Elevation, IconButton, IconName, Kosmos, Labels, Tone, ToastStyle, icon, safe_insets};

const MAX_VISIBLE: usize = 4;

type ToastAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// Notifica in pila in basso a destra. Scade da sola, tranne `Tone::Err`, che resta finché non si chiude.
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    detail: Option<SharedString>,
    tone: Tone,
    action: Option<(SharedString, ToastAction)>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), detail: None, tone: Tone::Neutral, action: None }
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Bottone nel toast; dopo il clic il toast si chiude.
    pub fn action(mut self, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_click)));
        self
    }
}

pub(super) struct ToastItem {
    id: u64,
    toast: Toast,
    /// Falso dalla chiusura: il toast resta montato per l'uscita (`presence`) e poi viene tolto.
    present: bool,
    /// Cambia a ogni entrata e uscita del puntatore: il timer armato con un'epoca vecchia non chiude più.
    epoch: u64,
}

/// Mostra un toast nella finestra (serve `overlays::root`).
pub fn toast(t: Toast, window: &mut Window, cx: &mut App) {
    with_host(window, cx, |host, _, cx| host.push_toast(t, cx));
}

impl ToastItem {
    #[cfg(test)]
    pub(super) fn is_present(&self) -> bool {
        self.present
    }
}

impl OverlayRoot {
    fn push_toast(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let id = self.next_toast;
        self.next_toast += 1;
        let expires = toast.tone != Tone::Err;
        self.toasts.push(ToastItem { id, toast, present: true, epoch: 0 });
        if self.toasts.iter().filter(|t| t.present).count() > MAX_VISIBLE
            && let Some(first) = self.toasts.iter().position(|t| t.present)
        {
            self.toasts.remove(first);
        }
        if expires {
            self.arm_toast(id, 0, cx);
        }
        cx.notify();
    }

    fn arm_toast(&self, id: u64, epoch: u64, cx: &mut Context<Self>) {
        let after = Kosmos::get(cx).theme.motion.toast;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            this.update(cx, |t, cx| {
                if t.toasts.iter().any(|i| i.id == id && i.epoch == epoch) {
                    t.dismiss_toast(id, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Col puntatore sopra, il toast non scade; all'uscita il tempo riparte da capo.
    pub(super) fn set_toast_hover(&mut self, id: u64, hovered: bool, cx: &mut Context<Self>) {
        let Some(it) = self.toasts.iter_mut().find(|t| t.id == id && t.present) else { return };
        it.epoch += 1;
        let (epoch, expires) = (it.epoch, it.toast.tone != Tone::Err);
        if !hovered && expires {
            self.arm_toast(id, epoch, cx);
        }
    }

    pub(super) fn dismiss_toast(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(it) = self.toasts.iter_mut().find(|t| t.id == id) {
            it.present = false;
        }
        cx.notify();
    }

    pub(super) fn toast_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let dy = k.theme.motion.enter_dy;
        let dot = c.toast == ToastStyle::Dot;
        // Il pallino (lato `s2`) sta centrato sulla prima riga del titolo.
        let dot_top = (k.theme.type_scale.body.line_height - sp.s2) / 2.;
        let this = cx.entity();
        let shown: Vec<(u64, f32)> = self.toasts.iter().filter_map(|it| presence::sample(format!("kosmos-toast-{}", it.id), it.present, window, cx).map(|t| (it.id, t))).collect();
        self.toasts.retain(|it| shown.iter().any(|(id, _)| *id == it.id));
        let close_label = Labels::get(cx).common.close.clone();
        let no_hover = crate::components::hover_off(window);
        let items = self.toasts.iter().zip(shown).map(|(it, (_, t))| {
            let id = it.id;
            let tone = it.toast.tone;
            let accent = tone.color(&p);
            let glyph = match tone {
                Tone::Ok => IconName::Check,
                Tone::Warn | Tone::Err => IconName::TriangleAlert,
                Tone::Info => IconName::Info,
                _ => IconName::Bell,
            };
            let close = {
                let this = this.clone();
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| this.update(cx, |t, cx| t.dismiss_toast(id, cx))
            };
            let action = it.toast.action.as_ref().map(|(label, f)| {
                let (f, this) = (f.clone(), this.clone());
                Button::new(("toast-act", id), label.clone()).size(ButtonSize::Sm).on_click(move |_, w, cx| { // componente: Button
                    f(w, cx);
                    this.update(cx, |t, cx| t.dismiss_toast(id, cx));
                })
            });
            let group = SharedString::from(format!("toast-{id}"));
            let sign = if dot { div().pt(dot_top).child(Dot::new(tone)) } else { div().mt(sp.s0_5).child(icon(glyph).color(accent)) };
            let x = IconButton::new(("toast-x", id), IconName::X, close_label.clone()).on_click(close); // componente: IconButton
            div()
                .id(("toast", id))
                .group(group.clone())
                .relative()
                .top(dy * (1. - t))
                .opacity(t)
                .on_hover({
                    let this = this.clone();
                    move |h, _, cx| this.update(cx, |host, cx| host.set_toast_hover(id, *h, cx))
                })
                .flex()
                .items_start()
                .gap(sp.s3)
                .w(s.inspector_w)
                .p(if dot { sp.s4 } else { sp.s3 })
                .rounded(s.r_lg)
                .bg(p.float)
                .border_1()
                .border_color(c.edge.color(&p))
                .shadow(p.shadow(Elevation::Float, s.card_shadow))
                .probe(|| Probe::new(Role::Alert).id(&ElementId::from(("toast", id))).text(it.toast.title.clone()))
                .child(sign)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .when(!dot, |d| d.gap(sp.s1))
                        .child(div().type_style(k.theme.type_scale.body, None).font_weight(c.strong_weight).text_color(p.fg).child(it.toast.title.clone()))
                        .children(it.toast.detail.clone().map(|d| div().type_style(k.theme.type_scale.small, None).when_some(c.note_ink.color(&p), |d, c| d.text_color(c)).child(d)))
                        .children(action.map(|a| div().pt(sp.s1).flex().child(a))),
                )
                .child(if dot {
                    div().absolute().top_1().right_1().invisible().group_hover(group, |d| if !no_hover { d.visible() } else { d }).child(x).into_any_element()
                } else {
                    x.into_any_element()
                })
        });
        div()
            .absolute()
            .right_4()
            .bottom_4()
            .mr(safe_insets(window, cx).right)
            .mb(safe_insets(window, cx).bottom)
            .flex()
            .flex_col()
            .items_end()
            .gap(sp.s2)
            .children(items)
            .into_any_element()
    }
}
