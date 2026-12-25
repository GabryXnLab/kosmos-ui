//! L'elemento `Plot`: disegno con `canvas` e gesti (Ctrl + rotella = zoom, con Maiusc solo su y, trascina = pan, doppio clic = adatta).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::series::SeriesStyle;
use super::state::{PlotState, plot_area};
use super::ticks::{format_tick, nice_ticks, tick_step};
use crate::inspect::Inspect;
use crate::{Kosmos, Palette};

const TICK_GAP_X: f32 = 84.;
const TICK_GAP_Y: f32 = 44.;
const LEGEND_ROW: f32 = 18.;
const LINE_ID: &str = "kosmos-plot";

#[derive(Clone, Copy)]
pub(super) enum Align {
    Left,
    Center,
    Right,
}

/// Grafico 2D interattivo sopra un [`PlotState`].
#[derive(IntoElement)]
pub struct Plot {
    state: Entity<PlotState>,
}

impl Plot {
    pub fn new(state: &Entity<PlotState>) -> Self {
        Self { state: state.clone() }
    }
}

/// Un punto disegnabile: dati non finiti, intervalli nulli o valori oltre `f32` danno pixel che il tracciatore rifiuta.
pub(super) fn drawable(q: Point<Pixels>) -> bool {
    f32::from(q.x).is_finite() && f32::from(q.y).is_finite()
}

pub(super) struct Ink<'a> {
    pub(super) p: &'a Palette,
    pub(super) font: Font,
    pub(super) size: Pixels,
}

pub(super) fn text(w: &mut Window, cx: &mut App, ink: &Ink, s: &str, at: Point<Pixels>, color: Hsla, align: Align) {
    let run = TextRun { len: s.len(), font: ink.font.clone(), color, background_color: None, underline: None, strikethrough: None };
    // `new`: un testo breve sta nella stringa, nessuna allocazione per etichetta a ogni fotogramma.
    let line = w.text_system().shape_line(SharedString::new(s), ink.size, &[run], None);
    let x = match align {
        Align::Left => at.x,
        Align::Center => at.x - line.width * 0.5,
        Align::Right => at.x - line.width,
    };
    let _ = line.paint(point(x, at.y), ink.size * 1.3, TextAlign::Left, None, w, cx);
}

/// Larghezza di `s` su una riga, al corpo e al carattere di `ink`.
pub(super) fn text_width(w: &mut Window, ink: &Ink, s: &str) -> Pixels {
    let run = TextRun { len: s.len(), font: ink.font.clone(), color: ink.p.fg, background_color: None, underline: None, strikethrough: None };
    w.text_system().shape_line(SharedString::new(s), ink.size, &[run], None).width
}

/// `s` accorciata con «…» finché sta in `max` px (misura al corpo e al carattere di `ink`); intera se ci sta già.
pub(super) fn fit_text(w: &mut Window, ink: &Ink, s: &SharedString, max: Pixels) -> SharedString {
    let width = |t: &str, w: &mut Window| text_width(w, ink, t);
    if width(s, w) <= max {
        return s.clone();
    }
    // `ends[n - 1]` = fine in byte del carattere n-esimo: il prefisso di n caratteri è `s[..ends[n - 1]]`.
    let ends: Vec<usize> = s.char_indices().map(|(i, c)| i + c.len_utf8()).collect();
    let (mut lo, mut hi) = (0, ends.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if width(&format!("{}…", &s[..ends[mid - 1]]), w) <= max { lo = mid } else { hi = mid - 1 }
    }
    if lo == 0 { "…".into() } else { format!("{}…", &s[..ends[lo - 1]]).into() }
}

fn value_text(v: f64, unit: &Option<SharedString>) -> String {
    let n = if v != 0. && (v.abs() >= 1e6 || v.abs() < 1e-3) { format!("{v:.3e}") } else { format!("{v:.4}").trim_end_matches('0').trim_end_matches('.').to_string() };
    match unit {
        Some(u) => format!("{n} {u}"),
        None => n,
    }
}

impl RenderOnce for Plot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let ink_font = font(k.theme.fonts.mono);
        let text_size = k.theme.type_scale.small.size;
        let st = self.state;
        let (wheel, down, up, up_out, moved, leave) = (st.clone(), st.clone(), st.clone(), st.clone(), st.clone(), st.clone());
        let paint_state = st.clone();
        div()
            .probe(|| super::chart::shared::figure_probe([], cx))
            .id((LINE_ID, st.entity_id()))
            .relative()
            .size_full()
            .min_h(px(120.))
            .rounded(s.r_md)
            .overflow_hidden()
            .bg(p.surface)
            .cursor_crosshair()
            .on_scroll(move |e, w, cx| {
                // Senza Ctrl la rotella è della pagina che contiene il grafico: se la inghiottisse, una pagina piena di grafici non scorrerebbe.
                if !e.modifiers.control {
                    return;
                }
                let line = px(16.);
                let lines = e.delta.pixel_delta(line).y / line;
                wheel.update(cx, |st, _| st.zoom_at(e.position, lines, e.modifiers.shift));
                w.refresh();
                cx.stop_propagation();
            })
            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                down.update(cx, |st, _| match st.legend_hit(e.position) {
                    Some(i) => st.toggle_series(i),
                    None if e.click_count >= 2 => st.fit(),
                    None => st.begin_drag(e.position),
                });
                w.refresh();
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| up.update(cx, |st, _| st.end_drag()))
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| up_out.update(cx, |st, _| st.end_drag()))
            .on_mouse_move(move |e, w, cx| {
                let changed = moved.update(cx, |st, _| match e.pressed_button {
                    Some(MouseButton::Left) => st.drag_to(e.position),
                    _ => st.hover_at(e.position),
                });
                if changed {
                    w.refresh();
                }
            })
            .on_hover(move |inside, w, cx| {
                if !*inside && leave.update(cx, |st, _| st.hover.take()).is_some() {
                    w.refresh();
                }
            })
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, cx| {
                        let ink = Ink { p: &p, font: ink_font.clone(), size: text_size };
                        paint_state.update(cx, |st, cx| paint(st, b, &ink, w, cx));
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}

fn paint(st: &mut PlotState, b: Bounds<Pixels>, ink: &Ink, w: &mut Window, cx: &mut Context<PlotState>) {
    let p = ink.p;
    let area = plot_area(b);
    st.plot_bounds = Some(area);
    let columns = f32::from(area.size.width).ceil() as usize;
    st.ensure_cache(columns);
    let ((x0, x1), (y0, y1)) = st.ranges();
    let (aw, ah) = (f64::from(area.size.width), f64::from(area.size.height));
    let to_px = move |x: f64, y: f64| -> Point<Pixels> {
        point(area.origin.x + px(((x - x0) / (x1 - x0) * aw) as f32), area.origin.y + px(((y1 - y) / (y1 - y0) * ah) as f32))
    };
    w.paint_quad(fill(area, p.bg));

    let xt = nice_ticks(x0, x1, (f32::from(area.size.width) / TICK_GAP_X) as usize + 1);
    let yt = nice_ticks(y0, y1, (f32::from(area.size.height) / TICK_GAP_Y) as usize + 1);
    let (xs, ys) = (tick_step(&xt), tick_step(&yt));
    let hair = px(1.);
    for &v in &xt {
        let x = to_px(v, y0).x;
        w.paint_quad(fill(Bounds::new(point(x, area.origin.y), size(hair, area.size.height)), p.line));
        text(w, cx, ink, &format_tick(v, xs), point(x, area.bottom() + px(5.)), p.fg3, Align::Center);
    }
    for &v in &yt {
        let y = to_px(x0, v).y;
        w.paint_quad(fill(Bounds::new(point(area.origin.x, y), size(area.size.width, hair)), p.line));
        text(w, cx, ink, &format_tick(v, ys), point(area.origin.x - px(8.), y - ink.size * 0.65), p.fg3, Align::Right);
    }
    let unit = |l: &SharedString, u: &Option<SharedString>| match u {
        Some(u) if !l.is_empty() => format!("{l} ({u})"),
        Some(u) => format!("({u})"),
        None => l.to_string(),
    };
    text(w, cx, ink, &unit(&st.x_label, &st.x_unit), point(area.right(), area.bottom() + px(5.) + ink.size * 1.5), p.fg2, Align::Right);
    text(w, cx, ink, &unit(&st.y_label, &st.y_unit), point(b.origin.x + px(8.), b.origin.y + px(3.)), p.fg2, Align::Left);

    w.with_content_mask(Some(ContentMask { bounds: area }), |w| {
        for (i, (series, pts)) in st.series().iter().zip(st.cache()).enumerate() {
            if st.hidden()[i] {
                continue;
            }
            let color = series.color.unwrap_or_else(|| p.series(i));
            match series.style {
                SeriesStyle::Scatter => {
                    for &(x, y) in pts.iter().filter(|q| q.1.is_finite()) {
                        let c = to_px(x, y);
                        if !drawable(c) {
                            continue;
                        }
                        let r = px(series.width.unwrap_or(5.) / 2.);
                        w.paint_quad(quad(Bounds::new(point(c.x - r, c.y - r), size(r * 2., r * 2.)), r, color, 0., color, BorderStyle::default()));
                        if let Some(l) = &series.point_label {
                            text(w, cx, ink, l, point(c.x + r + px(4.), c.y - r - ink.size * 1.4), color, Align::Left);
                        }
                    }
                }
                style => {
                    let line = Stroke { step: style == SeriesStyle::Step, dashed: series.dashed, width: px(series.width.unwrap_or(1.5)) };
                    paint_line(w, area, pts, line, color, &to_px)
                }
            }
        }
    });
    w.paint_quad(outline(area, p.line_strong, BorderStyle::default()));

    let mut hits = Vec::with_capacity(st.series().len());
    let mut y = area.origin.y + px(8.);
    let rows = st.series().iter().filter(|s| s.in_legend);
    let (n, widest) = rows.fold((0usize, 0usize), |(n, m), s| (n + 1, m.max(s.name.chars().count())));
    if n > 0 {
        let frame = Bounds::new(
            point(area.origin.x + px(6.), y - px(3.)),
            size(px(30. - 6. + 8.) + px(widest as f32 * f32::from(ink.size) * 0.62), px(LEGEND_ROW * n as f32 + 2.)),
        );
        w.paint_quad(quad(frame, px(3.), p.surface.opacity(0.88), 1., p.line, BorderStyle::default()));
    }
    for (i, s) in st.series().iter().enumerate() {
        if !s.in_legend {
            hits.push(Bounds::default());
            continue;
        }
        let off = st.hidden()[i];
        let (sw, tx) = (Bounds::new(point(area.origin.x + px(10.), y + px(7.)), size(px(12.), px(3.))), area.origin.x + px(30.));
        let label = &s.name;
        w.paint_quad(fill(sw, if off { p.fg3 } else { p.series(i) }));
        text(w, cx, ink, label, point(tx, y), if off { p.fg3 } else { p.fg2 }, Align::Left);
        let width = px(48.) + px(label.chars().count() as f32 * f32::from(ink.size) * 0.62);
        hits.push(Bounds::new(point(area.origin.x + px(6.), y - px(1.)), size(width, px(LEGEND_ROW))));
        y += px(LEGEND_ROW);
    }
    st.legend_hits = hits;

    if let Some(h) = st.hover {
        paint_cursor(st, h, area, &to_px, ink, w, cx);
    }
}

#[derive(Clone, Copy)]
struct Stroke {
    step: bool,
    dashed: bool,
    width: Pixels,
}

const DASH: f32 = 6.;
const GAP: f32 = 4.;

/// Tratto (px dall'inizio) del segmento `a` → `a + d`, lungo `len`, che attraversa `clip`; `None` se resta fuori.
pub(super) fn inside(a: [f64; 2], d: [f64; 2], len: f64, clip: Bounds<Pixels>) -> Option<(f64, f64)> {
    let (lo, hi) = (clip.origin, clip.bottom_right());
    let (mut t0, mut t1) = (0f64, 1f64);
    for (a, d, lo, hi) in [(a[0], d[0], f64::from(lo.x), f64::from(hi.x)), (a[1], d[1], f64::from(lo.y), f64::from(hi.y))] {
        if d == 0. {
            if a < lo || a > hi {
                return None;
            }
            continue;
        }
        let (u, v) = ((lo - a) / d, (hi - a) / d);
        (t0, t1) = (t0.max(u.min(v)), t1.min(u.max(v)));
    }
    (t0 <= t1).then_some((t0 * len, t1 * len))
}

/// Spezza una polilinea in pixel in tratti `DASH` / spazi `GAP`. I trattini fuori da `clip` non si costruiscono (una
/// serie molto ingrandita ne avrebbe milioni), ma contano per la fase.
fn dash_segments(poly: &[Point<Pixels>], clip: Bounds<Pixels>) -> Vec<[Point<Pixels>; 2]> {
    let (dash, cycle) = (f64::from(DASH), f64::from(DASH + GAP));
    let mut out = Vec::new();
    let mut phase = 0f64;
    for pair in poly.windows(2) {
        let a = [f64::from(pair[0].x), f64::from(pair[0].y)];
        let d = [f64::from(pair[1].x) - a[0], f64::from(pair[1].y) - a[1]];
        let len = d[0].hypot(d[1]);
        if !len.is_finite() || len <= 0. {
            continue;
        }
        if let Some((from, to)) = inside(a, d, len, clip) {
            let at = |s: f64| point(px((a[0] + d[0] * s / len) as f32), px((a[1] + d[1] * s / len) as f32));
            let first = ((from + phase) / cycle).floor();
            for k in 0..=((to - from) / cycle).ceil() as u32 {
                let start = (first + f64::from(k)) * cycle - phase;
                let (u, v) = (start.max(0.), (start + dash).min(len));
                if v - u > 1e-3 && u <= to {
                    out.push([at(u), at(v)]);
                }
            }
        }
        phase = (phase + len) % cycle;
    }
    out
}

/// Tutti i trattini in un path solo: uno per trattino costava una dozzina di allocazioni ciascuno, a ogni fotogramma.
fn dash_path(segments: &[[Point<Pixels>; 2]], width: Pixels) -> Option<Path> {
    if segments.is_empty() {
        return None;
    }
    let mut pb = PathBuilder::stroke(width);
    for &[a, b] in segments {
        pb.move_to(a);
        pb.line_to(b);
    }
    pb.build().ok()
}

fn stroke_path(w: &mut Window, poly: &[Point<Pixels>], width: Pixels, color: Hsla) {
    let Some(first) = poly.first() else { return };
    let mut pb = PathBuilder::stroke(width);
    pb.move_to(*first);
    for q in &poly[1..] {
        pb.line_to(*q);
    }
    if let Ok(built) = pb.build() {
        w.paint_path(built, color);
    }
}

fn paint_line(w: &mut Window, clip: Bounds<Pixels>, pts: &[(f64, f64)], line: Stroke, color: Hsla, to_px: &impl Fn(f64, f64) -> Point<Pixels>) {
    let mut run: Vec<Point<Pixels>> = Vec::new();
    let flush = |w: &mut Window, run: &mut Vec<Point<Pixels>>| {
        if line.dashed {
            // Lo spessore sporge dal trattino: quelli appena fuori dal bordo si vedono.
            if let Some(path) = dash_path(&dash_segments(run, clip.dilate(line.width)), line.width) {
                w.paint_path(path, color);
            }
        } else {
            stroke_path(w, run, line.width, color);
        }
        run.clear();
    };
    for &(x, y) in pts {
        let q = to_px(x, y);
        if !drawable(q) {
            flush(w, &mut run);
            continue;
        }
        if line.step && let Some(last) = run.last().copied() {
            run.push(point(q.x, last.y));
        }
        run.push(q);
    }
    flush(w, &mut run);
}


fn paint_cursor(st: &PlotState, h: super::decimate::Nearest, area: Bounds<Pixels>, to_px: &impl Fn(f64, f64) -> Point<Pixels>, ink: &Ink, w: &mut Window, cx: &mut Context<PlotState>) {
    let p = ink.p;
    let c = to_px(h.x, h.y);
    if !drawable(c) {
        return;
    }
    let color = st.series()[h.series].color.unwrap_or_else(|| p.series(h.series));
    w.paint_quad(fill(Bounds::new(point(c.x, area.origin.y), size(px(1.), area.size.height)), p.line_strong));
    let r = px(4.);
    w.paint_quad(quad(Bounds::new(point(c.x - r, c.y - r), size(r * 2., r * 2.)), r, p.float, px(2.), color, BorderStyle::default()));
    let name = st.series()[h.series].name.to_string();
    let lines = [name, format!("x  {}", value_text(h.x, &st.x_unit)), format!("y  {}", value_text(h.y, &st.y_unit))];
    let widest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    let (bw, lh) = (px(widest * f32::from(ink.size) * 0.62 + 20.), ink.size * 1.5);
    let bh = lh * 3. + px(12.);
    let mut ox = c.x + px(12.);
    if ox + bw > area.right() {
        ox = c.x - px(12.) - bw;
    }
    let oy = (c.y - bh * 0.5).clamp(area.origin.y + px(2.), (area.bottom() - bh - px(2.)).max(area.origin.y));
    let bx = Bounds::new(point(ox, oy), size(bw, bh));
    w.paint_quad(quad(bx, px(4.), p.float, px(1.), p.line_strong, BorderStyle::default()));
    for (i, l) in lines.iter().enumerate() {
        let col = if i == 0 { color } else { p.fg };
        text(w, cx, ink, l, point(ox + px(10.), oy + px(6.) + lh * i as f32), col, Align::Left);
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, Pixels, Point, point, px, size};

    use super::{dash_path, dash_segments};

    fn clip() -> Bounds<Pixels> {
        Bounds::new(point(px(0.), px(0.)), size(px(100.), px(100.)))
    }

    #[test]
    fn dashes_alternate() {
        let segs = dash_segments(&[point(px(0.), px(0.)), point(px(25.), px(0.))], clip());
        assert_eq!(segs.len(), 3);
        assert!((f32::from(segs[0][1].x) - 6.).abs() < 1e-3);
        assert!((f32::from(segs[1][0].x) - 10.).abs() < 1e-3);
    }

    #[test]
    fn all_dashes_go_in_one_path_and_none_without_dashes() {
        let segs = dash_segments(&[point(px(0.), px(0.)), point(px(25.), px(0.))], clip());
        assert!(dash_path(&segs, px(1.5)).is_some());
        assert!(dash_path(&[], px(1.5)).is_none());
    }

    /// Una serie tratteggiata molto ingrandita: i trattini fuori dall'area non si costruiscono e la fase non cambia.
    #[test]
    fn dashes_outside_the_clip_are_skipped_in_phase() {
        let line = |x0: f32, x1: f32| -> [Point<Pixels>; 2] { [point(px(x0), px(50.)), point(px(x1), px(50.))] };
        let segs = dash_segments(&line(-1_000_000., 1_000_000.), clip());
        assert!((10..=12).contains(&segs.len()), "{}", segs.len());
        assert!(segs.iter().all(|s| (f32::from(s[0].x) / 10.).fract().abs() < 1e-2), "{segs:?}");
        assert!(dash_segments(&[point(px(-1_000_000.), px(-9.)), point(px(1_000_000.), px(-9.))], clip()).is_empty());
        let bent = dash_segments(&[point(px(-100_004.), px(50.)), point(px(0.), px(50.)), point(px(50.), px(50.))], clip());
        assert!((f32::from(bent.iter().find(|s| f32::from(s[0].x) > 1.).expect("trattino")[0].x) - 6.).abs() < 1e-2, "{bent:?}");
    }

    #[test]
    fn dashes_of_nothing_a_point_or_unusable_coordinates() {
        let a = point(px(1.), px(1.));
        assert!(dash_segments(&[], clip()).is_empty());
        assert!(dash_segments(&[a], clip()).is_empty());
        for bad in [f32::NAN, f32::INFINITY] {
            assert!(dash_segments(&[a, point(px(bad), px(1.))], clip()).is_empty(), "{bad}");
        }
    }
}
