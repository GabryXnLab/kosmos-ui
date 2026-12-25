//! Wayland surfaces for a system shell built with GPUI: bars, sheets and home screens on
//! layer-shell ([`LayerSurface`]), the lock screen (`session_lock`, feature `session-lock`), each
//! finger on a window (`raw_touch`, feature `raw-touch`) and the Wayland connection of a window, to bind private protocols ([`WaylandLink`]).
//!
//! Optional: `kosmos` doesn't depend on it, and it is empty on anything but Linux.
#![cfg(target_os = "linux")]

mod layer;
#[cfg(feature = "raw-touch")]
pub mod raw_touch;
#[cfg(feature = "session-lock")]
pub mod session_lock;
mod wayland;

pub use layer::{Edge, Keyboard, LayerSurface, LayerSurfaceError, Level, Zone};
pub use wayland::{EventPump, WaylandLink, WaylandLinkError};
