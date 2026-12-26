use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::base::{Decrement, Increment};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::focus_ring;
use super::text_purpose::{TextContent, TextPurpose};
use super::{IconButton, IconName};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Labels};

/// Contesto di tasti dei legami ↑/↓ di gpui-base.
const KEY_CONTEXT: &str = "NumberInput";

type OnChange = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type OnClear = Rc<dyn Fn(&mut Window, &mut App)>;

/// Valore a `decimals` cifre dentro `min..=max`: l'unico arrotondamento del componente, così «0,1 + 0,2» è 0,3.
pub(crate) fn snap(v: f64, min: Option<f64>, max: Option<f64>, decimals: usize) -> f64 {
    let f = 10f64.powi(decimals as i32);
    let v = (v * f).round() / f;
    v.max(min.unwrap_or(f64::NEG_INFINITY)).min(max.unwrap_or(f64::INFINITY))
}

/// Testo digitato come numero: virgola o punto decimale, `None` se non lo è (campo vuoto, «-», «1.2.3»).
pub(crate) fn parse(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse().ok().filter(|v: &f64| v.is_finite())
}

struct Inner {
    state: Entity<InputState>,
    value: Rc<Cell<f64>>,
    cfg: Rc<Cell<Cfg>>,
    on_change: Rc<RefCell<Option<OnChange>>>,
    on_clear: Rc<RefCell<Option<OnClear>>>,
    /// Il campo è vuoto (la vista ha passato `None` o l'utente ha cancellato il testo).
    empty: Rc<Cell<bool>>,
    _sub: Subscription,
}

#[derive(Clone, Copy)]
struct Cfg {
    min: Option<f64>,
    max: Option<f64>,
    decimals: usize,
}

impl Cfg {
    fn text(self, v: f64) -> String {
        format!("{v:.*}", self.decimals)
    }
}

/// Campo numerico con «−» e «+»: frecce ↑/↓ e bottoni cambiano di `step`, si può anche digitare (virgola o punto).
/// Senza entità: il valore sta nella vista, che lo passa a ogni render e lo riaggiorna in `on_change` (una chiamata per
/// cambio, già dentro `min..=max` e arrotondato). Il testo digitato si riscrive nel formato del campo all'uscita.
#[derive(IntoElement)]
pub struct NumberInput {
    id: SharedString,
    value: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    decimals: usize,
    unit: Option<SharedString>,
    disabled: bool,
    invalid: bool,
    label: Option<SharedString>,
    on_change: Option<OnChange>,
    on_clear: Option<OnClear>,
}

impl NumberInput {
    /// `value` è un `f64` o un `Option<f64>`: `None` lascia il campo vuoto (nessun valore ancora), con `on_clear` per
    /// quando l'utente lo svuota.
    pub fn new(id: impl Into<SharedString>, value: impl Into<Option<f64>>) -> Self {
        Self { id: id.into(), value: value.into(), on_clear: None, min: None, max: None, step: 1., decimals: 0, unit: None, disabled: false, invalid: false, label: None, on_change: None }
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Cifre decimali mostrate e conservate (default 0).
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = d;
        self
    }

    /// Unità a destra del valore, in `fg3`.
    pub fn unit(mut self, u: impl Into<SharedString>) -> Self {
        self.unit = Some(u.into());
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Nome accessibile del campo (ciò che dice l'etichetta accanto).
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    pub fn invalid(mut self, i: bool) -> Self {
        self.invalid = i;
        self
    }

    pub fn on_change(mut self, f: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Chiamata una volta quando il testo diventa vuoto (l'app torna a «nessun valore»).
    pub fn on_clear(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cfg = Cfg { min: self.min, max: self.max, decimals: self.decimals };
        let is_empty = self.value.is_none();
        let value = snap(self.value.unwrap_or(cfg.min.unwrap_or(0.)), cfg.min, cfg.max, cfg.decimals);
        let inner = window.use_keyed_state(ElementId::NamedChild(ElementId::from(self.id.clone()).into(), "numero".into()), cx, |window, cx| {
            let state = cx.new(|cx| InputState::new(window, cx));
            let (cell, cfg_cell, slot) = (Rc::new(Cell::new(value)), Rc::new(Cell::new(cfg)), Rc::new(RefCell::new(None::<OnChange>)));
            let (clear_slot, empty) = (Rc::new(RefCell::new(None::<OnClear>)), Rc::new(Cell::new(is_empty)));
            let (c, g, s, cs, e) = (cell.clone(), cfg_cell.clone(), slot.clone(), clear_slot.clone(), empty.clone());
            let sub = window.subscribe(&state, cx, move |st, ev: &InputEvent, window, cx| {
                let cfg = g.get();
                match ev {
                    InputEvent::Change => {
                        let text = st.read(cx).value();
                        if text.trim().is_empty() {
                            if !e.replace(true) {
                                let f = cs.borrow().clone();
                                if let Some(f) = f {
                                    f(window, cx);
                                }
                            }
                            return;
                        }
                        let Some(x) = parse(&text) else { return };
                        let x = snap(x, cfg.min, cfg.max, cfg.decimals);
                        if x != c.get() || e.replace(false) {
                            c.set(x);
                            let f = s.borrow().clone();
                            if let Some(f) = f {
                                f(x, window, cx);
                            }
                        }
                    }
                    InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        let text = if e.get() { String::new() } else { cfg.text(c.get()) };
                        if st.read(cx).value().as_ref() != text {
                            st.update(cx, |s, cx| s.set_value(text, window, cx));
                        }
                    }
                    InputEvent::Focus => {}
                }
            });
            Inner { state, value: cell, cfg: cfg_cell, on_change: slot, on_clear: clear_slot, empty, _sub: sub }
        });
        let (state, cell, cfg_cell, slot, empty) = {
            let i = inner.read(cx);
            *i.on_clear.borrow_mut() = self.on_clear.clone();
            (i.state.clone(), i.value.clone(), i.cfg.clone(), i.on_change.clone(), i.empty.clone())
        };
        cfg_cell.set(cfg);
        *slot.borrow_mut() = self.on_change;
        cell.set(value);
        empty.set(is_empty);
        let focused = state.read(cx).focus_handle(cx).contains_focused(window, cx);
        if focused {
            TextContent::new(TextPurpose::Number, false, false).declare(&state.read(cx).focus_handle(cx), window);
        }
        let shown = if is_empty { String::new() } else { cfg.text(value) };
        // Il testo digitato si rispetta finché c'è il fuoco; da fuori (valore cambiato dall'app) si riscrive.
        if !focused && state.read(cx).value().as_ref() != shown {
            state.update(cx, |s, cx| s.set_value(shown.clone(), window, cx));
        }

        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let l = Labels::get(cx).input.clone();
        let disabled = self.disabled;
        let off = |col: Hsla| if disabled { p.disabled_of(col, p.surface) } else { col };
        let step_by = {
            let (state, cell, slot, empty) = (state.clone(), cell.clone(), slot.clone(), empty.clone());
            let step = self.step;
            Rc::new(move |dir: f64, window: &mut Window, cx: &mut App| {
                let next = snap(cell.get() + dir * step, cfg.min, cfg.max, cfg.decimals);
                if next == cell.get() && !empty.get() {
                    return;
                }
                cell.set(next);
                empty.set(false);
                state.update(cx, |s, cx| s.set_value(cfg.text(next), window, cx));
                let f = slot.borrow().clone();
                if let Some(f) = f {
                    f(next, window, cx);
                }
            })
        };
        let button = |slot: u64, name: IconName, label: SharedString, dir: f64, at_limit: bool| {
            let go = step_by.clone();
            IconButton::new(ElementId::NamedInteger(self.id.clone(), slot), name, label)
                .side(Some(s.control_h_xs))
                .disabled(disabled || at_limit)
                .on_click(move |_, w, cx| go(dir, w, cx)) // componente: IconButton
        };
        let (down, up) = (step_by.clone(), step_by.clone());
        div()
            .id(ElementId::NamedInteger(self.id.clone(), u64::MAX))
            .key_context(KEY_CONTEXT)
            .on_action(move |_: &Increment, w, cx| up(1., w, cx))
            .on_action(move |_: &Decrement, w, cx| down(-1., w, cx))
            .flex()
            .items_center()
            .gap(sp.s1)
            .h(s.control_h)
            .max_h(s.control_h)
            .px(sp.s1)
            .w(s.control_h * 5.)
            .flex_none()
            .rounded(c.field_radius.px(&s))
            .bg(off(c.inset_bg.color(&p)))
            .when(focused && !disabled, |d| d.child(focus_ring(&k, c.field_radius.px(&s), self.invalid)))
            .border_1()
            .border_color(off(if self.invalid { p.err } else if focused { p.accent } else { p.line_strong }))
            .probe(|| Probe::new(Role::SpinButton).text(shown.clone()).label(self.label.clone().unwrap_or_default()).interactive(true).focusable(!disabled).disabled(disabled))
            .type_style(k.theme.type_scale.body, None)
            .text_color(off(p.fg))
            .child(button(0, IconName::Minus, l.decrease.clone(), -1., cfg.min.is_some_and(|m| value <= m)))
            .child(div().flex_1().min_w_0().child(Input::new(&state).appearance(false).disabled(disabled)))
            .when_some(self.unit, |d, u| d.child(div().flex_none().mr(sp.s1).type_style(k.theme.type_scale.small, None).text_color(off(p.fg3)).child(u)))
            .child(button(1, IconName::Plus, l.increase.clone(), 1., cfg.max.is_some_and(|m| value >= m)))
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, snap};

    #[test]
    fn typed_text_is_parsed_with_comma_or_point() {
        assert_eq!(parse("1,5"), Some(1.5));
        assert_eq!(parse(" 2.25 "), Some(2.25));
        assert_eq!(parse(""), None);
        assert_eq!(parse("-"), None);
        assert_eq!(parse("1.2.3"), None);
    }

    #[test]
    fn snap_rounds_and_clamps() {
        assert_eq!(snap(0.1 + 0.2, None, None, 1), 0.3);
        assert_eq!(snap(150., Some(0.), Some(100.), 0), 100.);
        assert_eq!(snap(-3., Some(0.), None, 0), 0.);
    }

    #[test]
    fn only_finite_numbers_are_numbers() {
        for t in ["nan", "NaN", "inf", "-infinity", "1e400"] {
            assert_eq!(parse(t), None, "{t}");
        }
        assert_eq!(parse("1e3"), Some(1000.));
    }
}
