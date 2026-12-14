use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Elevation, Kosmos};

/// Superficie di ciò che galleggia sopra la pagina (HoverCard, Popover, tooltip): livello `float`, bordo, filo di luce
/// in alto dove il tema lo ha, ombra `Elevation::Float`. Il raggio è quello del livello; lo spazio interno è
/// `r_md` (concentrico: contenuto annidato = raggio meno questo margine).
#[derive(IntoElement)]
pub struct OverlayCard {
    children: Vec<AnyElement>,
    compact: bool,
}

impl OverlayCard {
    pub fn new() -> Self {
        Self { children: Vec::new(), compact: false }
    }

    /// Versione piccola, per una riga di testo (il tooltip).
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
}

impl Default for OverlayCard {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for OverlayCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for OverlayCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let radius = if self.compact { s.r_sm } else { s.r_md };
        let el = div()
            .relative()
            .rounded(radius)
            .bg(p.float)
            .border_1()
            .border_color(p.line_strong)
            .shadow(p.shadow(Elevation::Float, true));
        let el = if self.compact { el.px(sp.s2).py(sp.s1) } else { el.p(sp.s3) };
        el.when(p.top_highlight.a > 0., |d| {
            d.child(div().absolute().top_0().left(radius).right(radius).h(s.hairline).bg(p.top_highlight))
        })
        .children(self.children)
    }
}
