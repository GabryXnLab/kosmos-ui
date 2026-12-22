use gpui_kit::component::input::InputEvent;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use std::rc::Rc;

use super::settings_controls::{NumberSpec, TaskState};
use crate::{Button, Card, Field, InputState, Kosmos, Segmented, SectionHeader, Slider, SliderEvent, SliderState, Switch};

pub type CustomControl = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Controllo di una riga di impostazioni. Gli stati di campo e slider li possiede l'app (come altrove in Kosmos);
/// interruttore, scelta, numero, lista e azione li tiene il modulo, salvo [`SettingRow::controlled`].
pub enum SettingControl {
    Switch(bool),
    /// Etichette e indice selezionato.
    Choice(Vec<SharedString>, usize),
    Text(Entity<InputState>),
    Slider(Entity<SliderState>),
    /// Pulsante con etichetta: l'evento è [`SettingValue::Clicked`].
    Action(SharedString),
    /// Campo numerico con «−» e «+», minimo, massimo e passo: l'evento è [`SettingValue::Number`].
    Number(NumberSpec),
    /// Elenco di voci di testo con «togli» su ciascuna e un campo (stato dell'app) per aggiungerne: Invio o «Aggiungi».
    /// Una voce vuota o già presente non si aggiunge. L'evento è [`SettingValue::List`] con l'elenco intero.
    List(Vec<SharedString>, Entity<InputState>),
    /// Pulsante la cui azione richiede tempo: al clic passa a «in corso» ed emette [`SettingValue::Clicked`]; l'app
    /// chiude con [`SettingsForm::set_task`] o lascia fare a [`SettingsForm::run_task`]. Esito e errore stanno sulla riga.
    Task(SharedString, TaskState),
    /// Via d'uscita per i casi rari: l'app disegna il controllo (ridisegnato a ogni fotogramma).
    Custom(CustomControl),
}

impl SettingControl {
    pub fn custom(f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self::Custom(Rc::new(f))
    }

    pub fn task(label: impl Into<SharedString>) -> Self {
        Self::Task(label.into(), TaskState::Idle)
    }
}

pub struct SettingRow {
    pub id: SharedString,
    pub label: SharedString,
    pub description: Option<SharedString>,
    pub control: SettingControl,
    /// Lo stato lo tiene l'app: il modulo emette l'evento ma non cambia il valore; lo disegna quello che l'app mette
    /// con [`SettingsForm::set_value`] (una sola fonte di verità).
    pub controlled: bool,
    /// Elemento dell'app sotto etichetta e descrizione (ridisegnato a ogni fotogramma): `SettingsSchema` ci mette
    /// origine, rischio, costo e ambiti.
    pub meta: Option<CustomControl>,
    /// Elemento dell'app a tutta larghezza sotto la riga (attese, cronologia).
    pub below: Option<CustomControl>,
}

impl SettingRow {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, control: SettingControl) -> Self {
        Self { id: id.into(), label: label.into(), description: None, control, controlled: false, meta: None, below: None }
    }

    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Stato posseduto dall'app (vale per `Switch`, `Choice`, `Number`, `List`, `Task`): clic ed evento ci sono, la
    /// modifica locale no; l'app risponde con [`SettingsForm::set_value`] o [`SettingsForm::set_task`].
    pub fn controlled(mut self) -> Self {
        self.controlled = true;
        self
    }

    pub fn meta(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.meta = Some(Rc::new(f));
        self
    }

    pub fn below(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.below = Some(Rc::new(f));
        self
    }
}

pub struct SettingsSection {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub rows: Vec<SettingRow>,
}

impl SettingsSection {
    pub fn new(title: impl Into<SharedString>, rows: Vec<SettingRow>) -> Self {
        Self { title: title.into(), description: None, rows }
    }

    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Index(usize),
    Text(String),
    Number(f32),
    /// Elenco intero dopo un'aggiunta o una rimozione.
    List(Vec<String>),
    Clicked,
}

/// Evento del modulo: la riga `id` ha ora `value`.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingChanged {
    pub id: SharedString,
    pub value: SettingValue,
}

/// Sezioni con titolo e descrizione, righe «etichetta a sinistra, controllo a destra» in una card, larghezza leggibile.
pub struct SettingsForm {
    pub(super) sections: Vec<SettingsSection>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<SettingChanged> for SettingsForm {}

impl SettingsForm {
    pub fn new(sections: Vec<SettingsSection>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::new();
        for (si, ri, row) in sections.iter().enumerate().flat_map(|(si, s)| s.rows.iter().enumerate().map(move |(ri, r)| (si, ri, r))) {
            let id = row.id.clone();
            match &row.control {
                SettingControl::Text(input) => subs.push(cx.subscribe_in(input, window, move |_, input, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        cx.emit(SettingChanged { id: id.clone(), value: SettingValue::Text(input.read(cx).value().to_string()) });
                    }
                })),
                SettingControl::Slider(slider) => subs.push(cx.subscribe_in(slider, window, move |_, _, ev: &SliderEvent, _, cx| {
                    if let SliderEvent::Change(v) = ev {
                        cx.notify();
                        cx.emit(SettingChanged { id: id.clone(), value: SettingValue::Number(v.start()) });
                    }
                })),
                SettingControl::List(_, input) => {
                    let pos = (si, ri);
                    subs.push(cx.subscribe_in(input, window, move |t, _, ev: &InputEvent, w, cx| {
                        if matches!(ev, InputEvent::PressEnter { .. }) {
                            t.add_item(pos.0, pos.1, w, cx);
                        }
                    }))
                }
                _ => {}
            }
        }
        Self { sections, _subs: subs }
    }

    /// Valore corrente di una riga (`None` per id ignoto; i campi di testo e gli slider si leggono dai loro stati).
    pub fn value(&self, id: &str) -> Option<SettingValue> {
        match &self.sections.iter().flat_map(|s| &s.rows).find(|r| r.id == id)?.control {
            SettingControl::Switch(on) => Some(SettingValue::Bool(*on)),
            SettingControl::Choice(_, i) => Some(SettingValue::Index(*i)),
            SettingControl::Number(n) => Some(SettingValue::Number(n.value)),
            SettingControl::List(items, _) => Some(SettingValue::List(items.iter().map(|s| s.to_string()).collect())),
            _ => None,
        }
    }

    /// L'app imposta il valore di una riga (`Bool`, `Index`, `Number`, `List`): serve alle righe [`SettingRow::controlled`]
    /// e a chi ricarica le impostazioni. Non emette eventi. Id o tipo che non combaciano: non fa nulla.
    pub fn set_value(&mut self, id: &str, value: SettingValue, cx: &mut Context<Self>) {
        if let Some(r) = self.sections.iter_mut().flat_map(|s| &mut s.rows).find(|r| r.id == id) {
            store(&mut r.control, &value);
            cx.notify();
        }
    }

    pub(super) fn change(&mut self, section: usize, row: usize, value: SettingValue, cx: &mut Context<Self>) {
        let r = &mut self.sections[section].rows[row];
        if !r.controlled {
            store(&mut r.control, &value);
        }
        cx.emit(SettingChanged { id: r.id.clone(), value });
        cx.notify();
    }

    fn control(&self, si: usize, ri: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let s = Kosmos::get(cx).theme.shape;
        let row = &self.sections[si].rows[ri];
        let eid = SharedString::from(format!("setting-{si}-{ri}"));
        match &row.control {
            SettingControl::Number(n) => self.number_control(si, ri, n, row.label.clone(), eid, cx),
            SettingControl::List(items, input) => self.list_control(si, ri, items, input, eid, cx),
            SettingControl::Task(label, state) => self.task_control(si, ri, label.clone(), state, eid, cx),
            SettingControl::Custom(f) => f(window, cx),
            SettingControl::Switch(on) => Switch::new(eid, *on, row.label.clone())
                .on_click(cx.listener(move |t, _, _, cx| { // componente: Switch
                    let now = !matches!(t.sections[si].rows[ri].control, SettingControl::Switch(true));
                    t.change(si, ri, SettingValue::Bool(now), cx);
                }))
                .into_any_element(),
            SettingControl::Choice(labels, sel) => {
                let this = cx.entity();
                Segmented::new(eid, labels.clone(), *sel)
                    .on_select(move |i, _, cx| this.update(cx, |t, cx| t.change(si, ri, SettingValue::Index(i), cx)))
                    .into_any_element()
            }
            SettingControl::Text(input) => Field::new(input).label(row.label.clone()).width(s.control_h * 7.).into_any_element(),
            SettingControl::Slider(slider) => {
                // Il valore corrente accanto al cursore, in mono con la virgola nel font UI (come Badge e le metriche).
                let (k, v) = (*Kosmos::get(cx), slider.read(cx).value().end());
                let shown = value_text(v);
                div()
                    .flex()
                    .items_center()
                    .gap(k.theme.space.s3)
                    .child(div().w(s.control_h * 5.).child(Slider::new(slider).label(row.label.clone())))
                    .child(div().min_w(s.control_h).text_right().type_style(k.theme.type_scale.small, None).text_color(k.palette().fg2).child(crate::mono_number(&shown, k.theme.fonts.mono)))
                    .into_any_element()
            }
            SettingControl::Action(label) => Button::new(eid, label.clone())
                .on_click(cx.listener(move |t, _, _, cx| t.change(si, ri, SettingValue::Clicked, cx))) // componente: Button
                .into_any_element(),
        }
    }
}

/// Registra nel controllo il valore ricevuto (se del tipo giusto); `Clicked` su un `Task` lo porta «in corso».
fn store(control: &mut SettingControl, value: &SettingValue) {
    match (control, value) {
        (SettingControl::Switch(on), SettingValue::Bool(b)) => *on = *b,
        (SettingControl::Choice(_, i), SettingValue::Index(n)) => *i = *n,
        (SettingControl::Number(n), SettingValue::Number(v)) => n.value = *v,
        (SettingControl::List(items, _), SettingValue::List(v)) => *items = v.iter().map(|s| SharedString::from(s.clone())).collect(),
        (SettingControl::Task(_, st), SettingValue::Clicked) => *st = TaskState::Running,
        _ => {}
    }
}

/// Valore dello slider come testo: intero senza decimali, altrimenti fino a due.
fn value_text(v: f32) -> String {
    if v.fract() == 0. { format!("{v:.0}") } else { format!("{v:.2}").trim_end_matches('0').trim_end_matches('.').to_string() }
}

impl Render for SettingsForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let sections = (0..self.sections.len()).map(|si| {
            let sec = &self.sections[si];
            let rows = (0..sec.rows.len()).map(|ri| {
                let row = &sec.rows[ri];
                let (meta, below) = (row.meta.clone(), row.below.clone());
                // Controllo alto più righe (lista): l'etichetta si allinea alla prima, non al centro del vuoto.
                let tall = matches!(row.control, SettingControl::List(..));
                let line = div()
                    .flex()
                    .when(tall, |d| d.items_start())
                    .when(!tall, |d| d.items_center())
                    .justify_between()
                    .gap(sp.s4)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(sp.s0_5)
                            .flex_1()
                            .min_w_0()
                            .when(tall, |d| d.pt(sp.s2))
                            .child(div().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::MEDIUM).text_color(p.fg).child(row.label.clone()))
                            .children(row.description.clone().map(|d| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(d)))
                            .children(meta.map(|f| f(window, cx))),
                    )
                    .child(div().flex_none().child(self.control(si, ri, window, cx)));
                div()
                    .flex()
                    .flex_col()
                    .py(sp.s3)
                    .when(ri > 0, |d| d.border_t_1().border_color(p.line))
                    .child(line)
                    .children(below.map(|f| f(window, cx)))
            });
            div()
                .flex()
                .flex_col()
                .gap(sp.s3)
                .child(SectionHeader::new(sec.title.clone()))
                .children(sec.description.clone().map(|d| div().type_style(k.theme.type_scale.small, None).text_color(p.fg2).child(d)))
                .child(Card::new().children(rows))
        });
        div().flex().flex_col().gap(sp.s6).w_full().max_w(s.control_h * 20.).mx_auto().children(sections)
    }
}

#[cfg(test)]
mod tests {
    use super::value_text;

    #[test]
    fn slider_value_text_drops_trailing_zeros() {
        assert_eq!(value_text(4.), "4");
        assert_eq!(value_text(4.5), "4.5");
        assert_eq!(value_text(0.25), "0.25");
    }

    #[test]
    fn a_tiny_value_has_no_dangling_point() {
        assert_eq!([0.001, 0.5, 2.].map(value_text), ["0", "0.5", "2"]);
    }
}
