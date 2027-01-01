//! Every finger on a window from the moment it lands, for an on-screen keyboard.
//!
//! GPUI follows one finger and clicks when it lifts; its elements don't see raw touches. Needs
//! Kosmos's copy of `gpui_platform_linux` (`patches/README.md`).
//!
//! For the keyboard of `kosmos` (`TouchKeyboard`), in a window of its own:
//!
//! ```ignore
//! let keyboard = keyboard.downgrade(); // the view that keeps `touches` usually owns the keyboard too
//! let touches = raw_touch::listen(window, cx, TouchRoute::Take, move |touch, window, cx| {
//!     let _ = keyboard.update(cx, |keyboard, cx| {
//!         keyboard.handle_touch(touch.id, touch.phase, touch.position, window, cx)
//!     });
//! });
//! ```
//!
//! Dropping `touches` with a finger down: call `TouchKeyboard::cancel_touches`.

use gpui_kit::{App, TouchEvent, Window};
use gpui_platform_linux::raw_touch as platform;

pub use platform::{TouchRoute, event_time};

/// Sends the touches that begin in `window` from now on to `listener`: a distinct id for each
/// finger, positions in the window's logical pixels. A window has one listener, the last.
///
/// Every finger ends with `Ended` or `Cancelled` (`Cancelled` for all when the compositor takes
/// the gesture), unless the window closes or the subscription is dropped first: then forget the
/// fingers that were down. With [`TouchRoute::Take`] nothing in the window gets clicks from touch.
pub fn listen(
    window: &Window,
    cx: &App,
    route: TouchRoute,
    mut listener: impl FnMut(&TouchEvent, &mut Window, &mut App) + 'static,
) -> RawTouchSubscription {
    let handle = window.window_handle();
    let mut app = cx.to_async();
    RawTouchSubscription(platform::listen(handle.window_id(), route, move |touch| {
        // Wayland events arrive outside any update, like GPUI's own input, so this isn't nested.
        let updated = handle.update(&mut app, |_, window, cx| listener(touch, window, cx));
        if let Err(error) = updated {
            log::warn!("a touch was lost: {error:#}");
        }
    }))
}

/// Receives touches while it lives.
#[must_use = "touches stop when the subscription is dropped"]
pub struct RawTouchSubscription(platform::TouchListenerId);

impl Drop for RawTouchSubscription {
    fn drop(&mut self) {
        platform::unlisten(self.0);
    }
}
