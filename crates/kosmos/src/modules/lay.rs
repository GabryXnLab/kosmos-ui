//! Nucleo comune delle primitive di layout (CONTRATTI §C2): un `Div` con le scelte di impaginazione per nome, applicate
//! al momento del layout perché i passi di [`Spacing`] si leggono dal tema. Le primitive sono elementi veri: figli
//! (`ParentElement`), `.when` (`FluentBuilder`), `.id(..)` e gestori (`InteractiveElement`), nessuno stile libero.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::extent::Measure;
use crate::{Kosmos, Spacing};

/// Allineamento sull'asse trasversale (`items_*`, `self_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Items {
    Start,
    Center,
    End,
    Stretch,
}

/// Distribuzione sull'asse principale (`justify_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Justify {
    Start,
    Center,
    End,
    Between,
}

/// Dove si appoggia. Un [`Layer::pin`](crate::Layer::pin) dentro il suo genitore (`absolute` con i bordi indicati).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pin {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// Su tutta l'area del genitore.
    Fill,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Block,
    Spacer,
    Row,
    Stack,
    Cluster,
    Cover,
    Layer,
    Pinned,
    Scroll,
    Reel,
}

/// Lati del padding: alto, destra, basso, sinistra.
const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;

pub(crate) struct Lay {
    pub(crate) div: Div,
    kind: Kind,
    pub(crate) gap: Option<Spacing>,
    pub(crate) items: Option<Items>,
    pub(crate) justify: Option<Justify>,
    pub(crate) pad: [Option<Spacing>; 4],
    pub(crate) grow: bool,
    pub(crate) fixed: bool,
    pub(crate) fill: bool,
    pub(crate) fill_w: bool,
    pub(crate) fill_h: bool,
    pub(crate) hug: bool,
    pub(crate) no_min_w: bool,
    pub(crate) no_min_h: bool,
    pub(crate) align_self: Option<Items>,
    pub(crate) measure: Measure,
    pub(crate) pin: Pin,
    pub(crate) inset: Spacing,
    pub(crate) indent: u8,
    pub(crate) scroll_handle: Option<ScrollHandle>,
    pub(crate) scroll_drag: Option<super::scroll::ScrollDrag>,
}

impl Lay {
    #[track_caller]
    pub(crate) fn new(kind: Kind) -> Self {
        Self {
            div: div(),
            kind,
            gap: None,
            items: None,
            justify: None,
            pad: [None; 4],
            grow: false,
            fixed: false,
            fill: false,
            fill_w: false,
            fill_h: false,
            hug: false,
            no_min_w: false,
            no_min_h: false,
            align_self: None,
            measure: Measure::default(),
            pin: Pin::Fill,
            inset: Spacing::S0,
            indent: 0,
            scroll_handle: None,
            scroll_drag: None,
        }
    }

    pub(crate) fn pad_sides(&mut self, sides: &[usize], s: Spacing) {
        for &i in sides {
            self.pad[i] = Some(s);
        }
    }

    /// Mette sul `Div` le scelte fatte, con i passi del tema corrente. Una volta per fotogramma, prima del layout.
    fn prepare(&mut self, cx: &App) {
        let t = &Kosmos::get(cx).theme;
        let (sp, gutter) = (t.space, t.shape.gutter);
        let d = std::mem::replace(&mut self.div, div());
        let d = match self.kind {
            Kind::Block => d,
            Kind::Spacer => d.flex_1(),
            Kind::Row => d.flex().flex_row(),
            Kind::Stack if self.hug => d.flex().flex_col(),
            Kind::Stack => d.flex().flex_col().w_full(),
            Kind::Cluster => d.flex().flex_row().flex_wrap().items_center(),
            Kind::Cover => d.flex().items_center().justify_center().size_full(),
            Kind::Layer => d.relative(),
            Kind::Pinned => {
                let i = sp.at(self.inset);
                let d = d.absolute();
                match self.pin {
                    Pin::TopLeft => d.top(i).left(i),
                    Pin::TopRight => d.top(i).right(i),
                    Pin::BottomLeft => d.bottom(i).left(i),
                    Pin::BottomRight => d.bottom(i).right(i),
                    Pin::Fill => d.top(i).right(i).bottom(i).left(i),
                }
            }
            Kind::Scroll => d.flex().flex_col(),
            Kind::Reel => d.flex().flex_row(),
        };
        let gap = match (self.gap, self.kind) {
            (Some(s), _) => Some(sp.at(s)),
            (None, Kind::Stack) => Some(gutter),
            (None, Kind::Cluster) => Some(gutter / 2.),
            _ => None,
        };
        let mut d = match gap {
            Some(g) => d.gap(g),
            None => d,
        };
        d = match self.items {
            Some(Items::Start) => d.items_start(),
            Some(Items::Center) => d.items_center(),
            Some(Items::End) => d.items_end(),
            Some(Items::Stretch) => d.items_stretch(),
            None => d,
        };
        d = match self.justify {
            Some(Justify::Start) => d.justify_start(),
            Some(Justify::Center) => d.justify_center(),
            Some(Justify::End) => d.justify_end(),
            Some(Justify::Between) => d.justify_between(),
            None => d,
        };
        let side = |i: usize| self.pad[i].map(|s| sp.at(s));
        if let Some(v) = side(TOP) {
            d = d.pt(v);
        }
        if let Some(v) = side(RIGHT) {
            d = d.pr(v);
        }
        if let Some(v) = side(BOTTOM) {
            d = d.pb(v);
        }
        // L'indentazione si somma al padding sinistro, in passi di S4.
        let left = side(LEFT).unwrap_or(Pixels::ZERO) + sp.at(Spacing::S4) * f32::from(self.indent);
        if side(LEFT).is_some() || self.indent > 0 {
            d = d.pl(left);
        }
        d = self.measure.apply(d, &sp);
        // `clip` (overflow_hidden) non deve spegnere l'asse che scorre.
        match self.kind {
            Kind::Scroll if self.measure.clip => d.style().overflow.y = Some(Overflow::Scroll),
            Kind::Reel if self.measure.clip => d.style().overflow.x = Some(Overflow::Scroll),
            _ => {}
        }
        d = if self.grow { d.flex_1() } else { d };
        d = if self.fixed { d.flex_none() } else { d };
        d = if self.fill { d.size_full() } else { d };
        d = if self.fill_w { d.w_full() } else { d };
        d = if self.fill_h { d.h_full() } else { d };
        d = if self.no_min_w { d.min_w_0() } else { d };
        d = if self.no_min_h { d.min_h_0() } else { d };
        self.div = match self.align_self {
            Some(Items::Start) => d.self_start(),
            Some(Items::Center) => d.self_center(),
            Some(Items::End) => d.self_end(),
            Some(Items::Stretch) => d.self_stretch(),
            None => d,
        };
    }
}

pub(crate) const ALL_SIDES: [usize; 4] = [TOP, RIGHT, BOTTOM, LEFT];
pub(crate) const X_SIDES: [usize; 2] = [LEFT, RIGHT];
pub(crate) const Y_SIDES: [usize; 2] = [TOP, BOTTOM];
pub(crate) const TOP_SIDE: [usize; 1] = [TOP];
pub(crate) const BOTTOM_SIDE: [usize; 1] = [BOTTOM];

impl Element for Lay {
    type RequestLayoutState = <Div as Element>::RequestLayoutState;
    type PrepaintState = <Div as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.div)
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        self.div.source_location()
    }

    fn request_layout(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, Self::RequestLayoutState) {
        self.prepare(cx);
        if self.kind == Kind::Scroll {
            super::scroll::prepare_drag(self, window, cx);
        }
        self.div.request_layout(id, iid, window, cx)
    }

    fn prepaint(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, bounds: Bounds<Pixels>, state: &mut Self::RequestLayoutState, window: &mut Window, cx: &mut App) -> Self::PrepaintState {
        if let Some(drag) = &self.scroll_drag {
            drag.reveal(bounds, window, cx);
        }
        let pre = self.div.prepaint(id, iid, bounds, state, window, cx);
        if let Some(drag) = &mut self.scroll_drag {
            drag.prepaint(bounds, window, cx);
        }
        pre
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(&mut self, id: Option<&GlobalElementId>, iid: Option<&InspectorElementId>, bounds: Bounds<Pixels>, state: &mut Self::RequestLayoutState, pre: &mut Self::PrepaintState, window: &mut Window, cx: &mut App) {
        if let Some(drag) = &self.scroll_drag {
            drag.paint(window);
        }
        self.div.paint(id, iid, bounds, state, pre, window, cx)
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.div.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.div.write_a11y_info(node)
    }

    fn a11y_synthetic_children(&mut self, pre: &mut Self::PrepaintState, builder: &mut A11ySubtreeBuilder) {
        self.div.a11y_synthetic_children(pre, builder)
    }
}

impl Lay {
    /// Il verso in cui scorre, per l'ispettore.
    pub(crate) fn scroll_axis(&self) -> Option<crate::inspect::ScrollAxis> {
        match self.kind {
            Kind::Scroll => Some(crate::inspect::ScrollAxis::Y),
            Kind::Reel => Some(crate::inspect::ScrollAxis::X),
            _ => None,
        }
    }
}

/// Una primitiva = newtype di [`Lay`]: elemento, figli, gestori e i metodi comuni (padding e misura nel genitore).
macro_rules! primitive {
    ($t:ident) => {
        impl gpui_kit::Element for $t {
            type RequestLayoutState = <gpui_kit::Div as gpui_kit::Element>::RequestLayoutState;
            type PrepaintState = <gpui_kit::Div as gpui_kit::Element>::PrepaintState;

            fn id(&self) -> Option<gpui_kit::ElementId> {
                gpui_kit::Element::id(&self.0)
            }

            fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
                self.0.source_location()
            }

            fn request_layout(&mut self, id: Option<&gpui_kit::GlobalElementId>, iid: Option<&gpui_kit::InspectorElementId>, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) -> (gpui_kit::LayoutId, Self::RequestLayoutState) {
                self.0.request_layout(id, iid, window, cx)
            }

            fn prepaint(&mut self, id: Option<&gpui_kit::GlobalElementId>, iid: Option<&gpui_kit::InspectorElementId>, bounds: gpui_kit::Bounds<gpui_kit::Pixels>, state: &mut Self::RequestLayoutState, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) -> Self::PrepaintState {
                let area = $crate::inspect::is_active()
                    .then(|| self.0.scroll_axis())
                    .flatten()
                    .map(|axis| $crate::inspect::open_area(gpui_kit::Element::id(&self.0), axis, bounds.size));
                let pre = self.0.prepaint(id, iid, bounds, state, window, cx);
                if let Some(ix) = area {
                    $crate::inspect::close_area(ix, &$crate::inspect::Extent::Unknown);
                }
                pre
            }

            #[allow(clippy::too_many_arguments)]
            fn paint(&mut self, id: Option<&gpui_kit::GlobalElementId>, iid: Option<&gpui_kit::InspectorElementId>, bounds: gpui_kit::Bounds<gpui_kit::Pixels>, state: &mut Self::RequestLayoutState, pre: &mut Self::PrepaintState, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
                self.0.paint(id, iid, bounds, state, pre, window, cx)
            }

            fn a11y_role(&self) -> Option<gpui_kit::accesskit::Role> {
                self.0.a11y_role()
            }

            fn write_a11y_info(&self, node: &mut gpui_kit::accesskit::Node) {
                self.0.write_a11y_info(node)
            }

            fn a11y_synthetic_children(&mut self, pre: &mut Self::PrepaintState, builder: &mut gpui_kit::A11ySubtreeBuilder) {
                self.0.a11y_synthetic_children(pre, builder)
            }
        }

        impl gpui_kit::ParentElement for $t {
            fn extend(&mut self, elements: impl IntoIterator<Item = gpui_kit::AnyElement>) {
                self.0.div.extend(elements)
            }
        }

        impl gpui_kit::InteractiveElement for $t {
            fn interactivity(&mut self) -> &mut gpui_kit::Interactivity {
                self.0.div.interactivity()
            }
        }

        impl $t {
            /// Padding uguale sui quattro lati (`p_N`).
            pub fn pad(mut self, s: $crate::Spacing) -> Self {
                self.0.pad_sides(&$crate::modules::lay::ALL_SIDES, s);
                self
            }

            /// Padding a sinistra e a destra (`px_N`).
            pub fn pad_x(mut self, s: $crate::Spacing) -> Self {
                self.0.pad_sides(&$crate::modules::lay::X_SIDES, s);
                self
            }

            /// Padding in alto e in basso (`py_N`).
            pub fn pad_y(mut self, s: $crate::Spacing) -> Self {
                self.0.pad_sides(&$crate::modules::lay::Y_SIDES, s);
                self
            }

            /// Padding in alto (`pt_N`).
            pub fn pad_top(mut self, s: $crate::Spacing) -> Self {
                self.0.pad_sides(&$crate::modules::lay::TOP_SIDE, s);
                self
            }

            /// Padding in basso (`pb_N`).
            pub fn pad_bottom(mut self, s: $crate::Spacing) -> Self {
                self.0.pad_sides(&$crate::modules::lay::BOTTOM_SIDE, s);
                self
            }

            /// Rientro a sinistra di `levels` passi di `Space::s4` (`pl(depth * 16)`), sommato a un eventuale padding sinistro.
            pub fn indent(mut self, levels: u8) -> Self {
                self.0.indent = levels;
                self
            }

            /// Prende lo spazio libero del genitore (`flex_1`).
            pub fn grow(mut self) -> Self {
                self.0.grow = true;
                self
            }

            /// Non cresce né si stringe (`flex_none`).
            pub fn fixed(mut self) -> Self {
                self.0.fixed = true;
                self
            }

            /// Tutta la larghezza e l'altezza del genitore (`size_full`).
            pub fn fill(mut self) -> Self {
                self.0.fill = true;
                self
            }

            /// Tutta la larghezza del genitore (`w_full`).
            pub fn fill_w(mut self) -> Self {
                self.0.fill_w = true;
                self
            }

            /// Tutta l'altezza del genitore (`h_full`).
            pub fn fill_h(mut self) -> Self {
                self.0.fill_h = true;
                self
            }

            /// Larghezza fissa (`w(px)`): un [`Spacing`](crate::Spacing) o un [`Extent`](crate::Extent).
            pub fn w(mut self, e: impl Into<$crate::Extent>) -> Self {
                self.0.measure.w = Some(e.into());
                self
            }

            /// Altezza fissa (`h(px)`).
            pub fn h(mut self, e: impl Into<$crate::Extent>) -> Self {
                self.0.measure.h = Some(e.into());
                self
            }

            /// Larghezza e altezza uguali (`size(px)`).
            pub fn size(mut self, e: impl Into<$crate::Extent>) -> Self {
                let e = e.into();
                self.0.measure.w = Some(e);
                self.0.measure.h = Some(e);
                self
            }

            /// Larghezza minima (`min_w(px)`).
            pub fn min_w(mut self, e: impl Into<$crate::Extent>) -> Self {
                self.0.measure.min_w = Some(e.into());
                self
            }

            /// Altezza minima (`min_h(px)`).
            pub fn min_h(mut self, e: impl Into<$crate::Extent>) -> Self {
                self.0.measure.min_h = Some(e.into());
                self
            }

            /// Larghezza massima (`max_w(px)`).
            pub fn max_w(mut self, e: impl Into<$crate::Extent>) -> Self {
                self.0.measure.max_w = Some(e.into());
                self
            }

            /// Altezza massima (`max_h(px)`): una colonna che scorre si ferma qui.
            pub fn max_h(mut self, e: impl Into<$crate::Extent>) -> Self {
                self.0.measure.max_h = Some(e.into());
                self
            }

            /// Proporzione larghezza / altezza (`aspect_ratio`).
            pub fn ratio(mut self, r: f32) -> Self {
                self.0.measure.ratio = Some(r);
                self
            }

            /// Ritaglia ciò che esce dai bordi (`overflow_hidden`).
            pub fn clip(mut self) -> Self {
                self.0.measure.clip = true;
                self
            }

            /// Può stringersi sotto la larghezza del contenuto (`min_w_0`): testo lungo che tronca in una riga.
            pub fn no_min_w(mut self) -> Self {
                self.0.no_min_w = true;
                self
            }

            /// Può stringersi sotto l'altezza del contenuto (`min_h_0`): colonna che scorre dentro una colonna.
            pub fn no_min_h(mut self) -> Self {
                self.0.no_min_h = true;
                self
            }

            /// Allineamento proprio sull'asse trasversale del genitore (`self_*`).
            pub fn align_self(mut self, a: $crate::modules::Items) -> Self {
                self.0.align_self = Some(a);
                self
            }
        }
    };
}

/// Metodi delle primitive flex (Row, Stack, Cluster): distanza fra i figli, allineamento, distribuzione.
macro_rules! flex_methods {
    ($t:ident) => {
        impl $t {
            /// Distanza fra i figli, un passo della scala (`gap_N`).
            pub fn gap(mut self, s: $crate::Spacing) -> Self {
                self.0.gap = Some(s);
                self
            }

            /// Allineamento dei figli sull'asse trasversale (`items_*`).
            pub fn items(mut self, a: $crate::modules::Items) -> Self {
                self.0.items = Some(a);
                self
            }

            /// Distribuzione dei figli sull'asse principale (`justify_*`).
            pub fn justify(mut self, j: $crate::modules::Justify) -> Self {
                self.0.justify = Some(j);
                self
            }
        }
    };
}

pub(crate) use {flex_methods, primitive};
