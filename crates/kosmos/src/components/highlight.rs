use crate::tokens::mix;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;

/// Intervalli (byte) utilizzabili: dentro il testo, su confini di carattere, in ordine e disgiunti.
/// Un intervallo storto si scarta: chi li produce (un indice di ricerca) non deve poter far cadere il disegno.
pub fn clean_marks(text: &str, marks: &[(u32, u32)]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut end = 0;
    for &(a, b) in marks {
        let (a, b) = (a as usize, b as usize);
        if a < b && a >= end && b <= text.len() && text.is_char_boundary(a) && text.is_char_boundary(b) {
            out.push((a, b));
            end = b;
        }
    }
    out
}

/// Testo con le parti trovate (intervalli di byte, come negli snippet di FTS) in grassetto e colore d'accento.
/// Eredita colore e corpo del contenitore.
#[derive(IntoElement)]
pub struct MarkedText {
    text: SharedString,
    marks: Vec<(u32, u32)>,
}

impl MarkedText {
    pub fn new(text: impl Into<SharedString>, marks: &[(u32, u32)]) -> Self {
        Self { text: text.into(), marks: marks.to_vec() }
    }
}

impl RenderOnce for MarkedText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = HighlightStyle { color: Some(Kosmos::get(cx).palette().accent), font_weight: Some(FontWeight::BOLD), ..Default::default() };
        let highlights = clean_marks(&self.text, &self.marks).into_iter().map(|(a, b)| (a..b, style)).collect::<Vec<_>>();
        crate::inspect::styled(self.text.clone(), StyledText::new(self.text).with_highlights(highlights))
    }
}

/// Rettangolo evidenziato sopra un'immagine (la regione citata di una fonte): coordinate normalizzate 0..1 con
/// origine in alto a sinistra, da mettere in un contenitore `relative()` che ha la stessa forma dell'immagine.
#[derive(IntoElement)]
pub struct RegionHighlight {
    rect: (f32, f32, f32, f32),
}

impl RegionHighlight {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        Self { rect: (x0, y0, x1, y1) }
    }
}

impl RenderOnce for RegionHighlight {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (x0, y0, x1, y1) = self.rect;
        div()
            .absolute()
            .left(relative(x0))
            .top(relative(y0))
            .w(relative((x1 - x0).max(0.)))
            .h(relative((y1 - y0).max(0.)))
            .bg(mix(k.palette().surface, k.palette().accent, 0.28))
            .border_1()
            .border_color(k.palette().accent)
            .rounded(k.theme.shape.r_sm)
    }
}

#[cfg(test)]
mod tests {
    use super::clean_marks;

    #[test]
    fn intervalli_storti_si_scartano() {
        // 'ò' occupa 2 byte: 2..3 cade a metà del carattere.
        assert_eq!(clean_marks("così è", &[(0, 3), (2, 3), (3, 5), (4, 5), (5, 99)]), vec![(0, 3), (3, 5)]);
        assert_eq!(clean_marks("abc", &[(2, 3), (0, 1)]), vec![(2, 3)]);
        assert!(clean_marks("abc", &[(1, 1)]).is_empty());
    }
}
