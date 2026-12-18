use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{IconName, IconSource, icon};
use crate::{ErrorStyle, Kosmos};

fn centered(p: &crate::Palette, sp: &crate::Space) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(sp.s2)
        .px(sp.s6)
        .py(sp.s6)
        .text_align(TextAlign::Center)
        .text_color(p.fg)
}

/// Riquadro dell'icona di uno stato: lato `control_h_lg` × 1,2, raggio e bordo da `Controls`.
fn tile(c: &crate::Controls, s: &crate::Shape, p: &crate::Palette, bg: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(s.control_h_lg * 1.2)
        .rounded(c.state_tile_radius.px(s))
        .bg(bg)
        .when_some(c.outline, |d, b| d.border_1().border_color(b.color(p)))
}

/// Lato dell'icona dentro il riquadro.
fn tile_icon(s: &crate::Shape) -> Pixels {
    s.icon * 1.4
}

fn title(c: &crate::Controls, ts: &crate::TypeScale, t: SharedString) -> Div {
    div().type_style(ts.body, None).font_weight(c.strong_weight).child(t)
}

/// Non c'è niente da mostrare **e lo sappiamo**; un dato non letto non è questo.
#[derive(IntoElement)]
pub struct EmptyState {
    icon: IconSource,
    title: SharedString,
    detail: Option<SharedString>,
    hint: Option<SharedString>,
    action: Option<AnyElement>,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { icon: IconName::Inbox.into(), title: title.into(), detail: None, hint: None, action: None }
    }

    /// Seconda riga, più tenue: cosa fare (es. capacità assente su questo host: `.icon(Lock).detail(perché).hint(cosa fare)`).
    pub fn hint(mut self, h: impl Into<SharedString>) -> Self {
        self.hint = Some(h.into());
        self
    }

    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = name.into();
        self
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.action = Some(a.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        centered(&p, &sp)
            .child(tile(&c, &s, &p, p.raised).child(icon(self.icon).size(tile_icon(&s)).color(p.fg3)))
            .child(title(&c, &k.theme.type_scale, self.title))
            .children(self.detail.map(|d| div().max_w(s.rail_w * 2.).type_style(k.theme.type_scale.small, None).when_some(c.note_ink.color(&p), |d, c| d.text_color(c)).child(d)))
            .children(self.hint.map(|h| div().max_w(s.rail_w * 2.).type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(h)))
            .children(self.action.map(|a| div().pt(sp.s2).child(a)))
    }
}

/// Qualcosa è andato storto: dice cosa, e offre (se c'è) l'azione per riprovare.
#[derive(IntoElement)]
pub struct ErrorState {
    icon: Option<IconSource>,
    title: SharedString,
    detail: Option<SharedString>,
    action: Option<AnyElement>,
}

impl ErrorState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { icon: None, title: title.into(), detail: None, action: None }
    }

    /// Icona diversa da quella del preset (`Controls::error_icon`).
    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    pub fn detail(mut self, d: impl Into<SharedString>) -> Self {
        self.detail = Some(d.into());
        self
    }

    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.action = Some(a.into_any_element());
        self
    }
}

impl RenderOnce for ErrorState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let tile_bg = match c.error { ErrorStyle::Tinted => p.soft(p.err), ErrorStyle::Boxed => p.raised };
        centered(&p, &sp)
            .child(tile(&c, &s, &p, tile_bg).child(icon(self.icon.unwrap_or(c.error_icon.into())).size(tile_icon(&s)).color(p.err)))
            .child(title(&c, &k.theme.type_scale, self.title))
            .children(self.detail.map(|d| {
                let d = div().max_w(s.rail_w * 2.).type_style(k.theme.type_scale.small, None).text_color(p.fg2).child(d);
                if c.error == ErrorStyle::Boxed {
                    d.px(sp.s2_5)
                        .py(sp.s1_5)
                        .rounded(s.r_md)
                        .bg(p.surface)
                        .border_1()
                        .border_color(p.line)
                        .font_family(k.theme.fonts.mono)
                } else {
                    d
                }
            }))
            .children(self.action.map(|a| div().pt(sp.s2).child(a)))
    }
}

/// Segnaposto che pulsa (se il tema lo vuole: `Motion::shimmer` non nullo) mentre il contenuto arriva (fermo con il movimento ridotto).
#[derive(IntoElement)]
pub struct Skeleton {
    id: ElementId,
    w: Option<Pixels>,
    h: Option<Pixels>,
}

impl Skeleton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), w: None, h: None }
    }

    pub fn w(mut self, w: Pixels) -> Self {
        self.w = Some(w);
        self
    }

    pub fn h(mut self, h: Pixels) -> Self {
        self.h = Some(h);
        self
    }
}

/// Larghezza della prima barra di una riga di [`SkeletonRows`]; le righe successive crescono di un quarto a giro.
const SKELETON_BAR_W: Pixels = px(120.);

/// `n` righe alte `row_h` con riquadro d'entità e due barre, come una riga di tabella: lo scheletro di un elenco che arriva.
#[derive(IntoElement)]
pub struct SkeletonRows {
    n: usize,
}

impl SkeletonRows {
    pub fn new(n: usize) -> Self {
        Self { n }
    }
}

impl RenderOnce for SkeletonRows {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        div().flex().flex_col().children((0..self.n).map(move |i| {
            div()
                .flex()
                .items_center()
                .gap(sp.s2_5)
                .h(s.row_h)
                .px(sp.s2_5)
                .rounded(s.r_md)
                .border_b_1()
                .border_color(p.line)
                .child(div().size(s.control_h_sm).flex_none().rounded(s.r_sm).bg(p.skeleton_of(p.surface)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(sp.s1_5)
                        .child(Skeleton::new(("skeleton-rows", i * 2)).w(SKELETON_BAR_W * (1. + (i % 3) as f32 * 0.25)).h(sp.s2))
                        .child(Skeleton::new(("skeleton-rows", i * 2 + 1)).w(SKELETON_BAR_W * (2. / 3.)).h(sp.s1_5)),
                )
        }))
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let (w, h) = (self.w, self.h.unwrap_or(k.theme.type_scale.body.size));
        let bar = div()
            .map(|d| match w {
                Some(w) => d.w(w).flex_none(),
                None => d.w_full(),
            })
            .h(h)
            .rounded(s.r_xs)
            .bg(p.skeleton_of(p.surface));
        if !m.shimmer.is_zero() {
            bar.with_animation(
                self.id,
                m.animation(m.shimmer, crate::Easing::EaseInOut).repeat(),
                |d, t| d.opacity(0.75 + 0.25 * (t * std::f32::consts::TAU).cos().abs()),
            )
            .into_any_element()
        } else {
            bar.into_any_element()
        }
    }
}
