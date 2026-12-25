//! Riga di un parametro: etichetta, slider, campo numerico e unità, sempre sincronizzati.

use gpui_kit::component::input::InputEvent;
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::spec::ParamValue;
use super::numeric::{Scale, format_param, from_slider, parse_number, snap, to_slider};
use crate::{Field, FieldInfo, InputState, Kosmos, Labels, Slider, SliderEvent, SliderState, icon, info_button};
use crate::labels::fill;

/// Posizioni dello slider in 0..1 con questo passo: 2000 scatti bastano per ogni intervallo.
const SLIDER_STEP: f32 = 0.0005;

#[derive(Clone, Debug)]
pub struct Param {
    pub id: SharedString,
    pub label: SharedString,
    pub unit: Option<SharedString>,
    pub min: f64,
    pub max: f64,
    pub step: Option<f64>,
    pub scale: Scale,
    pub value: f64,
    pub description: Option<SharedString>,
    pub info: Option<FieldInfo>,
}

impl Param {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, min: f64, max: f64, value: f64) -> Self {
        Self { id: id.into(), label: label.into(), unit: None, min, max, step: None, scale: Scale::Linear, value, description: None, info: None }
    }

    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// Numero intero: passo 1 (il campo non mostra decimali).
    pub fn integer(self) -> Self {
        self.step(1.)
    }

    /// Descrizione sotto il cursore; va a capo dentro la colonna.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Icona ⓘ accanto all'etichetta con la scheda (descrizione, unità, dominio, esempio).
    pub fn info(mut self, info: FieldInfo) -> Self {
        self.info = Some(info);
        self
    }

    pub fn log(mut self) -> Self {
        self.scale = Scale::Log;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParamEvent {
    /// Cambio di una riga numerica.
    Changed { id: SharedString, value: f64 },
    /// Cambio di una riga di testo, scelta o bool (le numeriche emettono `Changed`).
    Value { id: SharedString, value: ParamValue },
}

pub struct ParamRow {
    param: Param,
    initial: f64,
    slider: Entity<SliderState>,
    input: Entity<InputState>,
    invalid: bool,
    keyboard: bool,
    _subs: Vec<Subscription>,
}

impl EventEmitter<ParamEvent> for ParamRow {}

impl ParamRow {
    pub fn new(mut param: Param, window: &mut Window, cx: &mut Context<Self>) -> Self {
        param.value = snap(param.value, param.min, param.max, param.step);
        let t = to_slider(param.value, param.min, param.max, param.scale);
        let slider = cx.new(|_| SliderState::new().min(0.).max(1.).step(SLIDER_STEP).default_value(t));
        let text = format_param(param.value, param.step);
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let subs = vec![
            cx.subscribe_in(&slider, window, |this, _, ev: &SliderEvent, window, cx| {
                if let SliderEvent::Change(v) = ev {
                    let raw = from_slider(f64::from(v.start()), this.param.min, this.param.max, this.param.scale);
                    this.apply(raw, true, window, cx);
                }
            }),
            cx.subscribe_in(&input, window, |this, input, ev: &InputEvent, window, cx| match ev {
                InputEvent::Change => {
                    let text = input.read(cx).value();
                    match parse_number(&text) {
                        Some(raw) => {
                            this.invalid = false;
                            this.apply(raw, false, window, cx);
                        }
                        None => {
                            this.invalid = true;
                            cx.notify();
                        }
                    }
                }
                InputEvent::PressEnter { .. } | InputEvent::Blur => this.settle(window, cx),
                InputEvent::Focus => {}
            }),
        ];
        Self { initial: param.value, param, slider, input, invalid: false, keyboard: false, _subs: subs }
    }

    /// Opt-in del campo di testo del parametro alla tastiera a schermo (lo imposta `ParamInspector::math_keyboard`).
    pub(super) fn set_keyboard(&mut self, on: bool) {
        self.keyboard = on;
    }

    pub fn id(&self) -> &SharedString {
        &self.param.id
    }

    pub fn label(&self) -> &SharedString {
        &self.param.label
    }

    pub fn value(&self) -> f64 {
        self.param.value
    }

    /// Imposta il valore da codice (agganciato al passo e all'intervallo): non emette eventi.
    pub fn set_value(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        self.param.value = snap(value, self.param.min, self.param.max, self.param.step);
        self.invalid = false;
        self.sync_widgets(true, window, cx);
        cx.notify();
    }

    /// Torna al valore iniziale; emette `Changed` solo se è diverso.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.invalid = false;
        self.apply(self.initial, true, window, cx);
    }

    /// Aggancia `raw`, emette `Changed` se il valore cambia e riallinea i controlli (il campo solo se `rewrite_text`).
    fn apply(&mut self, raw: f64, rewrite_text: bool, window: &mut Window, cx: &mut Context<Self>) {
        let value = snap(raw, self.param.min, self.param.max, self.param.step);
        let changed = value != self.param.value;
        self.param.value = value;
        self.sync_widgets(rewrite_text, window, cx);
        if changed {
            cx.emit(ParamEvent::Changed { id: self.param.id.clone(), value });
        }
        cx.notify();
    }

    /// Fine modifica del campo: il testo torna all'ultimo valore valido, formattato.
    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.invalid = false;
        self.sync_widgets(true, window, cx);
        cx.notify();
    }

    fn sync_widgets(&mut self, rewrite_text: bool, window: &mut Window, cx: &mut Context<Self>) {
        let t = to_slider(self.param.value, self.param.min, self.param.max, self.param.scale);
        self.slider.update(cx, |s, cx| s.set_value(t, window, cx));
        if rewrite_text {
            let text = format_param(self.param.value, self.param.step);
            self.input.update(cx, |i, cx| i.set_value(text, window, cx));
        }
    }
}

/// Errore inline di un testo non numerico: dice che cosa scrivere e il dominio del parametro.
pub(super) fn invalid_message(p: &Param, template: &str) -> String {
    fill(&fill(template, "min", format_param(p.min, p.step)), "max", format_param(p.max, p.step))
}

/// Riga di descrizione: va a capo e non esce dal bordo della colonna.
pub(super) fn description_line(text: SharedString, cx: &App) -> Div {
    let k = *Kosmos::get(cx);
    div().w_full().min_w_0().type_style(k.theme.type_scale.small, None).text_color(k.palette().fg3).child(text)
}

impl Render for ParamRow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        div()
            .flex()
            .flex_col()
            .gap(sp.s1)
            .min_h(s.row_h)
            .py(sp.s1)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(sp.s2)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(sp.s1_5)
                            .type_style(k.theme.type_scale.body, None)
                            .text_color(p.fg2)
                            .child(div().min_w_0().truncate().child(crate::inspect::text(self.param.label.clone())))
                            .children(self.param.info.clone().map(|i| info_button(format!("param-info-{}", self.param.id), self.param.label.clone(), i))),
                    )
                    .child(div().flex_none().child({
                        let f = Field::new(&self.input).label(self.param.label.clone()).width(s.control_h * 3.4).invalid(self.invalid).math_keyboard(self.keyboard);
                        match self.param.unit.clone() {
                            Some(u) => f.unit(u),
                            None => f,
                        }
                    })),
            )
            .child(Slider::new(&self.slider).label(self.param.label.clone()))
            .children(self.invalid.then(|| {
                div().flex().items_start().gap(sp.s1_5).type_style(k.theme.type_scale.small, None).text_color(p.err)
                    .child(div().pt(sp.s0_5).child(icon(k.theme.controls.error_icon).size(k.theme.shape.icon_sm).color(p.err)))
                    .child(div().min_w_0().child(invalid_message(&self.param, &Labels::get(cx).inspector.not_a_number)))
            }))
            .children(self.param.description.clone().map(|d| description_line(d, cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::{FieldInfo, Param, invalid_message};
    use crate::Labels;

    #[test]
    fn invalid_message_names_the_domain() {
        let p = Param::new("m", "Massa", 0., 10., 2.).step(0.5);
        assert_eq!(invalid_message(&p, &Labels::italian().inspector.not_a_number), "Non è un numero. Scrivi un valore da 0.0 a 10.0.");
        let q = Param::new("n", "Giri", 1., 8., 2.).integer().info(FieldInfo::new("d"));
        assert_eq!(invalid_message(&q, &Labels::italian().inspector.not_a_number), "Non è un numero. Scrivi un valore da 1 a 8.");
        assert!(q.info.is_some());
    }
}
