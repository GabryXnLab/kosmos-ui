//! Controllo rapido ([`QuickToggle`]) e cursore grande da dito ([`TouchSlider`]) per pannelli e tendine.

use gpui_kit::base::{Slider as Base, SliderIndicator, SliderThumb, SliderTrack};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::hue_track::{color_at, segments};
use super::slider_finger;
use super::MIN_TARGET;
use crate::components::interact::Control;
use crate::components::{IconName, IconSource, OnClick, SliderState, Tone, TypeStyled, icon, mix};
use crate::inspect::Role;
use crate::labels::fill;
use crate::tokens::pick::{HUE_THUMB, HUE_THUMB_RING, HUE_TRACK};
use crate::{Elevation, Kosmos, Labels};

/// Stato di un [`QuickToggle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleState {
    On,
    Off,
    /// Funzione non presente o non attivabile: bordo tratteggiato, non risponde al clic.
    Unavailable,
}

/// Riquadro di controllo rapido: icona, etichetta e stato in testo.
/// Con [`Self::on_details`] la freccia «dettagli» è un secondo bersaglio separato (pensato per la variante larga).
#[derive(IntoElement)]
pub struct QuickToggle {
    id: ElementId,
    icon: IconSource,
    label: SharedString,
    state: ToggleState,
    state_text: Option<SharedString>,
    wide: bool,
    on_toggle: Option<OnClick>,
    on_details: Option<OnClick>,
    style: StyleRefinement,
}

impl QuickToggle {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, label: impl Into<SharedString>, state: ToggleState) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            state,
            state_text: None,
            wide: false,
            on_toggle: None,
            on_details: None,
            style: StyleRefinement::default(),
        }
    }

    /// Testo dello stato sotto l'etichetta (es. il nome della rete); senza, usa il testo di `Labels::quick_toggle`.
    pub fn state_text(mut self, text: impl Into<SharedString>) -> Self {
        self.state_text = Some(text.into());
        self
    }

    /// Variante larga a riga intera.
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }

    /// Secondo bersaglio «dettagli» a destra, separato dall'interruttore.
    pub fn on_details(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_details = Some(Box::new(f));
        self
    }
}

impl Styled for QuickToggle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for QuickToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let l = Labels::get(cx).quick_toggle.clone();
        let unavailable = self.state == ToggleState::Unavailable;
        let on = self.state == ToggleState::On;
        let rad = s.r_xl;
        let tile_h = MIN_TARGET + if self.wide { sp.s3 } else { sp.s4 };

        let state_text = self.state_text.unwrap_or_else(|| match self.state {
            ToggleState::On => l.on.clone(),
            ToggleState::Off => l.off.clone(),
            ToggleState::Unavailable => l.unavailable.clone(),
        });
        let a11y_label: SharedString = format!("{}, {state_text}", self.label).into();

        let (base_bg, hover_bg, press_bg, fg, sub_fg, border) = match self.state {
            ToggleState::On => (
                p.primary,
                p.hover_of(p.primary, p.surface),
                p.press_of(p.primary, p.surface),
                p.on_primary,
                p.on_primary,
                if k.high_contrast { p.on_primary } else { transparent_black() },
            ),
            ToggleState::Off => (
                p.raised,
                p.hover_of(p.raised, p.fg),
                p.press_of(p.raised, p.fg),
                p.fg,
                p.fg2,
                if k.high_contrast { p.line_strong } else { p.line },
            ),
            ToggleState::Unavailable => (
                transparent_black(),
                transparent_black(),
                transparent_black(),
                p.fg3,
                p.fg3,
                p.line_strong,
            ),
        };

        let ts = k.theme.type_scale;
        let body = div()
            .flex()
            .items_center()
            .gap(sp.s3)
            .w_full()
            .min_w_0()
            .child(icon(self.icon).size(s.icon).color(fg))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(sp.s0_5)
                    .child(
                        div()
                            .truncate()
                            .type_style(ts.body, None)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(crate::inspect::text(self.label.clone())),
                    )
                    .child(
                        div()
                            .truncate()
                            .type_style(ts.caption, None)
                            .text_color(sub_fg)
                            .child(crate::inspect::text(state_text)),
                    ),
            );

        let ring_color = if on { Some(p.on_primary) } else { None };
        let on_toggle = self.on_toggle.filter(|_| !unavailable);

        if let Some(details_cb) = self.on_details {
            let details_id = ElementId::NamedChild(self.id.clone().into(), "details".into());
            let details_label: SharedString = fill(&l.details, "name", &self.label).into();
            let divider_color = if on { p.disabled_of(p.on_primary, p.primary) } else { p.line };
            let toggle_el = Control::new(self.id, a11y_label, Role::Switch)
                .own_press()
                .checked(on)
                .disabled(unavailable)
                .ring_inside(Pixels::ZERO)
                .ring_color(ring_color)
                .activate(on_toggle)
                .build(rad, window, cx, move |lv, d| {
                    d.flex_1()
                        .min_w_0()
                        .min_h(tile_h)
                        .justify_start()
                        .px(sp.s4)
                        .py(sp.s2_5)
                        .rounded_l(rad)
                        .bg(if unavailable { base_bg } else { mix(mix(base_bg, hover_bg, lv.hover), press_bg, lv.press) })
                        .child(body)
                });
            let details_el = Control::new(details_id, details_label, Role::Button)
                .own_press()
                .disabled(unavailable)
                .ring_inside(Pixels::ZERO)
                .ring_color(ring_color)
                .activate((!unavailable).then_some(details_cb))
                .build(rad, window, cx, move |lv, d| {
                    d.flex_none()
                        .w(MIN_TARGET)
                        .min_h(tile_h)
                        .rounded_r(rad)
                        .bg(if unavailable { base_bg } else { mix(mix(base_bg, hover_bg, lv.hover), press_bg, lv.press) })
                        .child(icon(IconName::ChevronRight).size(s.icon).color(sub_fg))
                });
            let mut frame = div()
                .relative()
                .flex()
                .items_stretch()
                .w_full()
                .min_w_0()
                .min_h(tile_h)
                .rounded(rad)
                .bg(base_bg)
                .border_1()
                .border_color(border)
                .when(unavailable, |d| d.border_dashed())
                .child(toggle_el)
                .child(div().flex_none().w(s.hairline).my(sp.s3).bg(divider_color))
                .child(details_el);
            frame.style().refine(&self.style);
            return frame.into_any_element();
        }

        let own = self.style;
        let el = Control::new(self.id, a11y_label, Role::Switch)
            .own_press()
            .checked(on)
            .disabled(unavailable)
            .ring_color(ring_color)
            .activate(on_toggle)
            .build(rad, window, cx, move |lv, d| {
                let mut d = d
                    .w_full()
                    .min_w_0()
                    .min_h(tile_h)
                    .justify_start()
                    .px(sp.s4)
                    .py(sp.s2_5)
                    .rounded(rad)
                    .border_1()
                    .border_color(border)
                    .when(unavailable, |d| d.border_dashed())
                    .bg(if unavailable { base_bg } else { mix(mix(base_bg, hover_bg, lv.hover), press_bg, lv.press) })
                    .child(body);
                d.style().refine(&own);
                d
            });
        el.into_any_element()
    }
}

/// Cursore grande da dito (luminosità, volume): avvolge [`SliderState`] con traccia spessa,
/// presa ampia, icona a sinistra e valore tabulare a destra.
#[derive(IntoElement)]
pub struct TouchSlider {
    id: Option<ElementId>,
    state: Entity<SliderState>,
    icon: Option<IconSource>,
    label: SharedString,
    value_text: Option<SharedString>,
    tone: Tone,
    disabled: bool,
    gradient: Option<Vec<Hsla>>,
    style: StyleRefinement,
}

impl TouchSlider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            id: None,
            state: state.clone(),
            icon: None,
            label: SharedString::default(),
            value_text: None,
            tone: Tone::Accent,
            disabled: false,
            gradient: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Id scelto dall'app, stabile fra un avvio e l'altro (prove, ispettore); senza, deriva dall'entità dello stato.
    /// Unico nella finestra.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Nome accessibile del cursore.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Testo mostrato a destra; senza, mostra la percentuale tabulare (`72%`).
    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Traccia a gradiente (fermate equidistanti, per la tinta [`hue_stops`](crate::hue_stops)) al posto del
    /// riempimento: il pomello prende il colore del punto e la percentuale non si mostra, salvo [`Self::value_text`].
    pub fn gradient(mut self, stops: impl IntoIterator<Item = Hsla>) -> Self {
        self.gradient = Some(stops.into_iter().collect());
        self
    }
}

impl Styled for TouchSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TouchSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let (pct, raw_value) = {
            let st = self.state.read(cx);
            (st.percentage(), st.value().end())
        };
        let gradient = self.gradient;
        let shown: Option<SharedString> = self.value_text.or_else(|| gradient.is_none().then(|| format!("{}%", (pct.end * 100.).round() as i32).into()));
        let disabled = self.disabled;
        let off = |c: Hsla| if disabled { p.disabled_of(c, p.raised) } else { c };
        let fill_color = off(self.tone.color(&p));
        let track_bg = off(if k.high_contrast { p.line_strong } else { p.press });
        let rad = s.r_xl;
        let gradient: Option<Vec<Hsla>> = gradient.map(|g| g.into_iter().map(off).collect());
        let hue = gradient.as_ref().map(|g| color_at(g, pct.end));
        let (track_h, thumb_d, ring) = match gradient {
            Some(_) => (HUE_TRACK, HUE_THUMB, HUE_THUMB_RING),
            None => (sp.s2, sp.s6, s.bar),
        };
        let ring_color = if gradient.is_some() { off(p.on_accent) } else { fill_color };
        let min_h = MIN_TARGET + sp.s3;
        let (state, label, icon_src, own) = (self.state.clone(), self.label.clone(), self.icon, self.style);
        let body_style = k.theme.type_scale.body;
        let id = self.id.unwrap_or_else(|| ElementId::NamedInteger("kosmos-touch-slider".into(), self.state.entity_id().as_u64()));
        let finger = (!disabled).then(|| slider_finger::layer(&id, &self.state, window, cx));

        Control::new(id, self.label, Role::Slider)
            .own_press()
            .disabled(disabled)
            .value(format!("{raw_value:.2}"))
            .wrap(rad, window, cx, move |lv, focus| {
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
                    .bg(hue.unwrap_or_else(|| off(face)))
                    .border(ring)
                    .border_color(ring_color)
                    .shadow(p.shadow(Elevation::Card, s.card_shadow));

                let mut box_el = div()
                    .flex()
                    .items_center()
                    .gap(sp.s3)
                    .w_full()
                    .min_w_0()
                    .min_h(min_h)
                    .px(sp.s4)
                    .rounded(rad)
                    .bg(p.raised)
                    .border_1()
                    .border_color(if k.high_contrast { p.line_strong } else { p.line })
                    .when_some(icon_src, |d, ic| d.child(icon(ic).size(s.icon).color(off(p.fg2))))
                    .child(
                        Base::new(&state)
                            .axis(Axis::Horizontal)
                            .disabled(disabled)
                            .track_focus(focus)
                            .accessibility_label(label)
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .relative()
                            .h(MIN_TARGET)
                            .child(
                                SliderTrack::new(&state)
                                    .axis(Axis::Horizontal)
                                    .disabled(disabled)
                                    .flex()
                                    .items_center()
                                    .h(MIN_TARGET)
                                    .w_full()
                                    .child(
                                        SliderIndicator::new(&state)
                                            .relative()
                                            .w_full()
                                            .h(track_h)
                                            .rounded_full()
                                            .map(|d| match &gradient {
                                                Some(stops) => d.child(segments(stops)),
                                                None => d.bg(track_bg).child(
                                                    div()
                                                        .absolute()
                                                        .h_full()
                                                        .left(relative(pct.start))
                                                        .right(relative(1. - pct.end))
                                                        .rounded_full()
                                                        .bg(fill_color),
                                                ),
                                            })
                                            .child(thumb),
                                    ),
                            )
                            .children(finger),
                    )
                    .when_some(shown, |d, shown| {
                        d.child(
                            div()
                                .flex_none()
                                .min_w(sp.s10)
                                .flex()
                                .justify_end()
                                .type_style(body_style, None)
                                .font_family(k.theme.fonts.mono)
                                .tabular()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(off(p.fg))
                                .child(shown),
                        )
                    });
                box_el.style().refine(&own);
                box_el
            })
            .w_full()
    }
}
