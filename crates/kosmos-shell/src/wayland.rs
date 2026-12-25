use std::io::ErrorKind;
use std::marker::PhantomData;
use std::os::unix::net::UnixStream;
use std::thread::JoinHandle;

use gpui_kit::{App, Task, Window};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;
use wayland_backend::client::{Backend, ObjectId, WaylandError};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, EventQueue, Proxy};

/// Why a window's Wayland connection or surface isn't available.
#[derive(Debug, thiserror::Error)]
pub enum WaylandLinkError {
    #[error("the window isn't on Wayland")]
    NotWayland,
    #[error("the window is on another Wayland connection")]
    OtherConnection,
    #[error("the thread that waits for Wayland events didn't start")]
    Thread(#[source] std::io::Error),
}

/// GPUI's own Wayland connection, to bind protocols GPUI doesn't know and attach them to its
/// windows. The published GPUI is enough: this needs no patch.
///
/// # Rules
///
/// - **Queue**: create your own with `connection().new_event_queue()` and create every object on
///   it. GPUI's objects stay on GPUI's queue: never `set_data` or destroy one, `wl_surface`
///   included. Receive events with [`listen`](Self::listen). A blocking `roundtrip` of your queue
///   is fine for the first bind, not while a gesture or an animation runs.
/// - **Thread**: requests may go from any thread, but a window's surface state is double-buffered
///   and GPUI commits it. Change it on the GPUI thread; it applies with GPUI's next commit, so ask
///   for a frame (`window.refresh()`) or call `surface.commit()` yourself.
/// - **Never commit before the first configure**, and never attach a buffer: GPUI draws.
/// - **Who destroys what**: whoever creates an object destroys it. Objects made from a surface go
///   before its window closes (`Window::on_window_should_close`, or the view's `on_release`),
///   because GPUI destroys the `wl_surface` with the window.
/// - **End**: see the safety section of [`WaylandLink::of`].
pub struct WaylandLink {
    connection: Connection,
    /// Stays on the GPUI thread, which is the one that can uphold the contract of `of`.
    _not_send: PhantomData<*const ()>,
}

impl WaylandLink {
    /// The connection `window` lives on. One link is enough for every window of the application.
    ///
    /// # Safety
    ///
    /// GPUI owns the connection and closes it when the application ends or leaves Wayland. The
    /// link, every clone of [`connection`](Self::connection), every queue and every [`EventPump`]
    /// must be dropped before that, and no object obtained through them may be used after. Keep
    /// them in one place and drop them in `App::on_app_quit` at the latest.
    pub unsafe fn of(window: &Window) -> Result<Self, WaylandLinkError> {
        let display = display_ptr(window)?;
        // SAFETY: GPUI returned a live `wl_display`, and the caller drops everything that uses it
        // before GPUI disconnects.
        let backend = unsafe { Backend::from_foreign_display(display.cast()) };
        Ok(Self {
            connection: Connection::from_backend(backend),
            _not_send: PhantomData,
        })
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// The `wl_surface` of `window`, to pass to a protocol. After the window closes the object is
    /// dead and requests on it do nothing.
    pub fn surface(&self, window: &Window) -> Result<WlSurface, WaylandLinkError> {
        if display_ptr(window)? != self.connection.backend().display_ptr().cast() {
            return Err(WaylandLinkError::OtherConnection);
        }
        let handle =
            HasWindowHandle::window_handle(window).map_err(|_| WaylandLinkError::NotWayland)?;
        let RawWindowHandle::Wayland(handle) = handle.as_raw() else {
            return Err(WaylandLinkError::NotWayland);
        };
        // SAFETY: the pointer is the live `wl_surface` of a window we hold a reference to. GPUI
        // made it with this same wayland-backend, so the id shares GPUI's liveness flag and turns
        // invalid when the window destroys the surface.
        let id =
            unsafe { ObjectId::from_ptr(WlSurface::interface(), handle.surface.as_ptr().cast()) }
                .map_err(|_| WaylandLinkError::NotWayland)?;
        WlSurface::from_id(&self.connection, id).map_err(|_| WaylandLinkError::NotWayland)
    }

    /// Delivers the events of `queue` to `state` on the GPUI thread, until the pump is dropped or
    /// the connection fails.
    ///
    /// Handlers run outside any GPUI update: give `state` an `AsyncApp` (`cx.to_async()`) and call
    /// its `update`. With nothing to read nothing wakes up.
    pub fn listen<S: 'static>(
        &self,
        mut queue: EventQueue<S>,
        mut state: S,
        cx: &App,
    ) -> Result<EventPump, WaylandLinkError> {
        // Whoever reads the socket files our events in this connection's libwayland queue, without
        // telling anyone. The thread moves them to `queue`, which wakes the task below.
        let (stop, stopped) = UnixStream::pair().map_err(WaylandLinkError::Thread)?;
        let connection = self.connection.clone();
        let reader = std::thread::Builder::new()
            .name("wayland-link".into())
            .spawn(move || read_events(connection, stopped))
            .map_err(WaylandLinkError::Thread)?;
        let task = cx.spawn(async move |_| {
            // It resolves only on a connection error, which GPUI meets and reports on its own.
            let _ = std::future::poll_fn(|cx| queue.poll_dispatch_pending(cx, &mut state)).await;
        });
        let _ = self.connection.flush();
        Ok(EventPump {
            _task: task,
            stop: Some(stop),
            reader: Some(reader),
        })
    }
}

/// Delivers events while it lives. See [`WaylandLink::listen`].
#[must_use = "events stop when the pump is dropped"]
pub struct EventPump {
    _task: Task<()>,
    stop: Option<UnixStream>,
    reader: Option<JoinHandle<()>>,
}

impl Drop for EventPump {
    fn drop(&mut self) {
        // Closing our end wakes the reader. Waiting for it keeps the contract of `of`: it holds a
        // clone of the connection.
        self.stop.take();
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
    }
}

fn read_events(connection: Connection, stopped: UnixStream) {
    loop {
        // libwayland lets several threads wait on one socket if each announces itself first.
        let Some(guard) = connection.prepare_read() else {
            if connection.backend().dispatch_inner_queue().is_err() {
                return;
            }
            continue;
        };
        let (readable, stop) = {
            let socket = guard.connection_fd();
            let mut fds = [
                PollFd::new(&socket, PollFlags::IN),
                PollFd::new(&stopped, PollFlags::IN),
            ];
            match poll(&mut fds, None) {
                Ok(_) => {}
                Err(Errno::INTR) => continue,
                Err(_) => return,
            }
            (!fds[0].revents().is_empty(), !fds[1].revents().is_empty())
        };
        if stop {
            return;
        }
        if readable {
            match guard.read() {
                Ok(_) => {}
                // GPUI read it first.
                Err(WaylandError::Io(error)) if error.kind() == ErrorKind::WouldBlock => {}
                Err(_) => return,
            }
        }
    }
}

fn display_ptr(window: &Window) -> Result<*mut std::ffi::c_void, WaylandLinkError> {
    let handle =
        HasDisplayHandle::display_handle(window).map_err(|_| WaylandLinkError::NotWayland)?;
    match handle.as_raw() {
        RawDisplayHandle::Wayland(handle) => Ok(handle.display.as_ptr()),
        _ => Err(WaylandLinkError::NotWayland),
    }
}
