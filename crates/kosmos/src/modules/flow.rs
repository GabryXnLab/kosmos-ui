use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layout::available_width;
use super::measure::container_width;
use crate::Kosmos;

/// Contenuto centrato con larghezza massima `max_w` (default `Shape::content_max_w`).
#[derive(IntoElement)]
pub struct Center {
    max_w: Option<Pixels>,
    content: AnyElement,
}

impl Center {
    pub fn new(content: impl IntoElement) -> Self {
        Self { max_w: None, content: content.into_any_element() }
    }

    pub fn max_w(mut self, w: Pixels) -> Self {
        self.max_w = Some(w);
        self
    }
}

impl RenderOnce for Center {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let max = self.max_w.unwrap_or(Kosmos::get(cx).theme.shape.content_max_w);
        div().w_full().max_w(max).mx_auto().child(self.content)
    }
}

/// `true` se un [`Sidebar`] largo `width` con aside largo almeno `side_w` deve impilare: il contenuto principale
/// avrebbe meno di metà della larghezza (Every Layout: «va sotto quando manca spazio»). Larghezze non finite o
/// nulle impilano.
pub fn sidebar_stacked(width: Pixels, side_w: Pixels, gap: Pixels) -> bool {
    let (w, s, g) = (f32::from(width), f32::from(side_w), f32::from(gap));
    !(w.is_finite() && w > 0.) || w - s - g < w * 0.5
}

/// `true` se uno [`Switcher`] largo `width` con soglia `threshold` mostra una colonna invece di una riga.
pub fn switcher_stacked(width: Pixels, threshold: Pixels) -> bool {
    let w = f32::from(width);
    !w.is_finite() || w < f32::from(threshold)
}

/// Aside a larghezza fissa `side_w` + contenuto che prende il resto. Quando il contenuto scenderebbe sotto metà della
/// larghezza del **contenitore** l'aside passa sopra (a tutta larghezza). `.aside_right()` mette l'aside a destra.
#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    side_w: Pixels,
    right: bool,
    aside: Option<AnyElement>,
    main: Option<AnyElement>,
}

impl Sidebar {
    pub fn new(id: impl Into<ElementId>, side_w: Pixels) -> Self {
        Self { id: id.into(), side_w, right: false, aside: None, main: None }
    }

    pub fn aside(mut self, c: impl IntoElement) -> Self {
        self.aside = Some(c.into_any_element());
        self
    }

    pub fn main(mut self, c: impl IntoElement) -> Self {
        self.main = Some(c.into_any_element());
        self
    }

    pub fn aside_right(mut self) -> Self {
        self.right = true;
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gap = Kosmos::get(cx).theme.shape.gutter;
        let fallback = available_width(window, cx);
        let (width, sonda) = container_width(&self.id, window, cx, fallback);
        let stacked = sidebar_stacked(width, self.side_w, gap);
        let aside = self.aside.map(|a| {
            let d = div().child(a);
            if stacked { d.w_full() } else { d.w(self.side_w).flex_none() }
        });
        let main = self.main.map(|m| div().flex_1().min_w_0().w_full().child(m));
        let root = div().relative().w_full().flex().gap(gap).child(sonda);
        let root = if stacked { root.flex_col() } else { root.flex_row().items_start() };
        if self.right { root.children(main).children(aside) } else { root.children(aside).children(main) }
    }
}

/// Riga che diventa colonna quando il **contenitore** è più stretto di `threshold`; in riga i figli si dividono la
/// larghezza in parti uguali.
#[derive(IntoElement)]
pub struct Switcher {
    id: ElementId,
    threshold: Pixels,
    items: Vec<AnyElement>,
}

impl Switcher {
    pub fn new(id: impl Into<ElementId>, threshold: Pixels) -> Self {
        Self { id: id.into(), threshold, items: Vec::new() }
    }

    pub fn child(mut self, c: impl IntoElement) -> Self {
        self.items.push(c.into_any_element());
        self
    }

    pub fn children<E: IntoElement>(mut self, cs: impl IntoIterator<Item = E>) -> Self {
        self.items.extend(cs.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for Switcher {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let gap = Kosmos::get(cx).theme.shape.gutter;
        let fallback = available_width(window, cx);
        let (width, sonda) = container_width(&self.id, window, cx, fallback);
        let stacked = switcher_stacked(width, self.threshold);
        let root = div().relative().w_full().flex().gap(gap).child(sonda);
        let root = if stacked { root.flex_col() } else { root.flex_row().items_stretch() };
        root.children(self.items.into_iter().map(move |i| {
            let d = div().min_w_0().child(i);
            if stacked { d.w_full() } else { d.flex_1() }
        }))
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{sidebar_stacked, switcher_stacked};

    #[test]
    fn sidebar_stacks_when_main_would_be_under_half() {
        // aside 280 + gap 16: il principale è la metà o più solo da 592 in su.
        assert!(sidebar_stacked(px(591.), px(280.), px(16.)));
        assert!(!sidebar_stacked(px(592.), px(280.), px(16.)));
        assert!(!sidebar_stacked(px(1000.), px(280.), px(16.)));
    }

    #[test]
    fn sidebar_degenerate_widths_stack() {
        for w in [0., -5., f32::NAN, f32::INFINITY] {
            assert!(sidebar_stacked(px(w), px(280.), px(16.)), "{w}");
        }
    }

    #[test]
    fn switcher_flips_at_threshold() {
        assert!(switcher_stacked(px(479.9), px(480.)));
        assert!(!switcher_stacked(px(480.), px(480.)));
        assert!(switcher_stacked(px(f32::NAN), px(480.)));
    }
}
