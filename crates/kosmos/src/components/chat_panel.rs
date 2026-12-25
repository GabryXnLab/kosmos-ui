use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Callout, Composer, IconName, IconTile, Pill, ScrollArea, TileSize};
use crate::{Kosmos, Labels, TypeStyled};

/// Pannello di conversazione: intestazione (icona, titolo, sessione, azioni), chip di contesto «sta guardando: …»,
/// messaggi che scorrono (di solito [`super::ChatMessage`]), avviso facoltativo e [`Composer`] in fondo. Non possiede
/// lo stato: la vista dà i messaggi e il composer; per stare in coda ai messaggi passa il suo `ScrollHandle` e chiama
/// `scroll_to_bottom()` quando ne arriva uno. Vive di solito dentro un [`crate::SideDock`].
#[derive(IntoElement)]
pub struct ChatPanel {
    id: ElementId,
    title: SharedString,
    session: Option<SharedString>,
    actions: Vec<AnyElement>,
    context: Vec<SharedString>,
    messages: Vec<AnyElement>,
    empty: Option<AnyElement>,
    notice: Option<SharedString>,
    composer: Option<Composer>,
    scroll: Option<ScrollHandle>,
}

impl ChatPanel {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), session: None, actions: Vec::new(), context: Vec::new(), messages: Vec::new(), empty: None, notice: None, composer: None, scroll: None }
    }

    /// Nome della sessione accanto al titolo, in tono attenuato.
    pub fn session(mut self, s: impl Into<SharedString>) -> Self {
        self.session = Some(s.into());
        self
    }

    /// Azione a destra dell'intestazione (nuova chat, chiudi); ripetibile.
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }

    /// Cosa sta guardando l'utente, in chip sotto l'intestazione: arriva al tutor come contesto. Ripetibile.
    pub fn context(mut self, c: impl Into<SharedString>) -> Self {
        self.context.push(c.into());
        self
    }

    pub fn message(mut self, m: impl IntoElement) -> Self {
        self.messages.push(m.into_any_element());
        self
    }

    pub fn messages(mut self, m: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.messages.extend(m.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Cosa si vede finché non ci sono messaggi (suggerimenti di partenza).
    pub fn empty(mut self, e: impl IntoElement) -> Self {
        self.empty = Some(e.into_any_element());
        self
    }

    /// Avviso sopra il composer (es. «chiedere vale come aiuto»).
    pub fn notice(mut self, n: impl Into<SharedString>) -> Self {
        self.notice = Some(n.into());
        self
    }

    pub fn composer(mut self, c: Composer) -> Self {
        self.composer = Some(c);
        self
    }

    /// Handle dello scorrimento dei messaggi, per seguire l'ultimo.
    pub fn scroll_handle(mut self, h: &ScrollHandle) -> Self {
        self.scroll = Some(h.clone());
        self
    }
}

impl RenderOnce for ChatPanel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, sp, s) = (*k.palette(), k.theme.space, k.theme.shape);
        let watching = Labels::get(cx).chat.watching.clone();
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(sp.s2)
            .h(s.control_h_lg)
            .px(sp.s3)
            .child(IconTile::new(IconName::Sparkles).size(TileSize::Xs))
            .child(div().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::SEMIBOLD).child(self.title))
            .children(self.session.map(|t| div().flex_1().min_w_0().truncate().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(crate::inspect::text(format!("· {t}")))))
            .child(div().flex_1())
            .children(self.actions);
        let context = (!self.context.is_empty()).then(|| {
            div().flex().flex_none().flex_wrap().items_center().gap(sp.s1_5).px(sp.s3).pb(sp.s2)
                .child(div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).child(watching))
                .children(self.context.into_iter().map(|c| Pill::new(c).icon(IconName::Eye)))
        });
        let list = if self.messages.is_empty() {
            self.empty.map(|e| div().flex().flex_col().p(sp.s3).child(e).into_any_element())
        } else {
            Some(div().flex().flex_col().gap(sp.s3).p(sp.s3).children(self.messages).into_any_element())
        };
        let mut area = ScrollArea::new(self.id.clone()).flex_1().min_h_0().children(list);
        if let Some(h) = &self.scroll {
            area = area.handle(h);
        }
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .bg(p.bg)
            .text_color(p.fg)
            .child(header)
            .children(context)
            .child(area)
            .children(self.notice.map(|n| div().flex_none().px(sp.s3).pb(sp.s2).child(Callout::warning(n))))
            .children(self.composer.map(|c| div().flex_none().p(sp.s3).child(c)))
    }
}
