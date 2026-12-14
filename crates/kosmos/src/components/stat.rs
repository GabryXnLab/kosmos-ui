use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{Kosmos, TypeStyled};

/// Numero grande con didascalia sotto: una statistica nell'intestazione di una card («12 | giorni di fila»).
#[derive(IntoElement)]
pub struct Stat {
    value: SharedString,
    caption: SharedString,
}

impl Stat {
    pub fn new(value: impl Into<SharedString>, caption: impl Into<SharedString>) -> Self {
        Self { value: value.into(), caption: caption.into() }
    }
}

impl RenderOnce for Stat {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, ty) = (*k.palette(), k.theme.type_scale);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(sp.s0_5)
            .child(div().type_style(ty.title, None).tabular().text_color(p.fg).whitespace_nowrap().child(self.value))
            .child(div().type_style(ty.small, None).text_color(p.fg3).whitespace_nowrap().child(self.caption))
    }
}

/// Riga di [`Stat`] distanziate (22 px), che va a capo solo se non ci stanno: da usare come `.action(..)` di una sezione.
#[derive(IntoElement, Default)]
pub struct StatRow {
    stats: Vec<AnyElement>,
}

impl StatRow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn stat(mut self, s: Stat) -> Self {
        self.stats.push(s.into_any_element());
        self
    }
}

impl RenderOnce for StatRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        div().flex().flex_wrap().gap_x(sp.s6).gap_y(sp.s2).children(self.stats)
    }
}
