use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;

/// Sottotitolo di sezione dentro una card o un pannello: una scala sotto [`SectionHeader`](crate::SectionHeader),
/// semibold in `fg2`, su una riga che si tronca con «…». Accetta gli stili di layout di `div` (`.flex_1()`, `.mb_2()`).
#[derive(IntoElement)]
pub struct Subhead {
    text: SharedString,
    style: StyleRefinement,
}

impl Subhead {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into(), style: StyleRefinement::default() }
    }
}

impl Styled for Subhead {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Subhead {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let mut d = div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().text_color(p.fg2).font_weight(FontWeight::SEMIBOLD).child(crate::inspect::text(self.text));
        d.style().refine(&self.style);
        d
    }
}
