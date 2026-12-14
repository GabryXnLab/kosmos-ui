//! `Measure` vera sul sistema di testo di GPUI, e pittura del testo con gli stessi font e le stesse dimensioni: ciò che il
//! layout misura è ciò che `paint` disegna (regola 1 del piano §2.3: un font per ruolo grammaticale).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::*;

use super::layout::{GlyphStyle, Measure};

/// Font per ruolo. Le variabili sono nel corsivo STIX Two Text (OFL 1.1, incorporato da `register_fonts`); senza il font
/// registrato (test, app che non chiama `register_fonts`) GPUI ripiega sul font di sistema.
fn role_font(ui: &'static str, style: GlyphStyle) -> Font {
    let f = font(ui);
    match style {
        GlyphStyle::Variable => Font { style: FontStyle::Italic, ..font(crate::fonts::MATH_ITALIC) },
        GlyphStyle::Function => Font { weight: FontWeight::MEDIUM, ..f },
        _ => f,
    }
}

fn role_scale(style: GlyphStyle) -> f32 {
    match style {
        GlyphStyle::Variable => 1.12,
        GlyphStyle::Function => 0.98,
        _ => 1.,
    }
}

/// Il segno meno è sempre U+2212 (regola 1).
pub(super) fn display_char(c: char) -> char {
    if c == '-' { '−' } else { c }
}

pub(super) struct TextMeasure {
    sys: Rc<WindowTextSystem>,
    ui: &'static str,
    widths: RefCell<HashMap<(char, u8, u32), f32>>,
}

fn style_key(s: GlyphStyle) -> u8 {
    s as u8
}

impl TextMeasure {
    pub(super) fn new(sys: &Rc<WindowTextSystem>, ui: &'static str) -> Self {
        Self { sys: sys.clone(), ui, widths: RefCell::new(HashMap::new()) }
    }

    fn shape(&self, text: &str, style: GlyphStyle, size: f32, color: Hsla) -> ShapedLine {
        let run = TextRun { len: text.len(), font: role_font(self.ui, style), color, background_color: None, underline: None, strikethrough: None };
        self.sys.shape_line(text.to_string().into(), px(size * role_scale(style)), &[run], None)
    }

    /// Scrive `text` con la linea di base in `baseline` e il bordo sinistro in `x`; restituisce la larghezza.
    pub(super) fn paint(&self, window: &mut Window, cx: &mut App, text: &str, (style, size): (GlyphStyle, f32), (x, baseline): (f32, f32), color: Hsla) -> f32 {
        let line = self.shape(text, style, size, color);
        let id = self.sys.resolve_font(&role_font(self.ui, style));
        let gs = px(size * role_scale(style));
        let (asc, desc) = (self.sys.ascent(id, gs), self.sys.descent(id, gs));
        let _ = line.paint(point(px(x), px(baseline) - asc), asc + desc.abs(), TextAlign::Left, None, window, cx);
        f32::from(line.width)
    }
}

impl Measure for TextMeasure {
    fn advance(&self, c: char, style: GlyphStyle, size: f32) -> f32 {
        let key = (display_char(c), style_key(style), size.to_bits());
        if let Some(w) = self.widths.borrow().get(&key) {
            return *w;
        }
        let w = f32::from(self.shape(&key.0.to_string(), style, size, Hsla::default()).width);
        self.widths.borrow_mut().insert(key, w);
        w
    }

    fn line(&self, size: f32) -> (f32, f32) {
        let id = self.sys.resolve_font(&role_font(self.ui, GlyphStyle::Symbol));
        (f32::from(self.sys.ascent(id, px(size))), f32::from(self.sys.descent(id, px(size))).abs())
    }
}
