//! Pagina «Base» della vetrina: i componenti di K1.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct BasePage {
    input: Entity<InputState>,
    slider: Entity<SliderState>,
    seg: usize,
    switch: bool,
    }

impl BasePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(|cx| InputState::new(window, cx).placeholder("Cerca una materia")),
            slider: cx.new(|_| SliderState::new().min(0.).max(100.).default_value(40.)),
            seg: 0,
            switch: true,
        }
    }
}

fn group(title: &'static str, body: impl IntoElement) -> Card {
    Card::new()
        .fill()
        .child(SectionHeader::new(title))
        .child(div().flex().flex_wrap().items_center().gap_3().pt_3().child(body))
}

impl Render for BasePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let seg_view = view.clone();

        let buttons = div().flex().flex_wrap().items_center().gap_3().children([
            Button::new("b-pri", "Primario").primary().icon(IconName::Plus).into_any_element(),
            Button::new("b-bdg", "Applica piano").primary().badge("14").into_any_element(),
            Button::new("b-sec", "Secondario").into_any_element(),
            Button::new("b-gho", "Fantasma").ghost().into_any_element(),
            Button::new("b-dan", "Elimina").danger().into_any_element(),
            Button::new("b-dis", "Disabilitato").primary().disabled(true).into_any_element(),
            Button::new("b-sm", "Sm").size(ButtonSize::Sm).into_any_element(),
            Button::new("b-lg", "Lg").size(ButtonSize::Lg).primary().into_any_element(),
            IconButton::new("ib-1", IconName::Bell, "Notifiche").into_any_element(),
            IconButton::new("ib-2", IconName::Settings, "Impostazioni").active(true).into_any_element(),
        ]);
        let pills = div().flex().flex_wrap().items_center().gap_3().children([
            Pill::new("Neutro").into_any_element(),
            Pill::new("Accento").tone(Tone::Accent).into_any_element(),
            Pill::new("Citazione").tone(Tone::Highlight).into_any_element(),
            Pill::new("Ok").tone(Tone::Ok).icon(IconName::Check).into_any_element(),
            Pill::new("Attenzione").tone(Tone::Warn).into_any_element(),
            Pill::new("Errore").tone(Tone::Err).into_any_element(),
            StatusDot::new("Sincronizzato", Tone::Ok).into_any_element(),
            StatusDot::new("Non misurato —", Tone::Unknown).into_any_element(),
        ]);
        let inputs = div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
            .child(Segmented::new("seg", ["Oggi", "Settimana", "Mese"], self.seg).on_select(move |i, _, cx| {
                        seg_view.update(cx, |t, cx| {
                            t.seg = i;
                            cx.notify();
                        })
                    }))
            .child(Switch::new("sw", self.switch, "Interruttore").on_click(cx.listener(|t, _, _, cx| {
                        t.switch = !t.switch;
                        cx.notify();
                    })))
            .child(Kbd::new("Ctrl K"))
            .child(Avatar::new("Mario Rossi")),
            )
            .child(Field::new(&self.input).label("Cerca").icon(IconName::Search))
            .child(Slider::new(&self.slider).label("Livello"))
            .child(ProgressBar::new(Some(0.62)).id("bar"))
            .child(BudgetBar::new("Spesa del mese", Some(1200.), Some(8000.)).unit("€").id("budget"))
            .child(BudgetBar::new("Vicino al tetto", Some(43.), Some(50.)))
            .child(BudgetBar::new("Tetto raggiunto", Some(50.), Some(50.)))
            .child(BudgetBar::new("Senza tetto", Some(12.), None))
            .child(BudgetBar::new("Non misurato", None, Some(50.)))
            .child(div().flex().gap_4().children([
                ProgressRing::new(0.72).into_any_element(),
                ProgressRing::new(0.35).tone(Tone::Highlight).size(px(72.)).into_any_element(),
                ProgressRing::new(1.).tone(Tone::Ok).into_any_element(),
            ]));
        let dock = Dock::new(
            ["Oggi", "Studio", "Ripasso"]
                .into_iter()
                .enumerate()
                .map(|(i, l)| DockItem::new(("dock", i), [IconName::Calendar, IconName::BookOpen, IconName::Inbox][i], l, i == 1))
                .collect(),
        );
        let states = div()
            .flex()
            .flex_wrap()
            .gap_3()
            .w_full()
            .child(EmptyState::new("Nessuna fonte").detail("Aggiungi un PDF o una foto dei tuoi appunti.").action(Button::new("e-add", "Aggiungi").primary()))
            .child(ErrorState::new("Sincronizzazione fallita").detail("Controlla la rete e riprova.").action(Button::new("e-retry", "Riprova")))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(240.))
                    .gap_2()
                    .p_6()
            .child(Skeleton::new("sk-1").h(px(16.)))
            .child(Skeleton::new("sk-2").h(px(16.)).w(px(180.)))
            .child(Skeleton::new("sk-3").h(px(48.))),
            );

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(SectionHeader::new("Componenti di base").eyebrow("Kosmos K1").compact_action().action(Button::new("act", "Azione").size(ButtonSize::Sm)))
            .child(div().flex().gap_4().child(group("Bottoni", buttons)).child(group("Badge e stato", pills)))
            .child(Card::new().child(SectionHeader::new("Controlli")).child(div().pt_3().child(inputs)))
            .child(Card::new().child(SectionHeader::new("Stati")).child(div().pt_3().child(states)))
            .child(div().flex().justify_center().pb_4().child(dock))
    }
}

