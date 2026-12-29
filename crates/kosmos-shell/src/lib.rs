//! Wayland surfaces for a system shell built with GPUI: bars, sheets and home screens on
//! layer-shell ([`LayerSurface`], [`Expanding`]), the lock screen (`session_lock`, feature `session-lock`), each
//! finger on a window (`raw_touch`, feature `raw-touch`), a surface the user moves (feature `movable`) and the Wayland connection of a window, to bind private protocols ([`WaylandLink`]).
//!
//! Optional: `kosmos` doesn't depend on it, and it is empty on anything but Linux.
#![cfg(target_os = "linux")]

mod expanding;
mod layer;
#[cfg(feature = "movable")]
mod icon;
#[cfg(feature = "raw-touch")]
pub mod raw_touch;
#[cfg(feature = "session-lock")]
pub mod session_lock;
mod wayland;

pub use expanding::{Expanding, Form};
#[cfg(feature = "movable")]
pub use icon::IconEvent;
pub use layer::{Edge, Keyboard, LayerSurface, LayerSurfaceError, Level, Zone};
pub use wayland::{EventPump, WaylandLink, WaylandLinkError};
