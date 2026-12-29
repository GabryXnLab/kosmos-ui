//! Screen lock through `ext-session-lock-v1`.
//!
//! Not part of the published crate: added by Kosmos, under the same Apache-2.0 license (see
//! `patches/README.md` in its repository).
//!
//! GPUI has no window kind for a lock surface, so a [`gpui::WindowKind::LayerShell`] window whose
//! namespace is [`LOCK_SURFACE_NAMESPACE`] becomes one, on the output its `display_id` names. Its
//! other layer-shell options are ignored: the compositor decides size and stacking.
//!
//! Everything here belongs to the thread that runs the GPUI application.

use std::{cell::RefCell, rc::Rc};

use wayland_backend::client::ObjectId;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop,
    globals::GlobalList,
    protocol::{wl_output, wl_surface},
};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_surface_v1::{self, ExtSessionLockSurfaceV1},
    ext_session_lock_v1::{self, ExtSessionLockV1},
};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1;

use super::client::{WaylandClientStatePtr, get_window};

/// The layer-shell namespace that asks for a lock surface instead of a layer surface.
pub const LOCK_SURFACE_NAMESPACE: &str = "gpui/ext-session-lock-v1";

/// What the compositor said about the lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionLockEvent {
    /// The session is locked, and nothing of it is visible on any output.
    Locked,
    /// The compositor refused the lock or ended it. The lock is over: close its windows.
    Finished,
}

/// Why a lock request was not made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionLockError {
    /// The application isn't connected to a Wayland compositor from this thread.
    NotWayland,
    /// The compositor doesn't offer `ext_session_lock_manager_v1`.
    NotSupported,
    /// This application already asked for a lock.
    AlreadyActive,
    /// No `Locked` event has arrived, and unlocking before it is a protocol error.
    NotLocked,
}

impl std::fmt::Display for SessionLockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotWayland => "not connected to a Wayland compositor",
            Self::NotSupported => "the compositor doesn't support ext_session_lock_manager_v1",
            Self::AlreadyActive => "a session lock is already active",
            Self::NotLocked => "the compositor hasn't locked the session",
        })
    }
}

impl std::error::Error for SessionLockError {}

type EventHandler = Rc<RefCell<dyn FnMut(SessionLockEvent)>>;

/// The lock of one connection, kept in its client state. Dropping it sends nothing: a client that
/// goes away while the session is locked must leave it locked.
pub(super) struct SessionLock {
    manager: Option<ExtSessionLockManagerV1>,
    qh: QueueHandle<WaylandClientStatePtr>,
    active: Option<ActiveLock>,
}

struct ActiveLock {
    lock: ExtSessionLockV1,
    locked: bool,
    on_event: EventHandler,
    /// Each output's lock surface: a second one for the same output is a fatal protocol error.
    surfaces: Vec<(ObjectId, ObjectId)>,
}

impl SessionLock {
    pub(super) fn bind(globals: &GlobalList, qh: &QueueHandle<WaylandClientStatePtr>) -> Self {
        Self {
            manager: globals.bind(qh, 1..=1, ()).ok(),
            qh: qh.clone(),
            active: None,
        }
    }

    /// The lock a new surface on `output` would belong to, or why there can't be one.
    pub(super) fn lock_for(
        &self,
        output: Option<&wl_output::WlOutput>,
    ) -> anyhow::Result<ExtSessionLockV1> {
        let active = self
            .active
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("a lock surface needs an active session lock"))?;
        let output = output
            .ok_or_else(|| anyhow::anyhow!("a lock surface needs the display it covers"))?
            .id();
        anyhow::ensure!(
            active.surfaces.iter().all(|(taken, _)| *taken != output),
            "this display already has a lock surface"
        );
        Ok(active.lock.clone())
    }

    pub(super) fn surface_opened(&mut self, output: ObjectId, surface: ObjectId) {
        if let Some(active) = &mut self.active {
            active.surfaces.push((output, surface));
        }
    }

    pub(super) fn surface_closed(&mut self, surface: &ObjectId) {
        if let Some(active) = &mut self.active {
            active.surfaces.retain(|(_, open)| open != surface);
        }
    }
}

thread_local! {
    static CLIENT: RefCell<Option<WaylandClientStatePtr>> = const { RefCell::new(None) };
}

/// Makes `client` the connection [`lock`] and [`unlock`] act on.
pub(super) fn set_client(client: WaylandClientStatePtr) {
    CLIENT.set(Some(client));
}

pub(super) fn client() -> Option<Rc<RefCell<super::client::WaylandClientState>>> {
    CLIENT.with_borrow(|client| client.as_ref().and_then(|client| client.try_get_client()))
}

fn with_session_lock<R>(
    f: impl FnOnce(&mut SessionLock) -> Result<R, SessionLockError>,
) -> Result<R, SessionLockError> {
    let client = client().ok_or(SessionLockError::NotWayland)?;
    let mut state = client.borrow_mut();
    f(&mut state.session_lock)
}

/// Asks the compositor to lock the session. Open one lock surface per display right after it:
/// the compositor may wait for them before it reports [`SessionLockEvent::Locked`].
///
/// `on_event` runs while Wayland events are dispatched, outside any GPUI update.
pub fn lock(on_event: impl FnMut(SessionLockEvent) + 'static) -> Result<(), SessionLockError> {
    with_session_lock(|session| {
        if session.active.is_some() {
            return Err(SessionLockError::AlreadyActive);
        }
        let manager = session
            .manager
            .as_ref()
            .ok_or(SessionLockError::NotSupported)?;
        session.active = Some(ActiveLock {
            lock: manager.lock(&session.qh, ()),
            locked: false,
            on_event: Rc::new(RefCell::new(on_event)),
            surfaces: Vec::new(),
        });
        Ok(())
    })
}

/// Unlocks the session. Close the lock surfaces after it.
///
/// Returns once the compositor has processed the request, so the process may exit right away.
/// This is the only thing that unlocks: closing windows, quitting or crashing doesn't.
pub fn unlock() -> Result<(), SessionLockError> {
    let lock = with_session_lock(|session| {
        if !session.active.as_ref().is_some_and(|active| active.locked) {
            return Err(SessionLockError::NotLocked);
        }
        let active = session.active.take().ok_or(SessionLockError::NotLocked)?;
        Ok(active.lock)
    })?;
    lock.unlock_and_destroy();
    // Events read meanwhile are only queued, so no GPUI callback runs inside the roundtrip.
    if let Some(backend) = lock.backend().upgrade()
        && let Err(error) = Connection::from_backend(backend).roundtrip()
    {
        log::error!("the compositor may not have processed the unlock: {error}");
    }
    Ok(())
}

delegate_noop!(WaylandClientStatePtr: ignore ExtSessionLockManagerV1);

impl Dispatch<ExtSessionLockV1, ()> for WaylandClientStatePtr {
    fn event(
        this: &mut Self,
        lock: &ExtSessionLockV1,
        event: ext_session_lock_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let client = this.get_client();
        let mut state = client.borrow_mut();
        let session = &mut state.session_lock;
        let Some(active) = session
            .active
            .as_mut()
            .filter(|active| active.lock == *lock)
        else {
            return;
        };
        let on_event = active.on_event.clone();
        let event = match event {
            ext_session_lock_v1::Event::Locked => {
                active.locked = true;
                SessionLockEvent::Locked
            }
            ext_session_lock_v1::Event::Finished => {
                // The compositor ended the lock itself; the protocol asks for the destructor that
                // matches whether `locked` was ever sent.
                if active.locked {
                    lock.unlock_and_destroy();
                } else {
                    lock.destroy();
                }
                session.active = None;
                SessionLockEvent::Finished
            }
            _ => return,
        };
        drop(state);
        (on_event.borrow_mut())(event);
    }
}

impl Dispatch<ExtSessionLockSurfaceV1, ObjectId> for WaylandClientStatePtr {
    fn event(
        this: &mut Self,
        _: &ExtSessionLockSurfaceV1,
        event: ext_session_lock_surface_v1::Event,
        surface_id: &ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let client = this.get_client();
        let Some(window) = get_window(&mut client.borrow_mut(), surface_id) else {
            return;
        };
        if let ext_session_lock_surface_v1::Event::Configure {
            serial,
            width,
            height,
        } = event
        {
            // Both protocols configure with a serial and an exact size.
            window.handle_layersurface_event(zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            });
        }
    }
}

/// Gives `surface` the lock role on `output`. It must not be committed before its first configure.
pub(super) fn lock_surface(
    lock: &ExtSessionLockV1,
    surface: &wl_surface::WlSurface,
    output: &wl_output::WlOutput,
    qh: &QueueHandle<WaylandClientStatePtr>,
) -> ExtSessionLockSurfaceV1 {
    lock.get_lock_surface(surface, output, qh, surface.id())
}

/// Whether `kind` asks for a lock surface.
pub(super) fn is_lock_surface(kind: &gpui::WindowKind) -> bool {
    matches!(kind, gpui::WindowKind::LayerShell(options) if options.namespace == LOCK_SURFACE_NAMESPACE)
}
