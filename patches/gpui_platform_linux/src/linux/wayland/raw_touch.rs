//! Every touch of a window, finger by finger, before gesture recognition.
//!
//! Not part of the published crate: added by Kosmos, under the same Apache-2.0 license (see
//! `patches/README.md` in its repository).
//!
//! GPUI's recognizer follows one finger and clicks when it lifts, and elements never see the raw
//! events. An on-screen keyboard needs each finger as it lands. Without a listener nothing
//! changes. Everything here belongs to the thread that runs the GPUI application.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{TouchEvent, TouchId, TouchPhase, WindowId};

/// Whether GPUI also gets the touches a listener receives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchRoute {
    /// The listener sees each event first, then GPUI recognizes gestures as usual.
    Observe,
    /// Only the listener gets them: no clicks, pans or long presses.
    Take,
}

/// Names a registration, for [`unlisten`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchListenerId(u64);

type Callback = Rc<RefCell<dyn FnMut(&TouchEvent)>>;

struct Listener {
    id: TouchListenerId,
    window: WindowId,
    route: TouchRoute,
    callback: Callback,
}

/// A finger that landed while its window had a listener. Who gets it is settled then: a gesture
/// GPUI saw begin must also end there, and one it never saw must not.
struct Finger {
    touch: TouchId,
    listener: TouchListenerId,
    window: WindowId,
    route: TouchRoute,
}

#[derive(Default)]
struct RawTouch {
    next_id: u64,
    listeners: Vec<Listener>,
    fingers: Vec<Finger>,
}

thread_local! {
    static RAW_TOUCH: RefCell<RawTouch> = RefCell::default();
    static EVENT_TIME: Cell<Option<Duration>> = const { Cell::new(None) };
}

/// When the finger did what is being delivered now, on the compositor's clock (only differences
/// mean something). Also set while GPUI's elements get the click of a tap, with or without a
/// listener. `None` outside a touch, and for a cancelled one.
///
/// A busy application gets touches late and close together: time a gesture with this, not with
/// the moment it is handled.
pub fn event_time() -> Option<Duration> {
    EVENT_TIME.get()
}

pub(super) fn set_event_time(time: Option<Duration>) {
    EVENT_TIME.set(time);
}

/// Sends the touches that begin in `window` from now on to `callback`, replacing its previous
/// listener. It goes away with the window; fingers still down then get no further event.
///
/// `callback` runs while Wayland events are dispatched, outside any GPUI update.
pub fn listen(
    window: WindowId,
    route: TouchRoute,
    callback: impl FnMut(&TouchEvent) + 'static,
) -> TouchListenerId {
    RAW_TOUCH.with_borrow_mut(|raw| {
        raw.next_id += 1;
        let id = TouchListenerId(raw.next_id);
        raw.listeners.retain(|listener| listener.window != window);
        raw.listeners.push(Listener {
            id,
            window,
            route,
            callback: Rc::new(RefCell::new(callback)),
        });
        id
    })
}

/// Removes a listener. Does nothing if another one already replaced it.
pub fn unlisten(id: TouchListenerId) {
    RAW_TOUCH.with_borrow_mut(|raw| raw.listeners.retain(|listener| listener.id != id));
}

/// Hands `event` to the window's listener, if any, and returns whether GPUI gets it too.
pub(super) fn dispatch(window: WindowId, event: &TouchEvent) -> bool {
    let (callback, route) = RAW_TOUCH
        .with_borrow_mut(|raw| {
            if event.phase == TouchPhase::Started {
                let listener = raw.listeners.iter().find(|on| on.window == window)?;
                raw.fingers.push(Finger {
                    touch: event.id,
                    listener: listener.id,
                    window,
                    route: listener.route,
                });
                return Some((Some(listener.callback.clone()), listener.route));
            }
            let index = raw.fingers.iter().position(|on| on.touch == event.id)?;
            let (listener, route) = (raw.fingers[index].listener, raw.fingers[index].route);
            if matches!(event.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                raw.fingers.remove(index);
            }
            let listener = raw.listeners.iter().find(|on| on.id == listener);
            Some((listener.map(|on| on.callback.clone()), route))
        })
        .unwrap_or((None, TouchRoute::Observe));
    // No borrow of the registry is held: the callback may listen or unlisten.
    if let Some(callback) = callback {
        (callback.borrow_mut())(event);
    }
    route == TouchRoute::Observe
}

pub(super) fn window_closed(window: WindowId) {
    RAW_TOUCH.with_borrow_mut(|raw| {
        raw.listeners.retain(|listener| listener.window != window);
        raw.fingers.retain(|finger| finger.window != window);
    });
}
