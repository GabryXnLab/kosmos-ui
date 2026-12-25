//! The lock screen, on `ext-session-lock-v1`.
//!
//! The compositor hides everything and shows only the lock surfaces. **Only [`unlock`] unlocks**:
//! if the application quits, crashes or closes its windows, the compositor keeps the session
//! locked, and a new process has to lock again and then unlock. Nothing here unlocks in a `Drop`.
//!
//! Needs Kosmos's copy of `gpui_platform_linux` (`patches/README.md`).

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::layer_shell::LayerShellOptions;
use gpui_kit::{
    AnyWindowHandle, App, DisplayEvent, DisplayId, Entity, Global, Render, Subscription, Window,
    WindowKind, WindowOptions,
};
use gpui_platform_linux::session_lock as platform;

pub use platform::{SessionLockError, SessionLockEvent};

struct LockWindows {
    windows: Vec<(DisplayId, AnyWindowHandle)>,
    _displays: Subscription,
}

impl Global for LockWindows {}

/// Asks the compositor to lock the session, and opens a window built by `build` on every display,
/// the ones connected later included.
///
/// The session is locked when `on_event` gets [`SessionLockEvent::Locked`], not when this returns:
/// wait for it before suspending. On [`SessionLockEvent::Finished`] the compositor refused or ended
/// the lock, and the windows are already closing.
pub fn lock<V: Render + 'static>(
    cx: &mut App,
    build: impl Fn(DisplayId, &mut Window, &mut App) -> Entity<V> + 'static,
    on_event: impl FnMut(SessionLockEvent, &mut App) + 'static,
) -> Result<(), SessionLockError> {
    let on_event = Rc::new(RefCell::new(on_event));
    let app = cx.to_async();
    platform::lock(move |event| {
        // Called while GPUI dispatches Wayland events: the app hears of it in a task of its own.
        let on_event = on_event.clone();
        app.spawn(async move |cx| {
            cx.update(|cx| {
                if event == SessionLockEvent::Finished {
                    close_windows(cx);
                }
                (on_event.borrow_mut())(event, cx);
            });
        })
        .detach();
    })?;

    let build = Rc::new(build);
    let displays = cx.observe_displays({
        let build = build.clone();
        move |event, cx| match event {
            DisplayEvent::Added(display) => open_window(display, build.clone(), cx),
            DisplayEvent::Removed(display) => {
                let windows = &mut cx.global_mut::<LockWindows>().windows;
                if let Some(index) = windows.iter().position(|(on, _)| *on == display) {
                    let (_, window) = windows.remove(index);
                    close_window(window, cx);
                }
            }
            DisplayEvent::Changed { .. } => {}
            // `DisplayEvent` è `#[non_exhaustive]`.
            _ => {}
        }
    });
    cx.set_global(LockWindows {
        windows: Vec::new(),
        _displays: displays,
    });
    for display in cx.displays() {
        open_window(display.id(), build.clone(), cx);
    }
    Ok(())
}

/// Unlocks the session and closes the lock windows. Call it only after verifying the user.
///
/// Fails without side effects before [`SessionLockEvent::Locked`]. When it returns, the compositor
/// has processed the request.
pub fn unlock(cx: &mut App) -> Result<(), SessionLockError> {
    platform::unlock()?;
    close_windows(cx);
    Ok(())
}

fn open_window<V: Render + 'static>(
    display: DisplayId,
    build: Rc<impl Fn(DisplayId, &mut Window, &mut App) -> Entity<V> + 'static>,
    cx: &mut App,
) {
    let options = WindowOptions {
        titlebar: None,
        display_id: Some(display),
        kind: WindowKind::LayerShell(LayerShellOptions {
            namespace: platform::LOCK_SURFACE_NAMESPACE.into(),
            ..LayerShellOptions::default()
        }),
        ..WindowOptions::default()
    };
    let window = cx.open_window(options, move |window, cx| build(display, window, cx));
    cx.spawn(async move |cx| match window.await {
        Ok(window) => cx.update(|cx| {
            if cx.has_global::<LockWindows>() {
                let windows = &mut cx.global_mut::<LockWindows>().windows;
                windows.push((display, window.into()));
            } else {
                close_window(window.into(), cx);
            }
        }),
        // The compositor shows a solid color on this display: locked, just not pretty.
        Err(error) => log::error!("no lock window on {display:?}: {error:#}"),
    })
    .detach();
}

fn close_windows(cx: &mut App) {
    if cx.has_global::<LockWindows>() {
        for (_, window) in cx.remove_global::<LockWindows>().windows {
            close_window(window, cx);
        }
    }
}

/// Deferred, because the window may be the one whose event is being handled.
fn close_window(window: AnyWindowHandle, cx: &mut App) {
    cx.defer(move |cx| {
        // An error means the window is already gone.
        let _ = window.update(cx, |_, window, _| window.remove_window());
    });
}
