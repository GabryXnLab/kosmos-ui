//! Area che scorre (P-09): scrollbar dai token, velo di bordo dove c'è altro contenuto e, a richiesta,
//! un'intestazione ferma sopra lo scorrimento. Il velo è un gradiente lineare del colore del livello sotto
//! (docs/RENDERER.md, «Maschera sfumata su contenuto vivo»), calcolato in pittura dall'offset del [`ScrollHandle`].

use gpui_kit::prelude::*;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;

use crate::{Kosmos, Palette};

/// Livello dello sfondo su cui poggia l'area: il velo sfuma verso questo colore.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VeilLevel {
    /// Il fondo della finestra, su cui poggiano le colonne di una bacheca.
    Desk,
    #[default]
    Bg,
    Surface,
    Raised,
}

impl VeilLevel {
    /// Sul gradiente delle card (`Surface`) il velo sopra prende la cima e quello sotto il fondo, come la card.
    pub(crate) fn color(self, p: &Palette, top: bool) -> Hsla {
        match self {
            Self::Desk => p.desk,
            Self::Bg => p.bg,
            Self::Surface if p.has_surface_gradient() => if top { p.gradient_top } else { p.gradient_bottom },
            Self::Surface => p.surface,
            Self::Raised => p.raised,
        }
    }
}

/// Da quali lati c'è altro contenuto: `(sopra, sotto)`. Sotto mezzo pixel di scarto non conta (arrotondamenti).
pub fn veil_edges(offset_y: Pixels, max_y: Pixels) -> (bool, bool) {
    let half = Pixels::from(0.5f32);
    if max_y <= half {
        return (false, false);
    }
    let scrolled = -offset_y;
    (scrolled > half, scrolled < max_y - half)
}

#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    handle: Option<ScrollHandle>,
    level: VeilLevel,
    radius: Pixels,
    header: Option<AnyElement>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ScrollArea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), handle: None, level: VeilLevel::Bg, radius: Pixels::ZERO, header: None, style: StyleRefinement::default(), children: Vec::new() }
    }

    /// Un handle dell'app (per scorrere da codice, o leggerne l'offset); senza, lo tiene l'area.
    pub fn handle(mut self, h: &ScrollHandle) -> Self {
        self.handle = Some(h.clone());
        self
    }

    /// Colore del livello sotto l'area, verso cui sfuma il velo.
    pub fn over(mut self, level: VeilLevel) -> Self {
        self.level = level;
        self
    }

    /// Raggio degli angoli del contenitore (già al netto del bordo): il velo li segue invece di sporgere dalla card.
    pub fn corners(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    /// Intestazione ferma sopra lo scorrimento (tabelle, sezioni di lista): non scorre con il contenuto.
    pub fn sticky_header(mut self, h: impl IntoElement) -> Self {
        self.header = Some(h.into_any_element());
        self
    }
}

impl Styled for ScrollArea {
    /// Lo stile (padding, gap, flex) va sul contenuto che scorre; la dimensione la decide il contenitore.
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ScrollArea {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Lo stesso colore, trasparente: il gradiente resta nella stessa tinta.
fn clear(c: Hsla) -> Hsla {
    Hsla { a: 0., ..c }
}

fn veil(handle: ScrollHandle, color: Hsla, height: Pixels, radius: Pixels, top: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (up, down) = veil_edges(handle.offset().y, handle.max_offset().y);
            if !(if top { up } else { down }) {
                return;
            }
            let (from, to, y) = if top { (color, clear(color), b.top()) } else { (clear(color), color, b.bottom() - height) };
            let area = Bounds::new(point(b.left(), y), size(b.size.width, height.min(b.size.height)));
            let corners = if top { Corners { top_left: radius, top_right: radius, ..Default::default() } } else { Corners { bottom_left: radius, bottom_right: radius, ..Default::default() } };
            window.paint_quad(fill(area, linear_gradient(180., linear_color_stop(from, 0.), linear_color_stop(to, 1.))).corner_radii(corners));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Velo laterale per le aree che scorrono in orizzontale (la bacheca): stessa logica di `veil`, gradiente a 90°.
pub(crate) fn veil_x(handle: ScrollHandle, color: Hsla, width: Pixels, left: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (before, after) = veil_edges(handle.offset().x, handle.max_offset().x);
            if !(if left { before } else { after }) {
                return;
            }
            let (from, to, x) = if left { (color, clear(color), b.left()) } else { (clear(color), color, b.right() - width) };
            let area = Bounds::new(point(x, b.top()), size(width.min(b.size.width), b.size.height));
            window.paint_quad(fill(area, linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.))));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let handle = match self.handle {
            Some(h) => h,
            None => window.use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new()).read(cx).clone(),
        };
        let (top_color, bottom_color) = (self.level.color(k.palette(), true), self.level.color(k.palette(), false));
        let height = k.theme.space.s6;
        // Lo stile (padding, gap) va su un figlio: `vertical_scrollbar` dà all'elemento `min_h_full`, e con il padding
        // sull'elemento stesso il contenuto che entra risultava più alto del viewport di due padding (barra e riga tagliata).
        let mut inner = div().flex().flex_col().flex_none().w_full();
        inner.style().refine(&self.style);
        let scroller = div().id(self.id.clone()).size_full().flex().flex_col().overflow_y_scroll().track_scroll(&handle).child(inner.children(self.children)).vertical_scrollbar(&handle);
        let scroller = crate::inspect::scroll_area(scroller, self.id.clone(), crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Handle(handle.clone()));
        div()
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .min_h_0()
            .when_some(self.header, |d, h| d.child(div().flex_none().pb(k.theme.space.s2).border_b_1().border_color(k.palette().line).child(h)))
            .child(div().relative().flex_1().min_h_0().w_full().child(scroller).child(veil(handle.clone(), top_color, height, self.radius, true)).child(veil(handle, bottom_color, height, self.radius, false)))
    }
}
