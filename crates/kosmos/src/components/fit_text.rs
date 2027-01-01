//! Testo che sta sempre nel suo riquadro: parte grande, rimpicciolisce finché ci sta e, se è molto lungo, va su più
//! righe. Non si taglia mai e non ha ellissi: per valori (un risultato, una cifra su un tasto) dove ogni carattere conta.

use std::ops::Range;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Ink, Tone, TypeStyled};
use crate::Kosmos;
use crate::inspect::{Inspect, Probe, Role};
use crate::tokens::FIT_TEXT_LINE;

const MAX_LINES: usize = 4;

/// Riempie il riquadro del genitore, che ne decide larghezza e altezza: il corpo è il più grande che ci sta.
///
/// Di norma il testo sta in basso a destra, come un valore su uno schermo; [`centered`](Self::centered) lo mette al centro.
#[derive(IntoElement)]
pub struct FitText {
    text: SharedString,
    id: Option<ElementId>,
    ink: Ink,
    tone: Option<Tone>,
    color: Option<Hsla>,
    max: Option<Pixels>,
    centered: bool,
}

impl FitText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            id: None,
            ink: Ink::Fg,
            tone: None,
            color: None,
            max: None,
            centered: false,
        }
    }

    /// Nodo dell'ispettore con questo id e il testo intero.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }

    /// Colore di stato al posto del tono.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// Corpo massimo; senza, lo decide solo l'altezza del riquadro.
    pub fn max(mut self, size: Pixels) -> Self {
        self.max = Some(size);
        self
    }

    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }

    pub(crate) fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

/// Spezza i caratteri, di larghezza nota, in righe larghe al più `avail`; si va a capo di preferenza dopo uno spazio o
/// un operatore. Un carattere più largo di `avail` sta da solo.
fn split(chars: &[(char, f32)], avail: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let (mut start, mut width, mut cut) = (0, 0.0, None);
    let mut i = 0;
    while i < chars.len() {
        let (c, w) = chars[i];
        if i > start && width + w > avail {
            let end = cut.filter(|&e| e > start).unwrap_or(i);
            lines.push(start..end);
            (start, width, cut, i) = (end, 0.0, None, end);
            continue;
        }
        width += w;
        if matches!(c, ' ' | '+' | '−' | '-' | '×' | '÷') {
            cut = Some(i + 1);
        }
        i += 1;
    }
    lines.push(start..chars.len());
    lines
}

/// Il corpo più grande, fra una e [`MAX_LINES`] righe, per un testo largo `em` volte il corpo.
fn size_for(em: f32, width: f32, height: f32, max: f32) -> f32 {
    (1..=MAX_LINES)
        .map(|n| {
            let lines = n as f32;
            // Con più righe resta un margine: l'a capo non riempie ogni riga fino in fondo.
            let room = if n == 1 { width } else { width * lines * 0.85 };
            max.min(height / (lines * FIT_TEXT_LINE)).min(room / em.max(0.01))
        })
        .fold(1.0, f32::max)
}

fn shape(window: &Window, text: SharedString, size: Pixels, color: Hsla) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: window.text_style().font(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().shape_line(text, size, &[run], None)
}

impl RenderOnce for FitText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let color = self
            .color
            .or_else(|| self.tone.map(|t| t.color(&p)))
            .or_else(|| self.ink.color(&p))
            .unwrap_or(p.fg);
        let (text, max, centered) = (self.text, self.max, self.centered);
        let probed = text.clone();
        let painted = canvas(
            move |bounds, window, _| {
                let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                let max = max.map_or(height / FIT_TEXT_LINE, f32::from).max(1.);
                let full = shape(window, text.clone(), px(max), color);
                let mut size = size_for(f32::from(full.width) / max, width, height, max);
                loop {
                    let chars: Vec<(char, f32)> = text
                        .char_indices()
                        .map(|(at, c)| {
                            let one = SharedString::from(text[at..at + c.len_utf8()].to_owned());
                            (c, f32::from(shape(window, one, px(size), color).width))
                        })
                        .collect();
                    let lines = split(&chars, width);
                    if lines.len() as f32 * size * FIT_TEXT_LINE <= height + 0.5 || size <= 4. {
                        let bytes: Vec<usize> = text
                            .char_indices()
                            .map(|(at, _)| at)
                            .chain([text.len()])
                            .collect();
                        let shaped: Vec<ShapedLine> = lines
                            .into_iter()
                            .map(|r| {
                                let line = text[bytes[r.start]..bytes[r.end]].to_owned();
                                shape(window, line.into(), px(size), color)
                            })
                            .collect();
                        return (shaped, px(size * FIT_TEXT_LINE));
                    }
                    size *= 0.9;
                }
            },
            move |bounds, (lines, line_height), window, cx| {
                let free = bounds.size.height - line_height * lines.len() as f32;
                let mut y = bounds.top() + if centered { free / 2. } else { free };
                for line in lines {
                    let free = bounds.size.width - line.width;
                    let x = bounds.left() + if centered { free / 2. } else { free };
                    let _ = line.paint(point(x, y), line_height, TextAlign::Left, None, window, cx);
                    y += line_height;
                }
            },
        )
        .size_full();
        let id = self.id;
        div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .tabular()
            .font_weight(k.theme.controls.strong_weight)
            .child(painted)
            .probe(move || {
                let probe = Probe::new(Role::Pill).text(probed);
                match &id {
                    Some(id) => probe.id(id),
                    None => probe,
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{size_for, split};

    fn chars(s: &str) -> Vec<(char, f32)> {
        s.chars().map(|c| (c, 10.)).collect()
    }

    #[test]
    fn splits_after_an_operator_and_loses_nothing() {
        let lines = split(&chars("123+456+789"), 50.);
        assert_eq!(lines, [0..4, 4..8, 8..11]);
        assert_eq!(split(&chars("1234567"), 30.), [0..3, 3..6, 6..7]);
        assert_eq!(split(&chars("12"), 1.), [0..1, 1..2]);
    }

    #[test]
    fn size_follows_height_then_width_then_lines() {
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        // Corto: decide l'altezza (o il massimo).
        assert!(close(size_for(1., 400., 120., 200.), 100.));
        assert!(close(size_for(1., 400., 120., 44.), 44.));
        // Lungo: rimpicciolisce sulla larghezza.
        assert!(close(size_for(10., 400., 60., 200.), 40.));
        // Molto lungo: due righe più grandi di una sola.
        assert!(size_for(40., 400., 120., 200.) > 400. / 40.);
    }
}
