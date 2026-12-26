use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{ListRow, SectionLabel};
use crate::{Kosmos, ListRowStyle};

/// Righe (`ListRow`) dentro un unico riquadro `surface` con bordo `line`, con l'etichetta di sezione sopra
/// ([`Group::new`]) o senza ([`Group::plain`]). Le righe date con [`Group::row`] stanno a filo del riquadro,
/// separate da un filetto.
#[derive(IntoElement)]
pub struct Group {
    label: Option<SharedString>,
    items: Vec<Item>,
}

enum Item {
    Row(Box<ListRow>),
    Other(AnyElement),
}

impl Group {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: Some(label.into()), items: Vec::new() }
    }

    /// Il riquadro senza etichetta di sezione.
    pub fn plain() -> Self {
        Self { label: None, items: Vec::new() }
    }

    /// Una riga a filo: filetto sopra (non sulla prima) e angoli del riquadro solo alle estremità.
    pub fn row(mut self, row: ListRow) -> Self {
        self.items.push(Item::Row(Box::new(row)));
        self
    }
}

impl ParentElement for Group {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(elements.into_iter().map(Item::Other));
    }
}

impl RenderOnce for Group {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        // Nel registro la riga ha già il suo filetto sotto.
        let divide = k.theme.controls.list_row != ListRowStyle::Ledger;
        let inner = s.r_lg - s.hairline;
        let last = self.items.len().saturating_sub(1);
        let children = self.items.into_iter().enumerate().map(move |(i, item)| match item {
            Item::Other(el) => el,
            Item::Row(row) => {
                let end = |at_end: bool| if at_end { inner } else { Pixels::ZERO };
                div()
                    .when(divide && i > 0, |d| d.border_t_1().border_color(p.line))
                    .child(row.flush(end(i == 0), end(i == last)))
                    .into_any_element()
            }
        });
        div()
            .flex()
            .flex_col()
            .gap(sp.s2)
            .when_some(self.label, |d, label| d.child(SectionLabel::new(label)))
            .child(div().rounded(s.r_lg).overflow_hidden().bg(p.surface).border_1().border_color(p.line).children(children))
    }
}
