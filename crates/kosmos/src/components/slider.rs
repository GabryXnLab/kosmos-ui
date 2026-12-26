use std::{cell::RefCell, rc::Rc};

use gpui_kit::base::{Slider as Base, SliderIndicator, SliderThumb, SliderTrack};
use gpui_kit::prelude::*;
use gpui_kit::*;

pub use gpui_kit::component::slider::{SliderEvent, SliderState};

use super::interact::Control;
use super::mix;
use crate::Kosmos;
use crate::inspect::Role;

/// Slider sopra `SliderState` di gpui-component: parte piena in accento, traccia `press`, cursore chiaro con
/// anello d'accento (come l'anteprima). Ridisegnato qui perché il componente originale deriva traccia e
/// cursore da un solo colore. Sta nel nucleo d'interazione (P-20): fermata di Tab (frecce, Pagina su/giù, Inizio/Fine
/// di gpui-base), anello di focus, hover e pressione sul cursore, nodo dell'ispettore.
#[derive(IntoElement)]
pub struct Slider {
    id: Option<ElementId>,
    state: Entity<SliderState>,
    disabled: bool,
    label: SharedString,
}

impl Slider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self { id: None, state: state.clone(), disabled: false, label: SharedString::default() }
    }

    /// Id scelto dall'app, stabile fra un avvio e l'altro (prove, ispettore); senza, deriva dall'entità dello stato.
    /// Unico nella finestra.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Nome accessibile (non visibile). Dentro un `LabeledField` non serve.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = l.into();
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, c) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.controls);
        let (pct, value) = {
            let st = self.state.read(cx);
            (st.percentage(), st.value().end())
        };
        let disabled = self.disabled;
        let thumb_d = sp.s5;
        let ring = s.bar;
        let track_h = sp.s1_5;
        let off = |c: Hsla| if disabled { p.disabled_of(c, p.surface) } else { c };
        let (state, label) = (self.state.clone(), self.label.clone());
        let id = self.id.unwrap_or_else(|| ElementId::NamedInteger("kosmos-slider".into(), self.state.entity_id().as_u64()));
        Control::new(id, self.label, Role::Slider).own_press().disabled(disabled).value(format!("{value:.2}")).wrap(s.control_h_sm / 2., window, cx, move |lv, focus| {
            // Hover e pressione stanno sul cursore: il fondo schiarisce verso l'accento.
            let face = mix(mix(p.surface, p.hover_of(p.surface, p.accent), lv.hover), p.press_of(p.surface, p.accent), lv.press);
            let thumb = SliderThumb::new(&state)
                .axis(Axis::Horizontal)
                .disabled(disabled)
                .absolute()
                .top((track_h - thumb_d) / 2.)
                .left(relative(pct.end))
                .ml(-thumb_d * 0.5)
                .size(thumb_d)
                .rounded_full()
                .bg(off(face))
                .border(ring)
                .border_color(off(p.accent))
                .shadow(p.shadow(crate::Elevation::Card, s.card_shadow));
            div().flex().items_center().w_full().h(s.control_h_sm).child(
                Base::new(&state).axis(Axis::Horizontal).disabled(disabled).track_focus(focus).accessibility_label(label).flex().flex_1().items_center().w_full().child(
                    SliderTrack::new(&state).axis(Axis::Horizontal).disabled(disabled).flex().items_center().h_6().when(c.for_finger(), |t| t.h(c.min_target)).w_full().child(
                        SliderIndicator::new(&state)
                            .relative()
                            .w_full()
                            .h(track_h)
                            .rounded_full()
                            .bg(off(if k.high_contrast { p.line_strong } else { p.press }))
                            .child(
                                div().absolute().h_full().left(relative(pct.start)).right(relative(1. - pct.end)).rounded_full().bg(off(p.accent)),
                            )
                            .child(thumb),
                    ),
                ),
            )
        })
        .w_full()
    }
}

type OnChange = Rc<dyn Fn(f32, &mut Window, &mut App)>;

struct ControlledInner {
    state: Entity<SliderState>,
    on_change: Rc<RefCell<Option<OnChange>>>,
    on_release: Rc<RefCell<Option<OnChange>>>,
    _sub: Subscription,
}

/// Slider **senza entità**: il valore sta nella vista, che lo passa a ogni render e lo riaggiorna in `on_change`.
/// Sotto tiene uno `SliderState` per id (stato di elemento), così trascinamento e cursore sono quelli di [`Slider`].
/// `min`/`max` default 0 e 1 (una frazione); con altri estremi `on_change` riceve il valore in quelle unità.
#[derive(IntoElement)]
pub struct ControlledSlider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
    label: SharedString,
    on_change: Option<OnChange>,
    on_release: Option<OnChange>,
}

impl ControlledSlider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self { id: id.into(), value, min: 0., max: 1., step: 0.01, disabled: false, label: SharedString::default(), on_change: None, on_release: None }
    }

    /// Estremi del valore (default 0 e 1).
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Nome accessibile (non visibile). Dentro un `LabeledField` non serve.
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = l.into();
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Chiamata al rilascio del cursore, con il valore finale: anteprima in `on_change` mentre si trascina,
    /// salvataggio o calcolo costoso qui.
    pub fn on_release(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_release = Some(Rc::new(f));
        self
    }

    /// Chiamata a ogni spostamento del cursore, con il valore già arrotondato al passo.
    pub fn on_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ControlledSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (min, max, step, value) = (self.min, self.max, self.step, self.value);
        let inner = window.use_keyed_state(self.id, cx, |window, cx| {
            let state = cx.new(|_| SliderState::new().min(min).max(max).step(step).default_value(value));
            let on_change: Rc<RefCell<Option<OnChange>>> = Rc::new(RefCell::new(None));
            let on_release: Rc<RefCell<Option<OnChange>>> = Rc::new(RefCell::new(None));
            let (cb, rel) = (on_change.clone(), on_release.clone());
            let sub = window.subscribe(&state, cx, move |_, ev: &SliderEvent, window, cx| {
                let (slot, v) = match ev {
                    SliderEvent::Change(v) => (&cb, v),
                    SliderEvent::Release(v) => (&rel, v),
                };
                let f = slot.borrow().clone();
                if let Some(f) = f {
                    f(v.end(), window, cx);
                }
            });
            ControlledInner { state, on_change, on_release, _sub: sub }
        });
        let (state, change, release) = {
            let i = inner.read(cx);
            (i.state.clone(), i.on_change.clone(), i.on_release.clone())
        };
        *change.borrow_mut() = self.on_change;
        *release.borrow_mut() = self.on_release;
        let now = state.read(cx);
        if (now.min_value(), now.max_value(), now.step_value()) != (min, max, step) {
            state.update(cx, |s, _| *s = std::mem::replace(s, SliderState::new()).min(min).max(max).step(step));
        }
        // Il valore della vista vince su quello dello stato interno (es. azzeramento dall'esterno).
        let shown = state.read(cx).value().end();
        // Da un valore non numerico si esce: con NaN la sola differenza non sarebbe mai «maggiore».
        if (shown.is_nan() && !value.is_nan()) || (shown - value).abs() > f32::EPSILON {
            state.update(cx, |s, cx| s.set_value(value, window, cx));
        }
        Slider::new(&state).label(self.label).disabled(self.disabled)
    }
}
