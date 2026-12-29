use gpui_kit::{App, Bounds, Edges, Pixels, Point, Size, Window, point, px};

use crate::{Edge, LayerSurface, Zone};

/// What an [`Expanding`] surface is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A small icon the user drags anywhere on the screen. Needs [`Expanding::icon`].
    #[cfg(feature = "movable")]
    Icon,
    /// The small bar.
    Compact,
    /// The panel.
    Expanded,
}

/// A corner surface with two sizes: a small bar that opens into a panel and folds back. With
/// `icon` (feature `movable`) it also shrinks to an icon the user drags anywhere.
///
/// It stays above every window, full screen ones included, and never takes the keyboard: for a
/// control the user reaches with the pointer while another application is in use. The view keeps
/// it, draws by [`form`](Self::form) and changes it with [`set_form`](Self::set_form).
/// Without the keyboard a text field in it can't be typed in: use steppers, sliders and choices.
#[derive(Clone, Debug, PartialEq)]
pub struct Expanding {
    pub(crate) corner: (Edge, Edge),
    margin: Pixels,
    compact: Size<Pixels>,
    expanded: Size<Pixels>,
    form: Form,
    #[cfg(feature = "movable")]
    pub(crate) icon: Option<crate::icon::Icon>,
}

impl Expanding {
    /// Starts compact. `corner` is two adjacent edges; `margin` is the distance from both.
    pub fn new(
        corner: (Edge, Edge),
        margin: Pixels,
        compact: Size<Pixels>,
        expanded: Size<Pixels>,
    ) -> Self {
        Self {
            corner,
            margin,
            compact,
            expanded,
            form: Form::Compact,
            #[cfg(feature = "movable")]
            icon: None,
        }
    }

    /// The form to open with, instead of compact.
    pub fn starting(mut self, form: Form) -> Self {
        self.form = self.possible(form);
        self
    }

    /// The surface to open, in the current form.
    pub fn surface(&self, namespace: impl Into<String>) -> LayerSurface {
        let placed = self.placed(None);
        let m = self.margins(placed.origin);
        let surface =
            LayerSurface::floating(namespace, [self.corner.0, self.corner.1], placed.size)
                .margin(m.top, m.right, m.bottom, m.left);
        // An icon goes anywhere, so distances are from the screen's edges and not from the bars'.
        if self.has_icon() {
            surface.zone(Zone::Ignore)
        } else {
            surface
        }
    }

    pub fn form(&self) -> Form {
        self.form
    }

    pub fn is_open(&self) -> bool {
        self.form == Form::Expanded
    }

    /// Opens or folds the surface: [`set_form`](Self::set_form) between the two sizes.
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut App) {
        let form = if open { Form::Expanded } else { Form::Compact };
        self.set_form(form, window, cx);
    }

    /// Changes form; the compositor resizes the surface a moment later. The panel gives up what
    /// would not fit on the display. Bar and panel open where the icon is, whole on the display.
    pub fn set_form(&mut self, form: Form, window: &mut Window, cx: &mut App) {
        let form = self.possible(form);
        if self.form == form {
            return;
        }
        self.form = form;
        let placed = self.placed(display_size(window, cx));
        #[cfg(feature = "movable")]
        self.reformed(placed, window);
        window.resize(placed.size);
    }

    /// The current size within `display`, if known.
    pub fn fitted(&self, display: Option<Size<Pixels>>) -> Size<Pixels> {
        self.placed(display).size
    }

    fn possible(&self, form: Form) -> Form {
        match form {
            #[cfg(feature = "movable")]
            Form::Icon if self.icon.is_none() => Form::Compact,
            form => form,
        }
    }

    fn has_icon(&self) -> bool {
        #[cfg(feature = "movable")]
        return self.icon.is_some();
        #[cfg(not(feature = "movable"))]
        false
    }

    /// Size, and distances from the two edges of the corner, of the current form within
    /// `display`, if known.
    pub(crate) fn placed(&self, display: Option<Size<Pixels>>) -> Bounds<Pixels> {
        let at = self.position();
        let (wanted, margin) = match self.form {
            #[cfg(feature = "movable")]
            Form::Icon => (self.icon_side(), px(0.)),
            Form::Compact => (self.compact, self.margin),
            Form::Expanded => (self.expanded, self.margin),
        };
        let Some(display) = display else {
            return Bounds {
                origin: at,
                size: wanted,
            };
        };
        let fit = |wanted: Pixels, all: Pixels| wanted.min((all - margin * 2.).max(px(1.)));
        let size = Size {
            width: fit(wanted.width, display.width),
            height: fit(wanted.height, display.height),
        };
        let keep = |at: Pixels, size: Pixels, all: Pixels| at.min(all - size - margin).max(margin);
        Bounds {
            origin: point(
                keep(at.x, size.width, display.width),
                keep(at.y, size.height, display.height),
            ),
            size,
        }
    }

    pub(crate) fn corner_margin(&self) -> Point<Pixels> {
        point(self.margin, self.margin)
    }

    #[cfg(not(feature = "movable"))]
    fn position(&self) -> Point<Pixels> {
        self.corner_margin()
    }

    /// The margins that put the surface at these distances from its corner.
    pub(crate) fn margins(&self, at: Point<Pixels>) -> Edges<Pixels> {
        Edges {
            top: at.y,
            right: at.x,
            bottom: at.y,
            left: at.x,
        }
    }
}

pub(crate) fn display_size(window: &Window, cx: &App) -> Option<Size<Pixels>> {
    window.display(cx).map(|display| display.bounds().size)
}
