use gpui_kit::*;
use crate::TypeStyled;

use super::{Kbd, OverlayCard};
use crate::Kosmos;

struct Tip {
    text: SharedString,
    shortcut: Option<SharedString>,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        // Spazi in px e non in rem: la Root di gpui-component di Riftgate porta il rem a 13 px.
        let card = OverlayCard::new()
            .compact()
            .child(div().flex().items_center().gap(sp.s2).type_style(k.theme.type_scale.small, None).text_color(p.fg).child(self.text.clone()).children(self.shortcut.clone().map(Kbd::new)));
        div().ml(sp.s2).mt(sp.s2).child(card)
    }
}

/// Costruttore da passare a `.tooltip(...)` di un elemento con id.
pub fn tooltip(text: impl Into<SharedString>, shortcut: Option<&str>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (text, shortcut) = (text.into(), shortcut.map(|s| SharedString::from(s.to_owned())));
    move |_, cx| cx.new(|_| Tip { text: text.clone(), shortcut: shortcut.clone() }).into()
}
