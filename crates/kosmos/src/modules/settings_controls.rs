//! Controlli di `SettingsForm` oltre a interruttore, scelta, testo e cursore: numero, lista modificabile, azione lunga.

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::settings_form::{SettingControl, SettingValue, SettingsForm};
use crate::labels::Labels;
use crate::{Button, Field, IconButton, IconName, InputState, Kosmos, NumberInput, Pill, Tone};

/// Parametri di un campo numerico di impostazioni. I valori viaggiano come `f32` (come [`SettingValue::Number`]).
#[derive(Clone, Debug, PartialEq)]
pub struct NumberSpec {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub decimals: usize,
    pub unit: Option<SharedString>,
}

impl NumberSpec {
    pub fn new(value: f32, min: f32, max: f32, step: f32) -> Self {
        Self { value, min, max, step, decimals: 0, unit: None }
    }

    /// Cifre decimali mostrate e conservate.
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = d;
        self
    }

    pub fn unit(mut self, u: impl Into<SharedString>) -> Self {
        self.unit = Some(u.into());
        self
    }
}

/// Stato dell'azione lunga di una riga ([`SettingControl::Task`]): a riposo, in corso, esito, errore (il testo è dell'app).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskState {
    Idle,
    Running,
    Done(SharedString),
    Failed(SharedString),
}

impl TaskState {
    pub fn done(msg: impl Into<SharedString>) -> Self {
        Self::Done(msg.into())
    }

    pub fn failed(msg: impl Into<SharedString>) -> Self {
        Self::Failed(msg.into())
    }
}

impl SettingsForm {
    pub(super) fn number_control(&self, si: usize, ri: usize, n: &NumberSpec, label: SharedString, eid: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let input = NumberInput::new(eid, f64::from(n.value))
            .label(label)
            .range(f64::from(n.min), f64::from(n.max))
            .step(f64::from(n.step))
            .decimals(n.decimals)
            .on_change(move |v, _, cx| this.update(cx, |t, cx| t.change(si, ri, SettingValue::Number(v as f32), cx)));
        match n.unit.clone() {
            Some(u) => input.unit(u).into_any_element(),
            None => input.into_any_element(),
        }
    }

    pub(super) fn list_control(&self, si: usize, ri: usize, items: &[SharedString], input: &Entity<InputState>, eid: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let k = *Kosmos::get(cx);
        let (sp, p, s) = (k.theme.space, *k.palette(), k.theme.shape);
        let l = Labels::get(cx).settings_form.clone();
        let rows = items.iter().enumerate().map(|(i, it)| {
            let remove = IconButton::new(SharedString::from(format!("{eid}-rm-{i}")), IconName::X, format!("{} {it}", l.remove))
                .on_click(cx.listener(move |t, _, _, cx| t.remove_item(si, ri, i, cx))); // componente: IconButton
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(sp.s2)
                .child(div().min_w_0().type_style(k.theme.type_scale.body, None).text_color(p.fg).child(it.clone()))
                .child(remove)
        });
        div()
            .flex()
            .flex_col()
            .gap(sp.s2)
            .w(s.control_h * 9.)
            .children(rows)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(sp.s2)
                    .child(div().flex_1().child(Field::new(input).label(l.add.clone())))
                    .child(Button::new(SharedString::from(format!("{eid}-add")), l.add.clone()).on_click(cx.listener(move |t, _, w, cx| t.add_item(si, ri, w, cx))), // componente: Button
                    ),
            )
            .into_any_element()
    }

    pub(super) fn task_control(&self, si: usize, ri: usize, label: SharedString, state: &TaskState, eid: SharedString, cx: &mut Context<Self>) -> AnyElement {
        let sp = Kosmos::get(cx).theme.space;
        let outcome = match state {
            TaskState::Done(m) => Some(Pill::new(m.clone()).tone(Tone::Ok)),
            TaskState::Failed(m) => Some(Pill::new(m.clone()).tone(Tone::Err)),
            _ => None,
        };
        div()
            .flex()
            .items_center()
            .gap(sp.s3)
            .children(outcome)
            .child(
                Button::new(eid, label)
                    .loading(*state == TaskState::Running)
                    .on_click(cx.listener(move |t, _, _, cx| t.change(si, ri, SettingValue::Clicked, cx))), // componente: Button
            )
            .into_any_element()
    }

    /// Aggiunge la voce scritta nel campo (vuota o già presente: no) e svuota il campo.
    pub(super) fn add_item(&mut self, si: usize, ri: usize, window: &mut Window, cx: &mut Context<Self>) {
        let row = &self.sections[si].rows[ri];
        let SettingControl::List(items, input) = &row.control else { return };
        let text = input.read(cx).value().trim().to_string();
        if text.is_empty() || items.iter().any(|i| i.as_ref() == text) {
            return;
        }
        let mut all: Vec<String> = items.iter().map(|i| i.to_string()).collect();
        all.push(text);
        input.clone().update(cx, |i, cx| i.set_value("", window, cx));
        self.change(si, ri, SettingValue::List(all), cx);
    }

    pub(super) fn remove_item(&mut self, si: usize, ri: usize, at: usize, cx: &mut Context<Self>) {
        let SettingControl::List(items, _) = &self.sections[si].rows[ri].control else { return };
        let mut all: Vec<String> = items.iter().map(|i| i.to_string()).collect();
        if at < all.len() {
            all.remove(at);
            self.change(si, ri, SettingValue::List(all), cx);
        }
    }

    /// Stato dell'azione lunga di una riga (esito o errore, o di nuovo a riposo). Non emette eventi.
    pub fn set_task(&mut self, id: &str, state: TaskState, cx: &mut Context<Self>) {
        if let Some(SettingControl::Task(_, st)) = self.sections.iter_mut().flat_map(|s| &mut s.rows).find(|r| r.id == id).map(|r| &mut r.control) {
            *st = state;
            cx.notify();
        }
    }

    /// Esegue `work` e porta la riga `id` da «in corso» a esito (`Ok(testo)`) o errore (`Err(testo)`).
    pub fn run_task(&mut self, id: impl Into<SharedString>, work: impl Future<Output = Result<SharedString, SharedString>> + 'static, cx: &mut Context<Self>) {
        let id: SharedString = id.into();
        self.set_task(&id, TaskState::Running, cx);
        cx.spawn(async move |this, cx| {
            let state = match work.await {
                Ok(m) => TaskState::Done(m),
                Err(m) => TaskState::Failed(m),
            };
            this.update(cx, |t, cx| t.set_task(&id, state, cx)).ok();
        })
        .detach();
    }
}
