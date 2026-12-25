use gpui_kit::layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions};
use gpui_kit::{
    App, Bounds, DisplayId, Entity, Pixels, Point, Render, Size, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind, WindowOptions, px, size,
};

/// A screen edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    fn anchor(self) -> Anchor {
        match self {
            Edge::Top => Anchor::TOP,
            Edge::Bottom => Anchor::BOTTOM,
            Edge::Left => Anchor::LEFT,
            Edge::Right => Anchor::RIGHT,
        }
    }
}

/// Where a surface stacks, from the wallpaper up. Application windows are between
/// [`Level::Bottom`] and [`Level::Top`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Background,
    Bottom,
    Top,
    Overlay,
}

/// How a surface shares the screen with the others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    /// Application windows leave this much room along the surface's edge.
    Reserve(Pixels),
    /// The surface stays out of the room others reserve.
    Respect,
    /// The surface goes under or over the room others reserve, up to the screen's edges.
    Ignore,
}

/// When a surface gets the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyboard {
    Never,
    /// Like a window: when the user interacts with it.
    OnDemand,
    /// Always, while no other exclusive surface is above it.
    Exclusive,
}

/// Why a surface can't be opened. The compositor would answer with a fatal protocol error, which
/// closes every window of the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LayerSurfaceError {
    #[error("a surface without a width must touch both the left and the right edge")]
    NoWidth,
    #[error("a surface without a height must touch both the top and the bottom edge")]
    NoHeight,
}

/// A layer-shell surface to open as a GPUI window.
///
/// Start from the role ([`bar`](Self::bar), [`sheet`](Self::sheet), [`home`](Self::home),
/// [`floating`](Self::floating)) and change what differs. Once open, `Window::resize` and
/// `Window::set_exclusive_zone` change size and reserved room.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerSurface {
    namespace: String,
    level: Level,
    anchor: Anchor,
    size: Size<Pixels>,
    zone: Zone,
    margin: Option<(Pixels, Pixels, Pixels, Pixels)>,
    keyboard: Keyboard,
    display: Option<DisplayId>,
}

impl LayerSurface {
    /// A bar along the whole of `edge`, above application windows, which leave it its room.
    pub fn bar(namespace: impl Into<String>, edge: Edge, thickness: Pixels) -> Self {
        let (across, size) = match edge {
            Edge::Top | Edge::Bottom => (Anchor::LEFT | Anchor::RIGHT, size(px(0.), thickness)),
            Edge::Left | Edge::Right => (Anchor::TOP | Anchor::BOTTOM, size(thickness, px(0.))),
        };
        Self {
            level: Level::Top,
            anchor: edge.anchor() | across,
            size,
            zone: Zone::Reserve(thickness),
            keyboard: Keyboard::Never,
            ..Self::full(namespace)
        }
    }

    /// A sheet over the whole screen, bars included: quick settings, recent apps.
    pub fn sheet(namespace: impl Into<String>) -> Self {
        Self {
            level: Level::Overlay,
            zone: Zone::Ignore,
            ..Self::full(namespace)
        }
    }

    /// A home screen: behind application windows, up to the screen's edges.
    pub fn home(namespace: impl Into<String>) -> Self {
        Self {
            level: Level::Bottom,
            zone: Zone::Ignore,
            ..Self::full(namespace)
        }
    }

    /// A surface of a fixed size held to `edges`, or centered with none: a notification, a
    /// keyboard.
    pub fn floating(
        namespace: impl Into<String>,
        edges: impl IntoIterator<Item = Edge>,
        size: Size<Pixels>,
    ) -> Self {
        Self {
            level: Level::Overlay,
            anchor: edges
                .into_iter()
                .fold(Anchor::empty(), |all, edge| all | edge.anchor()),
            size,
            keyboard: Keyboard::Never,
            ..Self::full(namespace)
        }
    }

    fn full(namespace: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            level: Level::Top,
            anchor: Anchor::all(),
            size: Size::default(),
            zone: Zone::Respect,
            margin: None,
            keyboard: Keyboard::OnDemand,
            display: None,
        }
    }

    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn zone(mut self, zone: Zone) -> Self {
        self.zone = zone;
        self
    }

    pub fn keyboard(mut self, keyboard: Keyboard) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// Distances from the edges the surface touches.
    pub fn margin(mut self, top: Pixels, right: Pixels, bottom: Pixels, left: Pixels) -> Self {
        self.margin = Some((top, right, bottom, left));
        self
    }

    /// The display to open on. Without it the compositor chooses.
    pub fn display(mut self, display: DisplayId) -> Self {
        self.display = Some(display);
        self
    }

    /// The options to open this surface with `App::open_window`, if the compositor would take it.
    pub fn window_options(self) -> Result<WindowOptions, LayerSurfaceError> {
        // The protocol sizes in whole pixels, so half a pixel is no size at all.
        if self.size.width < px(1.) && !self.anchor.contains(Anchor::LEFT | Anchor::RIGHT) {
            return Err(LayerSurfaceError::NoWidth);
        }
        if self.size.height < px(1.) && !self.anchor.contains(Anchor::TOP | Anchor::BOTTOM) {
            return Err(LayerSurfaceError::NoHeight);
        }
        Ok(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: self.size,
            })),
            titlebar: None,
            display_id: self.display,
            window_background: WindowBackgroundAppearance::Transparent,
            kind: WindowKind::LayerShell(LayerShellOptions {
                namespace: self.namespace,
                layer: match self.level {
                    Level::Background => Layer::Background,
                    Level::Bottom => Layer::Bottom,
                    Level::Top => Layer::Top,
                    Level::Overlay => Layer::Overlay,
                },
                anchor: self.anchor,
                exclusive_zone: Some(match self.zone {
                    Zone::Reserve(room) => room,
                    Zone::Respect => px(0.),
                    Zone::Ignore => px(-1.),
                }),
                exclusive_edge: None,
                margin: self.margin,
                keyboard_interactivity: match self.keyboard {
                    Keyboard::Never => KeyboardInteractivity::None,
                    Keyboard::OnDemand => KeyboardInteractivity::OnDemand,
                    Keyboard::Exclusive => KeyboardInteractivity::Exclusive,
                },
            }),
            ..WindowOptions::default()
        })
    }

    /// Opens the surface. The task fails with GPUI's `LayerShellNotSupportedError` on a compositor
    /// without layer-shell.
    pub fn open<V: Render + 'static>(
        self,
        cx: &mut App,
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Result<Task<gpui_kit::Result<WindowHandle<V>>>, LayerSurfaceError> {
        Ok(cx.open_window(self.window_options()?, build))
    }
}
