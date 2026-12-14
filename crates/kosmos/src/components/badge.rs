use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconSource, OnClick, icon, mix};
use crate::tokens::DotHalo;
use crate::{Kosmos, Palette};
use crate::inspect::{Inspect, Probe, Role};

/// Significato di un colore. `Unknown` è il valore non misurato: `fg3`, mai un colore di stato.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Highlight,
    Ok,
    Warn,
    Err,
    Info,
    Unknown,
}

impl Tone {
    /// Nome inventato più chiesto agli agenti (A-10): `Err` è l'errore.
    #[deprecated(note = "usa Tone::Err")]
    #[allow(non_upper_case_globals)]
    pub const Bad: Tone = Tone::Err;
    #[deprecated(note = "usa Tone::Err")]
    #[allow(non_upper_case_globals)]
    pub const Error: Tone = Tone::Err;

    pub fn color(self, p: &Palette) -> Hsla {
        match self {
            Tone::Neutral => p.fg2,
            Tone::Accent => p.accent,
            Tone::Highlight => p.highlight,
            Tone::Ok => p.ok,
            Tone::Warn => p.warn,
            Tone::Err => p.err,
            Tone::Info => p.info,
            Tone::Unknown => p.fg3,
        }
    }
}

/// Etichetta compatta (badge) con fondo tenue del colore del tono.
#[derive(IntoElement)]
pub struct Pill {
    label: SharedString,
    tone: Tone,
    series: Option<usize>,
    dot: Option<usize>,
    icon: Option<IconSource>,
    id: Option<ElementId>,
    on_click: Option<OnClick>,
    mono: bool,
    style: StyleRefinement,
}

impl Pill {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), tone: Tone::Neutral, series: None, dot: None, icon: None, id: None, on_click: None, mono: false, style: StyleRefinement::default() }
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Colora la pill con la tinta `series(i)` (materie, categorie); prevale sul tono.
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    /// Pallino pieno della tinta `series(i)` prima del testo, la pill resta del suo tono (legende a chip «● Analisi 1 68»).
    pub fn dot(mut self, series: usize) -> Self {
        self.dot = Some(series);
        self
    }

    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// Testo in mono (livelli, codici).
    pub fn mono(mut self, m: bool) -> Self {
        self.mono = m;
        self
    }

    /// Dà alla pill uno stato proprio; richiesto da `on_click`.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Pill cliccabile (filtri, etichette attivabili); senza `.id(..)` il clic non è collegato.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Margini e posizione nel layout (`.ml_2()`, `.mt_1()`) senza avvolgere la pill in un `div`.
impl Styled for Pill {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Pill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let fg = self.series.map_or_else(|| self.tone.color(&p), |i| p.series(i));
        let neutral = self.tone == Tone::Neutral && self.series.is_none();
        let bg = if neutral { p.raised } else { p.soft(fg) };
        let kids = [
            self.dot.map(|i| div().size(k.theme.space.s2).flex_none().rounded_full().bg(p.series(i)).into_any_element()),
            self.icon.map(|name| icon(name).size(s.icon * 0.8).color(fg).into_any_element()),
            Some(if self.mono { super::mono_number(&self.label, k.theme.fonts.mono).into_any_element() } else { self.label.clone().into_any_element() }),
        ]
        .into_iter()
        .flatten();
        let own = self.style;
        // Pill cliccabile (con id): nucleo dell'interazione, il fondo sale verso una tinta più piena in `Motion::fast`.
        match (self.id, self.on_click) {
            (Some(id), Some(f)) => Control::new(id, self.label, Role::Pill)
                .activate(Some(f))
                .build(c.pill_radius.px(&s), window, cx, move |lv, d| {
                    let mut d = pill_frame(d, &k, fg, neutral).h(s.control_h_xs.max(c.min_target)).bg(mix(bg, fg, 0.28 * lv.hover)).children(kids);
                    if lv.disabled {
                        d = d.bg(p.disabled_of(bg, p.surface)).text_color(p.disabled_text(fg, p.disabled_of(bg, p.surface)));
                    }
                    d.style().refine(&own);
                    d
                })
                .into_any_element(),
            (id, _) => {
                let mut el = pill_frame(div(), &k, fg, neutral)
                    .bg(bg)
                    .probe(|| Probe::new(Role::Pill).id(id.as_ref()).text(self.label.clone()))
                    .children(kids);
                el.style().refine(&own);
                el.into_any_element()
            }
        }
    }
}

fn pill_frame<E: Styled + FluentBuilder>(d: E, k: &Kosmos, fg: Hsla, neutral: bool) -> E {
    let (sp, s, c, p) = (k.theme.space, k.theme.shape, k.theme.controls, k.palette());
    d.flex()
        .flex_none()
        .items_center()
        .justify_start()
        .gap(sp.s1_5)
        .px(sp.s2)
        .h(s.control_h_xs)
        .rounded(c.pill_radius.px(&s))
        .text_color(fg)
        .type_style(k.theme.type_scale.small, None)
        .when(neutral, |d| match c.outline {
            Some(b) => d.border_1().border_color(b.color(p)),
            None => d,
        })
        .when(k.high_contrast, |d| d.border_1().border_color(if neutral { p.line_strong } else { fg }))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

/// Pallino di stato da solo (senza etichetta), con l'alone del preset.
#[derive(IntoElement)]
pub struct Dot {
    tone: Tone,
}

impl Dot {
    pub fn new(tone: Tone) -> Self {
        Self { tone }
    }
}

fn dot_el(tone: Tone, p: &Palette, halo: DotHalo, side: Pixels) -> Div {
    let c = tone.color(p);
    let d = div().size(side).flex_none().rounded_full().bg(c);
    match halo {
        DotHalo::Ring => d.border_4().border_color(if tone == Tone::Unknown { transparent_black() } else { p.soft(c) }),
        DotHalo::OkShadow => d.when(tone == Tone::Ok, |d| {
            d.shadow(p.halo(c))
        }),
    }
}

impl RenderOnce for Dot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        dot_el(self.tone, k.palette(), k.theme.controls.dot_halo, k.theme.space.s2)
    }
}

/// Pallino di stato con etichetta.
#[derive(IntoElement)]
pub struct StatusDot {
    label: SharedString,
    tone: Tone,
}

impl StatusDot {
    pub fn new(label: impl Into<SharedString>, tone: Tone) -> Self {
        Self { label: label.into(), tone }
    }
}

impl RenderOnce for StatusDot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, c) = (*k.palette(), k.theme.controls);
        // L'ignoto è `fg3` (regola di Riftgate, CLAUDE.md): mai un colore di stato.
        let fg = if self.tone == Tone::Unknown { p.fg3 } else { p.fg2 };
        div()
            .flex()
            .items_center()
            .gap(sp.s2)
            .type_style(k.theme.type_scale.small, None)
            .text_color(fg)
            .child(dot_el(self.tone, &p, c.dot_halo, sp.s2))
            .child(div().min_w_0().child(self.label))
    }
}
