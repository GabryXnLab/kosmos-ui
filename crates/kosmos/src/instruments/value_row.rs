//! Riga di un parametro non numerico: testo, scelta o bool, con etichetta, descrizione e stato d'errore.

use gpui_kit::component::input::InputEvent;
use gpui_kit::component::searchable_list::{SearchableGroup, SearchableVec};
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::param::description_line;
use super::spec::{Kind, ParamSpec, ParamValue};
use super::ParamEvent;
use std::rc::Rc;

use crate::math_edit::{MathField, MathFieldEvent, MathFieldState, MathSyntax, PlainSyntax};
use crate::{Field, InputState, LabeledField, Kosmos, Labels, Segmented, SelectEvent, SelectState, Switch, select, select_state};

/// Fino a questo numero di opzioni la scelta è un gruppo di segmenti, oltre un menu a tendina.
const SEGMENTED_MAX: usize = 3;

enum Control {
    Text { input: Entity<InputState>, mono: bool },
    Segmented,
    Math(Entity<MathFieldState>),
    Select(Entity<SelectState<SearchableVec<SharedString>>>),
    SelectGrouped(Entity<SelectState<SearchableVec<SearchableGroup<SharedString>>>>),
    Bool,
}

pub struct ValueRow {
    spec: ParamSpec,
    value: ParamValue,
    control: Control,
    touched: bool,
    keyboard: bool,
    error: Option<SharedString>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<ParamEvent> for ValueRow {}

impl ValueRow {
    /// Opt-in del campo di testo alla tastiera a schermo (lo imposta `ParamInspector::math_keyboard`).
    pub(super) fn set_keyboard(&mut self, on: bool) {
        self.keyboard = on;
    }

    pub(super) fn new(spec: ParamSpec, syntax: Option<Rc<dyn MathSyntax>>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let value = spec.default_value();
        let mut subs = Vec::new();
        let control = match &spec.kind {
            Kind::Text { default, placeholder, mono } => {
                let (default, placeholder) = (default.clone(), placeholder.clone());
                let input = cx.new(|cx| {
                    let st = InputState::new(window, cx).default_value(default);
                    match placeholder {
                        Some(p) => st.placeholder(p),
                        None => st,
                    }
                });
                subs.push(cx.subscribe_in(&input, window, |this, input, ev: &InputEvent, _, cx| match ev {
                    InputEvent::Change => {
                        let text = input.read(cx).value();
                        this.touched = true;
                        this.error = None;
                        this.apply(ParamValue::Text(text), cx);
                    }
                    InputEvent::Blur => {
                        this.touched = true;
                        cx.notify();
                    }
                    _ => {}
                }));
                Control::Text { input, mono: *mono }
            }
            Kind::Math { default } => {
                let syntax = syntax.unwrap_or_else(|| Rc::new(PlainSyntax));
                let field = cx.new(|cx| MathFieldState::new(syntax, window, cx));
                field.update(cx, |f, cx| f.set_text(default, cx));
                subs.push(cx.subscribe(&field, |this, field, ev: &MathFieldEvent, cx| match ev {
                    MathFieldEvent::Changed => {
                        let text = field.read(cx).text();
                        this.touched = true;
                        this.error = None;
                        this.apply(ParamValue::Text(text.into()), cx);
                    }
                    MathFieldEvent::Blur => {
                        this.touched = true;
                        cx.notify();
                    }
                    _ => {}
                }));
                Control::Math(field)
            }
            Kind::Choice { default, groups, options } if !groups.is_empty() => {
                let items: Vec<SearchableGroup<SharedString>> = groups.iter().map(|(g, o)| SearchableGroup::new(g.clone()).items(o.iter().cloned())).collect();
                let selected = default.and_then(|i| options.get(i)).cloned();
                let state = cx.new(|cx| {
                    let mut s = SelectState::new(SearchableVec::new(items), None, window, cx);
                    if let Some(v) = &selected {
                        s.set_selected_value(v, window, cx);
                    }
                    s
                });
                subs.push(cx.subscribe(&state, |this, _, ev: &SelectEvent<SearchableVec<SearchableGroup<SharedString>>>, cx| {
                    let SelectEvent::Confirm(chosen) = ev;
                    this.touched = true;
                    this.apply(ParamValue::Choice(chosen.clone().unwrap_or_default()), cx);
                }));
                Control::SelectGrouped(state)
            }
            Kind::Choice { options, default, .. } if options.len() > SEGMENTED_MAX => {
                let state = select_state(options.clone(), *default, window, cx);
                subs.push(cx.subscribe(&state, |this, _, ev: &SelectEvent<SearchableVec<SharedString>>, cx| {
                    let SelectEvent::Confirm(chosen) = ev;
                    this.touched = true;
                    this.apply(ParamValue::Choice(chosen.clone().unwrap_or_default()), cx);
                }));
                Control::Select(state)
            }
            Kind::Choice { .. } => Control::Segmented,
            Kind::Bool { .. } | Kind::Number(_) => Control::Bool,
        };
        let error = spec.error.clone();
        Self { spec, value, control, touched: false, keyboard: false, error, _subs: subs }
    }

    pub fn id(&self) -> &SharedString {
        &self.spec.id
    }

    pub fn label(&self) -> &SharedString {
        &self.spec.label
    }

    pub fn value(&self) -> &ParamValue {
        &self.value
    }

    /// Errore da mostrare sotto il campo (con il bordo rosso), o `None` per toglierlo; lo toglie anche la prima modifica dell'utente.
    pub fn set_error(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
        self.error = error;
        cx.notify();
    }

    pub fn has_error(&self) -> bool {
        self.error.is_some()
    }

    pub fn is_missing(&self) -> bool {
        self.spec.is_missing(&self.value)
    }

    /// Imposta il valore da codice: aggiorna il controllo, non emette eventi. `false` se il tipo non combacia con la riga.
    pub fn set(&mut self, v: ParamValue, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let v = match (&self.spec.kind, v) {
            (Kind::Text { .. } | Kind::Math { .. }, ParamValue::Text(t)) => ParamValue::Text(t),
            (Kind::Choice { options, .. }, ParamValue::Text(t) | ParamValue::Choice(t)) if options.contains(&t) => ParamValue::Choice(t),
            (Kind::Bool { .. }, ParamValue::Bool(b)) => ParamValue::Bool(b),
            _ => return false,
        };
        self.value = v.clone();
        match (&self.control, &v) {
            (Control::Text { input, .. }, ParamValue::Text(t)) => input.update(cx, |i, cx| i.set_value(t.clone(), window, cx)),
            (Control::Math(field), ParamValue::Text(t)) => field.update(cx, |f, cx| f.set_text(t, cx)),
            (Control::Select(state), ParamValue::Choice(c)) => state.update(cx, |s, cx| s.set_selected_value(c, window, cx)),
            (Control::SelectGrouped(state), ParamValue::Choice(c)) => state.update(cx, |s, cx| s.set_selected_value(c, window, cx)),
            _ => {}
        }
        cx.notify();
        true
    }

    /// Torna al valore iniziale; emette l'evento solo se è diverso.
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let initial = self.spec.default_value();
        self.touched = false;
        if self.value != initial {
            match (&self.control, &initial) {
                (Control::Text { input, .. }, ParamValue::Text(t)) => input.update(cx, |i, cx| i.set_value(t.clone(), window, cx)),
                (Control::Math(field), ParamValue::Text(t)) => field.update(cx, |f, cx| f.set_text(t, cx)),
                (Control::Select(state), ParamValue::Choice(c)) if !c.is_empty() => state.update(cx, |s, cx| s.set_selected_value(c, window, cx)),
                (Control::Select(state), _) => state.update(cx, |s, cx| s.set_selected_index(None, window, cx)),
                (Control::SelectGrouped(state), ParamValue::Choice(c)) if !c.is_empty() => state.update(cx, |s, cx| s.set_selected_value(c, window, cx)),
                (Control::SelectGrouped(state), _) => state.update(cx, |s, cx| s.set_selected_index(None, window, cx)),
                _ => {}
            }
            self.apply(initial, cx);
        }
        cx.notify();
    }

    fn apply(&mut self, v: ParamValue, cx: &mut Context<Self>) {
        if v != self.value {
            self.error = None;
            self.value = v.clone();
            cx.emit(ParamEvent::Value { id: self.spec.id.clone(), value: v });
        }
        cx.notify();
    }
}

/// Campo con etichetta, ⓘ, «facoltativo», errore e suggerimento: la forma dei campi di testo ricco e di formula.
fn rich_label(spec: &ParamSpec, error: Option<SharedString>, child: impl IntoElement) -> LabeledField {
    let mut lf = LabeledField::new(spec.label.clone(), child).error(error);
    if let Some(i) = spec.info.clone() {
        lf = lf.info(i);
    }
    if spec.optional {
        lf = lf.optional();
    }
    if let Some(d) = spec.description.clone() {
        lf = lf.hint(d);
    }
    lf
}

impl Render for ValueRow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let this = cx.entity();
        let id = self.spec.id.clone();
        let mark = if self.spec.required { " *" } else { "" };
        let label = SharedString::from(format!("{}{mark}", self.spec.label));
        let invalid = self.error.is_some() || (self.touched && self.is_missing());
        // Etichetta come i campi ricchi (stessa tipografia e ⓘ delle info), per scelte e selezioni.
        let (spec_label, info, optional, error) = (self.spec.label.clone(), self.spec.info.clone(), self.spec.optional, self.error.clone());
        let labeled = move |child: AnyElement| {
            let mut lf = LabeledField::new(spec_label.clone(), child).error(error.clone());
            if let Some(i) = info.clone() {
                lf = lf.info(i);
            }
            if optional {
                lf = lf.optional();
            }
            lf.into_any_element()
        };
        let title = |label: SharedString| div().w_full().min_w_0().type_style(k.theme.type_scale.body, None).text_color(p.fg2).child(label);
        let body = match (&self.control, &self.spec.kind) {
            (Control::Text { input, mono }, Kind::Text { .. }) if self.spec.rich() => {
                let this = this.clone();
                let state = input.clone();
                let mut field = Field::new(input).invalid(invalid).full_width().math_keyboard(self.keyboard).on_use_example(move |_, cx| {
                    let text = state.read(cx).value();
                    this.update(cx, |t, cx| {
                        t.error = None;
                        t.apply(ParamValue::Text(text), cx)
                    })
                });
                field = match (self.spec.unit.clone(), self.spec.example.clone()) {
                    (Some(u), Some(e)) => field.unit(u).example(e),
                    (Some(u), None) => field.unit(u),
                    (None, Some(e)) => field.example(e),
                    (None, None) => field,
                };
                let lf = rich_label(&self.spec, self.error.clone(), div().w_full().when(*mono, |d| d.font_family(k.theme.fonts.mono)).child(field));
                return div().w_full().min_h(s.row_h).py(sp.s1).child(lf).into_any_element();
            }
            (Control::Text { input, mono }, _) => {
                let field = div().w_full().when(*mono, |d| d.font_family(k.theme.fonts.mono)).child(Field::new(input).label(self.spec.label.clone()).invalid(invalid).math_keyboard(self.keyboard));
                div().flex().flex_col().gap(sp.s1).child(title(label)).child(field)
            }
            (Control::Math(field), _) => {
                let (this, state) = (this.clone(), field.clone());
                let mut math = MathField::new(field).invalid(invalid).full_width().math_keyboard(self.keyboard).on_use_example(move |_, cx| {
                    let text = state.read(cx).text();
                    this.update(cx, |t, cx| {
                        t.error = None;
                        t.apply(ParamValue::Text(text.into()), cx)
                    })
                });
                if let Some(u) = self.spec.unit.clone() {
                    math = math.unit(u);
                }
                if let Some(e) = self.spec.example.clone() {
                    math = math.example(e);
                }
                return div().w_full().min_h(s.row_h).py(sp.s1).child(rich_label(&self.spec, self.error.clone(), math)).into_any_element();
            }
            (Control::Segmented, Kind::Choice { options, .. }) => {
                let selected = options.iter().position(|o| Some(o.as_ref()) == self.value.as_str()).unwrap_or(usize::MAX);
                let opts = options.clone();
                let seg = Segmented::new(SharedString::from(format!("pv-{id}")), options.clone(), selected).wrap(true).on_select(move |i, _, cx| {
                    this.update(cx, |t, cx| {
                        t.touched = true;
                        t.apply(ParamValue::Choice(opts[i].clone()), cx);
                    })
                });
                div().w_full().child(labeled(seg.into_any_element()))
            }
            (Control::SelectGrouped(state), _) => div().w_full().child(labeled(select(state, Labels::get(cx).inspector.choose.clone(), true).into_any_element())),
            (Control::Select(state), _) => div().w_full().child(labeled(select(state, Labels::get(cx).inspector.choose.clone(), true).into_any_element())),
            _ => {
                let on = self.value.as_bool().unwrap_or(false);
                let sw = Switch::new(SharedString::from(format!("pv-{id}")), on, self.spec.label.clone()).on_click(move |_, _, cx| { // componente: Switch
                    this.update(cx, |t, cx| {
                        let now = !t.value.as_bool().unwrap_or(false);
                        t.apply(ParamValue::Bool(now), cx)
                    })
                });
                // Come le altre scelte: campo etichettato (ⓘ, «facoltativo», errore) con l'interruttore sotto l'etichetta.
                div().w_full().child(labeled(div().flex().child(sw).into_any_element()))
            }
        };
        div().flex().flex_col().gap(sp.s1).min_h(s.row_h).py(sp.s1).child(body).children(self.spec.description.clone().map(|d| description_line(d, cx)))
            .into_any_element()
    }
}
