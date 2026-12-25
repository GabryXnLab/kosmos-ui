//! Layout animato (P-12): `Collapsible` e `Accordion` sopra `Collapsible` di gpui-base con `reveal` 0-1 (GB
//! collapsible.rs:43). L'altezza segue l'apertura in `Motion::base`, interrompibile; con il movimento ridotto salta
//! al valore finale. Il contenuto resta montato solo mentre si vede o si muove: chiuso e fermo non costa layout.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{eased_level, mix};
use crate::inspect::Role;
use crate::{Easing, IconName, IconSource, Kosmos, TypeStyled};

/// Regione che si apre e si chiude in altezza. Lo stato `open` è dell'app (controllato); il componente anima solo.
///
/// ```ignore
/// Collapsible::new("dettagli", self.open).child(intestazione).content(corpo)
/// ```
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    open: bool,
    children: Vec<AnyElement>,
    content: Option<AnyElement>,
}

impl Collapsible {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self { id: id.into(), open, children: Vec::new(), content: None }
    }

    /// Ciò che si apre e si chiude; i figli (`child`) restano sempre visibili sopra.
    pub fn content(mut self, c: impl IntoElement) -> Self {
        self.content = Some(c.into_any_element());
        self
    }
}

impl ParentElement for Collapsible {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Apertura 0-1 della regione `id`: `Motion::base`, `EaseInOut` (si sposta restando visibile).
pub(crate) fn reveal_level(id: &ElementId, open: bool, window: &mut Window, cx: &mut App) -> f32 {
    let m = Kosmos::get(cx).theme.motion;
    eased_level(id, "reveal", if open { 1. } else { 0. }, m.base, Easing::EaseInOut, window, cx)
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let level = reveal_level(&self.id, self.open, window, cx);
        let base = gpui_kit::base::Collapsible::new().open(self.open).w_full().flex().flex_col().items_start().children(self.children);
        match self.content {
            // Chiuso e fermo: niente contenuto (né layout né fermate di Tab nascoste).
            Some(c) if level > 0. || self.open => base.content(c).reveal(ElementId::NamedChild(self.id.into(), "body".into()), level),
            _ => base,
        }
    }
}

/// Voce di un [`Accordion`]: titolo, apertura e contenuto.
pub struct AccordionItem {
    key: SharedString,
    title: SharedString,
    open: bool,
    content: Option<AnyElement>,
}

impl AccordionItem {
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>, open: bool) -> Self {
        Self { key: key.into(), title: title.into(), open, content: None }
    }

    pub fn content(mut self, c: impl IntoElement) -> Self {
        self.content = Some(c.into_any_element());
        self
    }
}

type OnToggle = Box<dyn Fn(&SharedString, bool, &mut Window, &mut App)>;

/// Elenco di sezioni a fisarmonica: intestazione (Invio, Spazio o clic) con la freccia che ruota, corpo che si apre in
/// altezza. Le aperture sono dell'app (`on_toggle(chiave, aperta)`): una alla volta o più insieme lo decide lei.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<AccordionItem>,
    on_toggle: Option<std::rc::Rc<OnToggle>>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), items: Vec::new(), on_toggle: None }
    }

    pub fn item(mut self, it: AccordionItem) -> Self {
        self.items.push(it);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&SharedString, bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(std::rc::Rc::new(Box::new(f)));
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, ty) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.type_scale);
        let n = self.items.len();
        let mut list = div().flex().flex_col().w_full().rounded(s.r_md).border_1().border_color(p.line).bg(p.surface).overflow_hidden();
        for (i, it) in self.items.into_iter().enumerate() {
            let rid = ElementId::NamedChild(self.id.clone().into(), it.key.clone());
            let level = reveal_level(&rid, it.open, window, cx);
            let on_toggle = self.on_toggle.clone();
            let (key, open) = (it.key.clone(), it.open);
            let activate: super::OnClick = Box::new(move |_, w, cx| {
                if let Some(f) = &on_toggle {
                    f(&key, !open, w, cx);
                }
            });
            let title = it.title.clone();
            let header = Control::new(ElementId::NamedChild(rid.clone().into(), "head".into()), it.title, Role::Button)
                .checked(open)
                .activate(Some(activate))
                .ring_inside(Pixels::ZERO)
                .build(Pixels::ZERO, window, cx, move |lv, d| {
                    d.w_full()
                        .flex()
                        .items_center()
                        .justify_start()
                        .gap(sp.s2)
                        .px(sp.s3)
                        .py(sp.s2_5)
                        .bg(mix(p.surface, p.hover, lv.hover))
                        .type_style(ty.body, None)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.fg)
                        .child(
                            svg()
                                .path(IconSource::from(IconName::ChevronRight).path())
                                .flex_none()
                                .size(s.icon)
                                .text_color(p.fg3)
                                .with_transformation(Transformation::rotate(percentage(0.25 * level))),
                        )
                        .child(div().flex_1().min_w_0().truncate().child(crate::inspect::text(title)))
                });
            let body = it.content.map(|c| div().px(sp.s3).pb(sp.s3).pl(sp.s3 + s.icon + sp.s2).text_color(p.fg2).type_style(ty.body, None).child(c));
            let mut region = Collapsible::new(rid, open).child(header);
            if let Some(b) = body {
                region = region.content(b);
            }
            list = list.child(div().w_full().when(i + 1 < n, |d| d.border_b_1().border_color(p.line)).child(region));
        }
        list
    }
}

#[cfg(test)]
#[path = "collapse_tests.rs"]
mod tests;
