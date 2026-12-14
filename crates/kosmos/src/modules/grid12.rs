use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layout::available_width;
use super::measure::container_width;
use crate::{Kosmos, Shape};

/// Classe di larghezza **del contenitore** (mobile-first): `Base` sotto `Shape::bp_sm`, poi `Sm`, `Md`, `Lg`, `Xl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Breakpoint {
    Base,
    Sm,
    Md,
    Lg,
    Xl,
}

/// Breakpoint di una larghezza: il più alto le cui soglie (`bp_sm < bp_md < bp_lg < bp_xl`) sono raggiunte.
/// Larghezze nulle, negative o non finite danno `Base`.
pub fn breakpoint(width: Pixels, s: &Shape) -> Breakpoint {
    let w = f32::from(width);
    if !w.is_finite() {
        return Breakpoint::Base;
    }
    [(s.bp_xl, Breakpoint::Xl), (s.bp_lg, Breakpoint::Lg), (s.bp_md, Breakpoint::Md), (s.bp_sm, Breakpoint::Sm)]
        .into_iter()
        .find(|(min, _)| w >= f32::from(*min))
        .map_or(Breakpoint::Base, |(_, bp)| bp)
}

/// Colonne occupate (su 12) per breakpoint: `Span::new(12).md(8).xl(6)` vale 12 sotto `md`, 8 da `md`, 6 da `xl`.
/// Un breakpoint non impostato eredita quello più piccolo; il risultato è sempre fra 1 e 12.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    base: u16,
    over: [Option<u16>; 4],
}

impl Span {
    pub const COLUMNS: u16 = 12;

    pub fn new(n: u16) -> Self {
        Self { base: n, over: [None; 4] }
    }

    pub fn sm(mut self, n: u16) -> Self {
        self.over[0] = Some(n);
        self
    }

    pub fn md(mut self, n: u16) -> Self {
        self.over[1] = Some(n);
        self
    }

    pub fn lg(mut self, n: u16) -> Self {
        self.over[2] = Some(n);
        self
    }

    pub fn xl(mut self, n: u16) -> Self {
        self.over[3] = Some(n);
        self
    }

    /// Colonne a questo breakpoint.
    pub fn at(&self, bp: Breakpoint) -> u16 {
        let upto = bp as usize; // 0 = Base: nessun override
        let n = self.over[..upto].iter().rev().find_map(|o| *o).unwrap_or(self.base);
        n.clamp(1, Self::COLUMNS)
    }
}

impl From<u16> for Span {
    fn from(n: u16) -> Self {
        Self::new(n)
    }
}

/// Una cella di [`Grid`]: contenuto e span per breakpoint.
pub struct Col {
    span: Span,
    rows: u16,
    order: [Option<i32>; 5],
    content: AnyElement,
}

impl Col {
    /// Occupa tutta la riga finché non si dice altro.
    pub fn new(content: impl IntoElement) -> Self {
        Self { span: Span::new(Span::COLUMNS), rows: 1, order: [None; 5], content: content.into_any_element() }
    }

    /// Colonne di base (sotto `bp_sm`, e oltre finché un breakpoint non le cambia).
    pub fn span(mut self, n: u16) -> Self {
        self.span.base = n;
        self
    }

    /// Imposta tutti i breakpoint in una volta.
    pub fn spans(mut self, s: impl Into<Span>) -> Self {
        self.span = s.into();
        self
    }

    /// Righe occupate (di serie 1): una cella alta sta accanto a due celle basse. Vale solo dove la cella non è a tutta
    /// riga (a larghezza stretta le celle si impilano e non lascia vuoti).
    pub fn rows(mut self, n: u16) -> Self {
        self.rows = n.max(1);
        self
    }

    /// Posizione della cella da `bp` in su, come `order` di CSS: le celle si dispongono per chiave crescente (di serie
    /// 0 a ogni breakpoint) e a parità per ordine d'inserimento; un breakpoint non impostato eredita il più piccolo.
    /// `Col::new(grafico).order_at(Breakpoint::Base, 3).order_at(Breakpoint::Xl, 0)`: terzo stretto, al suo posto da `xl`.
    pub fn order_at(mut self, bp: Breakpoint, key: i32) -> Self {
        self.order[bp as usize] = Some(key);
        self
    }

    fn order_key(&self, bp: Breakpoint) -> i32 {
        self.order[..=bp as usize].iter().rev().find_map(|o| *o).unwrap_or(0)
    }

    pub fn sm(mut self, n: u16) -> Self {
        self.span = self.span.sm(n);
        self
    }

    pub fn md(mut self, n: u16) -> Self {
        self.span = self.span.md(n);
        self
    }

    pub fn lg(mut self, n: u16) -> Self {
        self.span = self.span.lg(n);
        self
    }

    pub fn xl(mut self, n: u16) -> Self {
        self.span = self.span.xl(n);
        self
    }
}

/// Griglia a 12 colonne di larghezza uguale, con gutter `Shape::gutter`. Gli span cambiano con la larghezza del
/// **contenitore** (non della finestra): `Grid::new("g").col(7, a).col(5, b)` è 7+5; `Col::new(a).span(12).md(8)` è a
/// tutta riga stretto e 8/12 da `bp_md`. Le celle non vanno a capo da sole: le righe si riempiono finché la somma
/// degli span arriva a 12. Le celle hanno `min_w(0)`, quindi un testo lungo non allarga la colonna.
#[derive(IntoElement)]
pub struct Grid {
    id: ElementId,
    cols: Vec<Col>,
}

impl Grid {
    /// `id` distingue le griglie della stessa vista (la larghezza misurata è per id).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), cols: Vec::new() }
    }

    /// Cella con `span` colonne a ogni larghezza (o uno [`Span`] per breakpoint).
    pub fn col(self, span: impl Into<Span>, content: impl IntoElement) -> Self {
        self.cell(Col { span: span.into(), rows: 1, order: [None; 5], content: content.into_any_element() })
    }

    pub fn cell(mut self, col: Col) -> Self {
        self.cols.push(col);
        self
    }
}

impl RenderOnce for Grid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = Kosmos::get(cx).theme.shape;
        let fallback = available_width(window, cx);
        let (width, sonda) = container_width(&self.id, window, cx, fallback);
        let bp = breakpoint(width, &s);
        let mut cols = self.cols;
        cols.sort_by_key(|c| c.order_key(bp)); // stabile: a parità vale l'inserimento
        div().relative().w_full().grid().grid_cols(Span::COLUMNS).gap(s.gutter).child(sonda).children(
            cols.into_iter().map(|c| {
                let n = c.span.at(bp);
                div().col_span(n).when(c.rows > 1 && n < Span::COLUMNS, |d| d.row_span(c.rows)).min_w_0().child(c.content)
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{div, px};

    use super::{Breakpoint, Col, Shape, Span, breakpoint};

    fn shapes() -> [Shape; 2] {
        [crate::presets::athena().shape, crate::presets::riftgate_mono().shape]
    }

    #[test]
    fn breakpoint_follows_container_width() {
        for s in shapes() {
            assert_eq!(breakpoint(px(0.), &s), Breakpoint::Base);
            assert_eq!(breakpoint(s.bp_sm - px(0.1), &s), Breakpoint::Base);
            assert_eq!(breakpoint(s.bp_sm, &s), Breakpoint::Sm);
            assert_eq!(breakpoint(s.bp_md, &s), Breakpoint::Md);
            assert_eq!(breakpoint(s.bp_lg, &s), Breakpoint::Lg);
            assert_eq!(breakpoint(s.bp_xl, &s), Breakpoint::Xl);
            assert_eq!(breakpoint(px(5000.), &s), Breakpoint::Xl);
        }
    }

    #[test]
    fn breakpoint_degenerate_widths_give_base() {
        let s = shapes()[0];
        assert_eq!(breakpoint(px(-10.), &s), Breakpoint::Base);
        assert_eq!(breakpoint(px(f32::NAN), &s), Breakpoint::Base);
    }

    #[test]
    fn presets_have_increasing_breakpoints_and_the_page_fits_xl() {
        for s in shapes() {
            assert!(s.bp_sm < s.bp_md && s.bp_md < s.bp_lg && s.bp_lg < s.bp_xl && s.bp_xl <= s.content_max_w);
            // Finestra 1280 con rail: il contenuto è `xl`.
            let w = super::super::layout::content_width(px(1280.), s.rail_w, s.page_pad, s.content_max_w);
            assert_eq!(breakpoint(w, &s), Breakpoint::Xl);
        }
    }

    #[test]
    fn span_inherits_from_smaller_breakpoints() {
        let sp = Span::new(12).md(8).xl(6);
        let got: Vec<u16> = [Breakpoint::Base, Breakpoint::Sm, Breakpoint::Md, Breakpoint::Lg, Breakpoint::Xl].map(|b| sp.at(b)).to_vec();
        assert_eq!(got, [12, 12, 8, 8, 6]);
    }

    #[test]
    fn span_is_clamped_to_the_grid() {
        assert_eq!(Span::new(0).at(Breakpoint::Base), 1);
        assert_eq!(Span::new(40).at(Breakpoint::Xl), 12);
        assert_eq!(Span::new(3).lg(99).at(Breakpoint::Xl), 12);
    }

    #[test]
    fn common_proportions_fill_twelve() {
        for parts in [[7, 5, 0, 0], [8, 4, 0, 0], [3, 3, 3, 3], [4, 4, 4, 0], [6, 6, 0, 0]] {
            assert_eq!(parts.iter().sum::<u16>(), Span::COLUMNS);
        }
    }

    #[test]
    fn order_defaults_to_insertion_and_inherits_from_smaller_breakpoints() {
        let c = Col::new(div()).order_at(Breakpoint::Base, 3).order_at(Breakpoint::Xl, 0);
        let got = [Breakpoint::Base, Breakpoint::Md, Breakpoint::Lg, Breakpoint::Xl].map(|b| c.order_key(b));
        assert_eq!(got, [3, 3, 3, 0]);
        assert_eq!(Col::new(div()).order_key(Breakpoint::Xl), 0);
        let mut v = [Col::new(div()), Col::new(div()).order_at(Breakpoint::Base, 3), Col::new(div())];
        v.sort_by_key(|c| c.order_key(Breakpoint::Md));
        assert_eq!(v.iter().map(|c| c.order_key(Breakpoint::Md)).collect::<Vec<_>>(), [0, 0, 3]);
    }

    #[test]
    fn col_builder_sets_per_breakpoint_spans() {
        let c = Col::new(div()).span(12).md(6).xl(4);
        assert_eq!([c.span.at(Breakpoint::Sm), c.span.at(Breakpoint::Md), c.span.at(Breakpoint::Xl)], [12, 6, 4]);
    }
}
