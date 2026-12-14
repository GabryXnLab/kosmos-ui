use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, TypeStyled};

/// Tasto o scorciatoia in mono.
#[derive(IntoElement)]
pub struct Kbd(SharedString, bool);

impl Kbd {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into(), false)
    }

    /// Keycap rettangolare (altezza e raggio dalla scala tipografica e dallo spazio del tema): il suggerimento della scorciatoia in un campo di ricerca.
    pub fn keycap(mut self) -> Self {
        self.1 = true;
        self
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, c, ty) = (*k.palette(), k.theme.controls, k.theme.type_scale);
        let cap = self.1;
        div()
            .flex_none()
            .when(cap, |d| d.flex().items_center().h(ty.eyebrow.line_height + sp.s1_5).px(sp.s2).rounded(sp.s1_5).font_weight(FontWeight::MEDIUM))
            .when(!cap, |d| d.px(sp.s1_5).py(sp.s0_5).rounded(k.theme.shape.r_xs))
            .bg(if cap { keycap_fill(&p) } else { c.kbd_bg.color(&p) })
            .border_1()
            .border_color(p.line_strong)
            .font_family(k.theme.fonts.mono)
            .type_style(ty.small, Some(ty.eyebrow.size))
            .text_color(p.fg2)
            .child(self.0)
    }
}

/// Fondo del keycap: velo di `fg` e non un livello di superficie, così si stacca da `bg`, `surface` e `raised` nei due temi.
fn keycap_fill(p: &crate::tokens::Palette) -> Hsla {
    p.fg.opacity(if p.dark { 0.10 } else { 0.07 })
}

#[cfg(test)]
mod tests {
    use super::keycap_fill;
    use crate::presets::{athena, riftgate_mono};

    #[test]
    fn keycap_fill_is_a_translucent_veil_in_every_theme() {
        for t in [athena(), riftgate_mono()] {
            for p in [t.light, t.dark] {
                let f = keycap_fill(&p);
                assert!(f.a > 0.05 && f.a < 0.15);
                assert_eq!(f.h, p.fg.h);
            }
        }
    }
}
