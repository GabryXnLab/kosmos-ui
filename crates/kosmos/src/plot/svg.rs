//! Esportazione vettoriale: stesso disegno del grafico a schermo, colori dalla palette passata.

use std::fmt::Write;

use gpui_kit::{Hsla, Rgba};

use super::decimate::decimate_minmax;
use super::series::{MARGIN_BOTTOM, MARGIN_LEFT, MARGIN_RIGHT, MARGIN_TOP, Range, Series, SeriesStyle};
use super::ticks::{format_tick, nice_ticks, tick_step};
use crate::Palette;

fn hex(c: Hsla) -> (String, f32) {
    let c = Rgba::from(c);
    let b = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    (format!("#{:02x}{:02x}{:02x}", b(c.r), b(c.g), b(c.b)), c.a)
}

fn fill(c: Hsla) -> String {
    let (h, a) = hex(c);
    format!("fill=\"{h}\" fill-opacity=\"{a:.3}\"")
}

fn stroke(c: Hsla) -> String {
    let (h, a) = hex(c);
    format!("stroke=\"{h}\" stroke-opacity=\"{a:.3}\"")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// SVG del grafico: sfondo, griglia, assi con tacche ed etichette, serie visibili (decimate alla larghezza),
/// legenda. `labels` = etichette di (x, y), anche vuote. Le serie nascoste (`hidden`) non compaiono.
pub fn to_svg(series: &[Series], hidden: &[bool], ranges: (Range, Range), labels: (&str, &str), size: (f64, f64), p: &Palette) -> String {
    let (w, h) = size;
    let (l, t) = (MARGIN_LEFT as f64, MARGIN_TOP as f64);
    let (pw, ph) = ((w - l - MARGIN_RIGHT as f64).max(1.), (h - t - MARGIN_BOTTOM as f64).max(1.));
    let ((x0, x1), (y0, y1)) = ranges;
    let sx = |x: f64| l + (x - x0) / (x1 - x0) * pw;
    let sy = |y: f64| t + ph - (y - y0) / (y1 - y0) * ph;
    let mut o = String::with_capacity(4096);
    let font = "font-family=\"monospace\" font-size=\"11\"";
    let _ = write!(o, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">");
    let _ = write!(o, "<rect width=\"{w}\" height=\"{h}\" {}/>", fill(p.desk));
    let _ = write!(o, "<defs><clipPath id=\"area\"><rect x=\"{l}\" y=\"{t}\" width=\"{pw}\" height=\"{ph}\"/></clipPath></defs>");
    let (xt, yt) = (nice_ticks(x0, x1, (pw / 80.) as usize + 1), nice_ticks(y0, y1, (ph / 44.) as usize + 1));
    let (xs, ys) = (tick_step(&xt), tick_step(&yt));
    for &v in &xt {
        let x = sx(v);
        if !x.is_finite() {
            continue;
        }
        let _ = write!(o, "<line x1=\"{x:.2}\" y1=\"{t}\" x2=\"{x:.2}\" y2=\"{:.2}\" {} stroke-width=\"1\"/>", t + ph, stroke(p.line));
        let _ = write!(o, "<text x=\"{x:.2}\" y=\"{:.2}\" text-anchor=\"middle\" {font} {}>{}</text>", t + ph + 16., fill(p.fg3), format_tick(v, xs));
    }
    for &v in &yt {
        let y = sy(v);
        if !y.is_finite() {
            continue;
        }
        let _ = write!(o, "<line x1=\"{l}\" y1=\"{y:.2}\" x2=\"{:.2}\" y2=\"{y:.2}\" {} stroke-width=\"1\"/>", l + pw, stroke(p.line));
        let _ = write!(o, "<text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"end\" {font} {}>{}</text>", l - 6., y + 4., fill(p.fg3), format_tick(v, ys));
    }
    let _ = write!(o, "<rect x=\"{l}\" y=\"{t}\" width=\"{pw}\" height=\"{ph}\" fill=\"none\" {} stroke-width=\"1\"/>", stroke(p.line_strong));
    if !labels.0.is_empty() {
        let _ = write!(o, "<text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" {font} {}>{}</text>", l + pw / 2., h - 4., fill(p.fg2), esc(labels.0));
    }
    if !labels.1.is_empty() {
        let _ = write!(o, "<text transform=\"translate(12 {:.2}) rotate(-90)\" text-anchor=\"middle\" {font} {}>{}</text>", t + ph / 2., fill(p.fg2), esc(labels.1));
    }
    o.push_str("<g clip-path=\"url(#area)\">");
    for (i, s) in series.iter().enumerate().filter(|(i, _)| !hidden.get(*i).copied().unwrap_or(false)) {
        let n = s.len();
        let pts = decimate_minmax(&s.xs[..n], &s.ys[..n], (x0, x1), pw as usize);
        let color = s.color.unwrap_or_else(|| p.series(i));
        match s.style {
            SeriesStyle::Scatter => {
                for (x, y) in pts.iter().map(|&(x, y)| (sx(x), sy(y))).filter(|q| q.0.is_finite() && q.1.is_finite()) {
                    let _ = write!(o, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"2.5\" {}/>", fill(color));
                }
            }
            style => {
                let mut d = String::new();
                let mut pen: Option<(f64, f64)> = None;
                for &(x, y) in &pts {
                    let (px, py) = (sx(x), sy(y));
                    if !px.is_finite() || !py.is_finite() {
                        pen = None;
                        continue;
                    }
                    match (pen, style) {
                        (None, _) => {
                            let _ = write!(d, "M{px:.2} {py:.2}");
                        }
                        (Some((_, oy)), SeriesStyle::Step) => {
                            let _ = write!(d, "L{px:.2} {oy:.2}L{px:.2} {py:.2}");
                        }
                        (Some(_), _) => {
                            let _ = write!(d, "L{px:.2} {py:.2}");
                        }
                    }
                    pen = Some((px, py));
                }
                if !d.is_empty() {
                    let _ = write!(o, "<path d=\"{d}\" fill=\"none\" {} stroke-width=\"1.5\" stroke-linejoin=\"round\"/>", stroke(color));
                }
            }
        }
    }
    o.push_str("</g>");
    let mut ly = t + 14.;
    for (i, s) in series.iter().enumerate().filter(|(i, _)| !hidden.get(*i).copied().unwrap_or(false)) {
        let _ = write!(o, "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"10\" height=\"3\" {}/>", l + 10., ly - 7., fill(p.series(i)));
        let _ = write!(o, "<text x=\"{:.2}\" y=\"{ly:.2}\" {font} {}>{}</text>", l + 26., fill(p.fg2), esc(&s.name));
        ly += 16.;
    }
    o.push_str("</svg>");
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets;

    fn sample() -> (Vec<Series>, Palette) {
        let xs: Vec<f64> = (0..200).map(|i| i as f64).collect();
        let ys: Vec<f64> = xs.iter().map(|x| (x * 0.1).sin()).collect();
        let k = presets::athena();
        (vec![Series::new("seno <a&b>", xs.clone(), ys.clone()), Series::new("punti", xs, ys).style(SeriesStyle::Scatter)], k.dark)
    }

    #[test]
    fn svg_has_structure_and_escapes() {
        let (s, p) = sample();
        let out = to_svg(&s, &[false, false], ((0., 200.), (-1.1, 1.1)), ("t [s]", "v"), (640., 360.), &p);
        assert!(out.starts_with("<svg") && out.ends_with("</svg>"));
        assert!(out.contains("<path") && out.contains("<circle") && out.contains("clipPath"));
        assert!(out.contains("seno &lt;a&amp;b&gt;") && !out.contains("<a&b>"));
        assert!(out.contains("t [s]") && out.contains("rotate(-90)"));
    }

    #[test]
    fn svg_hidden_series_not_drawn_and_colors_from_palette() {
        let (s, p) = sample();
        let out = to_svg(&s, &[false, true], ((0., 200.), (-1.1, 1.1)), ("", ""), (320., 200.), &p);
        assert!(!out.contains("<circle") && !out.contains("punti"));
        assert!(out.contains(&hex(p.series(0)).0));
    }

    #[test]
    fn svg_never_writes_non_finite_coordinates() {
        let (s, p) = sample();
        let nan = f64::NAN;
        for ranges in [((1., 1.), (0., 1.)), ((0., 200.), (2., 2.)), ((nan, 1.), (0., f64::INFINITY))] {
            let out = to_svg(&s, &[false, false], ranges, ("", ""), (320., 200.), &p);
            assert!(!out.contains("NaN") && !out.contains("inf"), "{ranges:?}: {out}");
        }
    }

    #[test]
    fn svg_breaks_line_at_nan() {
        let xs = vec![0., 1., 2., 3.];
        let ys = vec![0., 1., f64::NAN, 3.];
        let (_, p) = sample();
        let out = to_svg(&[Series::new("a", xs, ys)], &[false], ((0., 3.), (0., 3.)), ("", ""), (400., 300.), &p);
        assert_eq!(out.matches('M').count(), 2, "{out}");
    }
}
