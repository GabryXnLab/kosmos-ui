use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::{TileSize, Tone, Tween};
use crate::{Easing, Kosmos, ProgressFill};

/// Percentuale ammessa: 0-100, un valore non numerico vale 0.
pub fn clamp_percent(p: f32) -> f32 {
    if p.is_nan() { 0. } else { p.clamp(0., 100.) }
}

/// Barra di avanzamento; `None` = non misurabile (traccia vuota, non uno zero finto).
#[derive(IntoElement)]
pub struct ProgressBar {
    fraction: Option<f32>,
    tone: Tone,
    color: Option<Hsla>,
    id: Option<ElementId>,
}

impl ProgressBar {
    /// `fraction` in 0..1.
    pub fn new(fraction: Option<f32>) -> Self {
        Self { fraction, tone: Tone::Accent, color: None, id: None }
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Colore pieno al posto di quello del tono (una serie della palette, es. la categoria).
    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }

    /// Con un id la larghezza scorre al nuovo valore in `motion.base`; senza resta statica.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let m = k.theme.motion;
        let fraction = match (self.fraction, self.id) {
            (Some(f), Some(id)) => {
                let target = clamp_percent(f * 100.) / 100.;
                let state = window.use_keyed_state(id, cx, move |_, _| Tween::at(target));
                let reduce = cx.reduce_motion();
                state.update(cx, |t, _| {
                    if reduce {
                        *t = Tween::at(target);
                    } else {
                        t.go(target, m.base, Easing::EaseOut)
                    }
                });
                let t = *state.read(cx);
                if t.running(m.base) {
                    window.request_animation_frame();
                }
                Some(t.value(m.base, Easing::EaseOut))
            }
            (f, _) => f.map(|f| clamp_percent(f * 100.) / 100.),
        };
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let r = s.control_radius();
        let fill = match (self.color, self.tone, c.progress_fill) {
            (Some(col), _, _) => col,
            (None, Tone::Accent, ProgressFill::Fg) => p.fg,
            _ => self.tone.color(&p),
        };
        div().h(c.progress_h).w_full().rounded(r).bg(p.press).overflow_hidden().when_some(fraction, |d, f| {
            d.child(div().h_full().rounded(r).w(relative(f)).bg(fill))
        })
    }
}

/// Punti del tratto dell'anello da 12 in punto, in senso orario, per `percent` in 0-100.
fn arc_points(center: Point<Pixels>, radius: Pixels, percent: f32) -> Vec<Point<Pixels>> {
    let sweep = clamp_percent(percent) / 100. * std::f32::consts::TAU;
    let steps = ((sweep / std::f32::consts::TAU) * 120.).ceil().max(1.) as usize;
    (0..=steps)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + sweep * i as f32 / steps as f32;
            point(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect()
}

/// Centri dei due cerchi che arrotondano gli estremi del tratto (GPUI non esporta `LineCap`); `None` se il tratto
/// è vuoto o chiude l'anello.
fn cap_centers(center: Point<Pixels>, radius: Pixels, percent: f32) -> Option<[Point<Pixels>; 2]> {
    let p = clamp_percent(percent);
    if p <= 0. || p >= 100. {
        return None;
    }
    let pts = arc_points(center, radius, p);
    Some([pts[0], pts[pts.len() - 1]])
}

fn fraction_to_percent(f: f32) -> f32 {
    clamp_percent(f * 100.)
}

/// Opacità della traccia di un anello non misurato (non deve sembrare un anello pieno).
const UNKNOWN_TRACK: f32 = 0.4;

/// Corpo dell'etichetta al centro: un quarto del diametro (13 px a 52, 20 a 80).
fn label_size(ring: Pixels) -> Pixels {
    ring * 0.25
}

/// Anello con la percentuale al centro, disegnato con `canvas`.
#[derive(IntoElement)]
pub struct ProgressRing {
    /// `None` = non misurato.
    percent: Option<f32>,
    /// `None` = `row_h + s3`.
    size: Option<Pixels>,
    tone: Tone,
    color: Option<Hsla>,
    label: bool,
}

impl ProgressRing {
    /// `fraction` 0-1 come `ProgressBar::new` (fuori intervallo e NaN si limitano a 0..1).
    pub fn new(fraction: f32) -> Self {
        Self { percent: Some(fraction_to_percent(fraction)), size: None, tone: Tone::Accent, color: None, label: true }
    }

    /// Come `new`, ma `None` è il valore non misurato: traccia attenuata (`fg3`) e «—» al centro, mai uno zero finto.
    pub fn maybe(fraction: Option<f32>) -> Self {
        Self { percent: fraction.filter(|f| !f.is_nan()).map(fraction_to_percent), ..Self::new(0.) }
    }

    pub fn size(mut self, s: Pixels) -> Self {
        self.size = Some(s);
        self
    }

    /// Diametro da una taglia di token ([`TileSize`], come `IconTile::size`): raggiungibile dal solo prelude, senza `px`.
    pub fn tile_size(self, s: TileSize) -> Self {
        self.size(s.side())
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = t;
        self
    }

    /// Colore pieno al posto di quello del tono (una serie della palette, es. la categoria).
    pub fn color(mut self, c: Hsla) -> Self {
        self.color = Some(c);
        self
    }

    pub fn label(mut self, l: bool) -> Self {
        self.label = l;
        self
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let side = self.size.unwrap_or(k.theme.shape.row_h + k.theme.space.s3);
        let (percent, width, color) = (self.percent, side * 0.09, self.color.unwrap_or_else(|| self.tone.color(&p)));
        let known = percent.is_some();
        let track = if percent.is_some() { p.line_strong } else { p.fg3.opacity(UNKNOWN_TRACK) };
        let percent = percent.unwrap_or(0.);
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(side)
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        let r = (b.size.width.min(b.size.height) - width) * 0.5;
                        let c = b.center();
                        for (pct, col) in [(100., track), (percent, color)] {
                            if pct <= 0. {
                                continue;
                            }
                            let mut pts = arc_points(c, r, pct).into_iter();
                            let mut path = PathBuilder::stroke(width);
                            if let Some(first) = pts.next() {
                                path.move_to(first);
                                pts.for_each(|q| path.line_to(q));
                            }
                            if let Ok(path) = path.build() {
                                w.paint_path(path, col);
                            }
                            for c in cap_centers(c, r, pct).into_iter().flatten() {
                                let half = width * 0.5;
                                let bounds = Bounds::new(point(c.x - half, c.y - half), size(width, width));
                                w.paint_quad(fill(bounds, col).corner_radii(half));
                            }
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .when(self.label, |d| {
                d.child(
                    div()
                        .text_fit(label_size(side))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if known { p.fg } else { p.fg3 })
                        .whitespace_nowrap()
                        .tabular()
                        .child(if known { format!("{}%", percent.round() as u32) } else { "—".into() }),
                )
            })
            .type_style(k.theme.type_scale.small, None)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px};

    use super::TileSize;
    use super::{ProgressBar, ProgressRing, arc_points, cap_centers, clamp_percent, fraction_to_percent, label_size};

    #[test]
    fn tile_size_sets_the_diameter_from_the_token() {
        assert_eq!(ProgressRing::new(0.5).tile_size(TileSize::Lg).size, Some(TileSize::Lg.side()));
    }

    #[test]
    fn ring_takes_a_fraction() {
        assert_eq!(fraction_to_percent(0.72), 72.);
        assert_eq!(fraction_to_percent(1.), 100.);
        assert_eq!(fraction_to_percent(-1.), 0.);
        assert_eq!(fraction_to_percent(f32::NAN), 0.);
    }

    #[test]
    fn bar_color_overrides_tone() {
        let c = gpui_kit::Hsla::default();
        assert_eq!(ProgressBar::new(Some(0.5)).color, None);
        assert_eq!(ProgressBar::new(Some(0.5)).color(c).color, Some(c));
    }

    #[test]
    fn percent_is_clamped() {
        assert_eq!(clamp_percent(-5.), 0.);
        assert_eq!(clamp_percent(140.), 100.);
        assert_eq!(clamp_percent(f32::NAN), 0.);
        assert_eq!(clamp_percent(42.), 42.);
    }

    #[test]
    fn caps_sit_at_arc_ends_only_for_partial_arcs() {
        let c = point(px(10.), px(10.));
        let [a, b] = cap_centers(c, px(5.), 50.).unwrap();
        assert!((a.x - px(10.)).abs() < px(0.01) && (a.y - px(5.)).abs() < px(0.01));
        assert!((b.x - px(10.)).abs() < px(0.01) && (b.y - px(15.)).abs() < px(0.01));
        assert!(cap_centers(c, px(5.), 0.).is_none());
        assert!(cap_centers(c, px(5.), 100.).is_none());
    }

    #[test]
    fn arc_starts_at_top_and_closes_on_full() {
        let c = point(px(10.), px(10.));
        let pts = arc_points(c, px(5.), 100.);
        let (first, last) = (pts[0], *pts.last().unwrap());
        assert!((first.x - px(10.)).abs() < px(0.01) && (first.y - px(5.)).abs() < px(0.01));
        assert!((last.x - first.x).abs() < px(0.01) && (last.y - first.y).abs() < px(0.01));
        // a metà giro l'arco arriva in basso
        let half = arc_points(c, px(5.), 50.);
        assert!((half.last().unwrap().y - px(15.)).abs() < px(0.01));
    }

    #[test]
    fn arc_end_angle_is_proportional_from_minus_90() {
        // Fine dell'arco a 25/54/83 %: angolo dal 12 in senso orario = percentuale · 360°.
        let c = point(px(0.), px(0.));
        for pct in [25f32, 54., 83.] {
            let end = *arc_points(c, px(10.), pct).last().unwrap();
            let (x, y) = (f32::from(end.x), f32::from(end.y));
            let deg = x.atan2(-y).to_degrees().rem_euclid(360.);
            assert!((deg - pct * 3.6).abs() < 0.5, "{pct}: {deg}");
        }
    }

    #[test]
    fn unknown_ring_is_not_zero_and_label_is_13px_at_52() {
        assert_eq!(ProgressRing::maybe(None).percent, None);
        assert_eq!(ProgressRing::maybe(Some(f32::NAN)).percent, None);
        assert_eq!(ProgressRing::maybe(Some(0.)).percent, Some(0.));
        assert_eq!(ProgressRing::maybe(Some(0.5)).percent, Some(50.));
        assert_eq!(label_size(px(52.)), px(13.));
    }
}
