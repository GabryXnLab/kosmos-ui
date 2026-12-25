//! `LinkDiagram`: un collegamento fra due estremi: chi parte a sinistra, chi arriva a destra, in mezzo una freccia col
//! verso. La freccia è piena nel tono se il collegamento è attivo, tratteggiata e `fg3` se non lo è; le particelle
//! scorrono **solo** se c'è traffico misurato (`LinkRate`), con densità e velocità di `LinkLook`. Senza misura o con il
//! movimento ridotto resta ferma (le particelle sono già ferme sulla linea): lo spessore dice la banda, mai
//! un'animazione decorativa. Il motivo dello stato lo scrive l'app sotto il diagramma.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::rate::{LinkLook, LinkRate};
use crate::{Card, Elevation, IconSource, Kosmos, Level, RadiusStep, Tone, TypeStyled, icon};

/// Larghezza di un estremo, spazio della punta, diametro di una particella, altezza della corsia, tratto fisso senza
/// misura e durata massima di un giro (px, secondi).
const END_W: f32 = 150.;
const HEAD: f32 = 14.;
const DOT: f32 = 6.;
const LANE_H: f32 = 10.;
const BASE_W: f32 = 1.5;
const MAX_LAP_S: f32 = 8.;
/// Tratto e vuoto del tratteggio (px).
const DASH: [f32; 2] = [4., 4.];
const MIN_SPEED: f32 = 0.05;

/// Un estremo: il nome in evidenza e, sotto, cosa vi succede (porta in ascolto, destinazione).
#[derive(Clone, Debug)]
pub struct LinkEnd {
    pub title: SharedString,
    pub detail: SharedString,
    pub icon: SharedString,
}

impl LinkEnd {
    /// `icon`: nome di un'icona Lucide.
    pub fn new(title: impl Into<SharedString>, detail: impl Into<SharedString>, icon: impl Into<SharedString>) -> Self {
        Self { title: title.into(), detail: detail.into(), icon: icon.into() }
    }
}

#[derive(IntoElement)]
pub struct LinkDiagram {
    id: ElementId,
    left: LinkEnd,
    right: LinkEnd,
    forward: bool,
    caption: SharedString,
    tone: Tone,
    active: bool,
    traffic: Option<LinkRate>,
}

impl LinkDiagram {
    /// I dati entrano da sinistra e escono a destra; collegamento attivo, nessuna misura.
    pub fn new(id: impl Into<ElementId>, left: LinkEnd, right: LinkEnd) -> Self {
        Self { id: id.into(), left, right, forward: true, caption: SharedString::default(), tone: Tone::Accent, active: true, traffic: None }
    }

    /// `false`: i dati vanno da destra a sinistra.
    pub fn forward(mut self, f: bool) -> Self {
        self.forward = f;
        self
    }

    /// Una parola sopra la freccia.
    pub fn caption(mut self, c: impl Into<SharedString>) -> Self {
        self.caption = c.into();
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Attivo = linea piena; altrimenti tratteggiata e senza particelle.
    pub fn active(mut self, a: bool) -> Self {
        self.active = a;
        self
    }

    /// `None` = non misurato: nessuna particella, linea di spessore fisso.
    pub fn traffic(mut self, r: impl Into<Option<LinkRate>>) -> Self {
        self.traffic = r.into();
        self
    }
}

fn end(e: &LinkEnd, cx: &App) -> Card {
    let (k, p) = (Kosmos::get(cx), Kosmos::get(cx).palette());
    Card::new()
        .elevation(Elevation::Flat)
        .level(Level::Raised)
        .radius(RadiusStep::Md)
        .padding(k.theme.space.s2)
        .w(px(END_W))
        .flex_none()
        .gap_1()
        .child(
            div()
                .type_style(k.theme.type_scale.small, None)
                .flex()
                .items_center()
                .gap_2()
                .child(icon(IconSource::lucide(&e.icon)).color(p.fg2))
                .child(div().min_w_0().font_weight(FontWeight::MEDIUM).child(e.title.clone())),
        )
        .child(div().type_style(k.theme.type_scale.caption, None).font_family(k.theme.fonts.mono).text_color(p.fg3).child(e.detail.clone()))
}

/// Linea orizzontale tratteggiata a metà dell'altezza (un bordo tratteggiato su un solo lato non si disegna).
fn dashed(color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let y = b.center().y;
            let mut pb = PathBuilder::stroke(px(BASE_W)).dash_array(&[px(DASH[0]), px(DASH[1])]);
            pb.move_to(point(b.left(), y));
            pb.line_to(point(b.right(), y));
            if let Ok(path) = pb.build() {
                w.paint_path(path, color);
            }
        },
    )
    .size_full()
}

fn dots(look: LinkLook, forward: bool, t: f32, color: Hsla) -> Div {
    let lane = div().absolute().left_0().right(px(HEAD)).top_0().bottom_0();
    lane.children(look.offsets(t).map(|at| {
        let x = if forward { at } else { 1. - at };
        div().absolute().top(px((LANE_H - DOT) / 2.)).left(relative(x)).size(px(DOT)).rounded_full().bg(color)
    }))
}

impl RenderOnce for LinkDiagram {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let color = self.tone.color(&p);
        let line_color = if self.active { color } else { p.fg3 };
        let look = if self.traffic.is_some() { LinkLook::of(self.traffic) } else { LinkLook { width: BASE_W, ..LinkLook::STILL } };
        let head = icon(IconSource::lucide(if self.forward { "arrow-right" } else { "arrow-left" })).color(line_color).size(px(HEAD));
        let stroke = if self.active { div().w_full().h(px(look.width)).bg(line_color).rounded_full() } else { div().size_full().child(dashed(line_color)) };
        let mut lane = div().relative().w_full().h(px(LANE_H)).flex().items_center().child(div().absolute().left_0().right(px(HEAD)).top_0().bottom_0().flex().items_center().child(stroke));
        lane = if self.forward { lane.child(div().absolute().right_0().top_0().bottom_0().flex().items_center().child(head)) } else { lane.child(div().absolute().left_0().top_0().bottom_0().flex().items_center().child(head)) };
        if self.active && look.particles > 0 {
            if cx.reduce_motion() || !p.ambient_motion() {
                lane = lane.child(dots(look, self.forward, 0., color));
            } else {
                let (forward, period) = (self.forward, Duration::from_secs_f32((1. / look.speed.max(MIN_SPEED)).min(MAX_LAP_S)));
                lane = lane.child(div().absolute().top_0().left_0().size_full().with_animation(self.id, Animation::new(period).repeat(), move |el, delta| {
                    el.child(dots(LinkLook { speed: 1., ..look }, forward, delta, color))
                }));
            }
        }
        let caption = div().type_style(k.theme.type_scale.caption, None).text_color(p.fg3).child(self.caption);
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(end(&self.left, cx))
            .child(div().flex_1().min_w(px(60.)).flex().flex_col().justify_center().gap_1().child(caption).child(lane))
            .child(end(&self.right, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::{LinkDiagram, LinkEnd, LinkLook, LinkRate};
    use crate::Tone;

    #[test]
    fn builder_defaults_and_setters() {
        let e = || LinkEnd::new("a", "b", "server");
        let d = LinkDiagram::new("x", e(), e());
        assert!(d.forward && d.active && d.traffic.is_none());
        let d = d.forward(false).active(false).traffic(LinkRate::new(1., 2.)).caption("c").tone(Tone::Ok);
        assert!(!d.forward && !d.active && d.traffic.is_some() && d.tone == Tone::Ok);
    }

    #[test]
    fn a_full_lap_of_the_animation_moves_each_dot_by_its_neighbour_gap() {
        let look = LinkLook::of(Some(LinkRate::new(1e6, 0.)));
        let a: Vec<f32> = LinkLook { speed: 1., ..look }.offsets(0.).collect();
        let b: Vec<f32> = LinkLook { speed: 1., ..look }.offsets(1.).collect();
        assert_eq!(a.len(), look.particles);
        assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-5), "un giro = stessa posizione, il ciclo si chiude senza salti");
    }
}
