use gpui_kit::prelude::*;
use gpui_kit::*;

use super::SectionLabel;
use crate::Kosmos;

/// Righe (`ListRow`) dentro un unico riquadro `surface` con bordo `line`, e l'etichetta di sezione sopra.
#[derive(IntoElement)]
pub struct Group {
    label: SharedString,
    children: Vec<AnyElement>,
}

impl Group {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into(), children: Vec::new() }
    }
}

impl ParentElement for Group {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Group {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        div()
            .flex()
            .flex_col()
            .gap(sp.s2)
            .child(SectionLabel::new(self.label))
            .child(div().rounded(s.r_lg).overflow_hidden().bg(p.surface).border_1().border_color(p.line).children(self.children))
    }
}
