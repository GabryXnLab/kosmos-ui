//! Sezione «Tocco» della vetrina: `Notification`, `QuickToggle`, `TouchSlider` e `TouchKeyboard`.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::touch::keyboard::{ENGLISH, ITALIAN, TouchKeyboard};
use kosmos::touch::{Notification, NotificationAction, QuickToggle, ToggleState, TouchSlider};
use kosmos::*;

pub struct ToccoNotifiche {
    keyboard: Entity<TouchKeyboard>,
    level: Entity<SliderState>,
    wifi: bool,
    expanded: bool,
}

impl ToccoNotifiche {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let keyboard = cx.new(|cx| TouchKeyboard::new([&ITALIAN, &ENGLISH], cx));
        let level = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(72.));
        Self { keyboard, level, wifi: true, expanded: false }
    }
}

impl Render for ToccoNotifiche {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wifi = if self.wifi { ToggleState::On } else { ToggleState::Off };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .max_w(px(760.))
            .child(
                Notification::new("tocco-msg", "Arriviamo per le otto")
                    .icon(IconName::MessageCircle)
                    .app("Messaggi")
                    .time("18:39")
                    .body("Porto io il dolce.")
                    .action(NotificationAction::new("Rispondi", |_, _, _| {}).primary())
                    .action(NotificationAction::new("Segna letto", |_, _, _| {}))
                    .group(3, self.expanded)
                    .on_toggle(cx.listener(|t, _, _, cx| {
                        t.expanded = !t.expanded;
                        cx.notify();
                    }))
                    .on_dismiss(|_, _, _| {}),
            )
            .child(
                QuickToggle::new("tocco-wifi", IconName::Wifi, "Wi-Fi", wifi)
                    .wide(true)
                    .on_toggle(cx.listener(|t, _, _, cx| {
                        t.wifi = !t.wifi;
                        cx.notify();
                    }))
                    .on_details(|_, _, _| {}),
            )
            .child(QuickToggle::new("tocco-torcia", IconName::Flashlight, "Torcia", ToggleState::Unavailable))
            .child(TouchSlider::new(&self.level).icon(IconName::Sun).label("Luminosità"))
            .child(self.keyboard.clone())
    }
}
