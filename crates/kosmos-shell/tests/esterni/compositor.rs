//! Compositore di prova senza schermo, in un filo del processo di prova: quanto basta a GPUI per aprire finestre
//! layer-shell e di blocco e disegnarci. I buffer non si leggono mai. Ciò che un compositore vero punirebbe chiudendo
//! la connessione esce come `Event::Violation`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use wayland_protocols::ext::session_lock::v1::server::{
    ext_session_lock_manager_v1::{self, ExtSessionLockManagerV1},
    ext_session_lock_surface_v1::{self, ExtSessionLockSurfaceV1},
    ext_session_lock_v1::{self, ExtSessionLockV1},
};
use wayland_protocols::wp::text_input::zv3::server::{
    zwp_text_input_manager_v3::{self, ZwpTextInputManagerV3},
    zwp_text_input_v3::{self, ContentHint, ContentPurpose, ZwpTextInputV3},
};
use wayland_protocols::xdg::shell::server::xdg_surface::{self, XdgSurface};
use wayland_protocols::xdg::shell::server::xdg_toplevel::{self, XdgToplevel};
use wayland_protocols::xdg::shell::server::xdg_wm_base::{self, XdgWmBase};
use wayland_protocols_wlr::layer_shell::v1::server::{
    zwlr_layer_shell_v1::{self, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, ZwlrLayerSurfaceV1},
};
use wayland_server::backend::{ClientData, ClientId, DisconnectReason, ObjectId};
use wayland_server::protocol::{
    wl_buffer::{self, WlBuffer},
    wl_callback::{self, WlCallback},
    wl_compositor::{self, WlCompositor},
    wl_keyboard::{self, WlKeyboard},
    wl_output::{self, WlOutput},
    wl_pointer::{self, WlPointer},
    wl_region::{self, WlRegion},
    wl_seat::{self, WlSeat},
    wl_shm::{self, WlShm},
    wl_shm_pool::{self, WlShmPool},
    wl_surface::{self, WlSurface},
    wl_touch::{self, WlTouch},
};
use wayland_server::{
    Client, DataInit, Dispatch, Display, DisplayHandle, GlobalDispatch, ListeningSocket, New,
    Resource, WEnum,
};

pub const WIDTH: i32 = 480;
pub const HEIGHT: i32 = 800;

#[derive(Debug)]
pub enum Event {
    LayerConfigured {
        namespace: String,
        size: (i32, i32),
        zone: i32,
        overlay: bool,
        keyboard: bool,
    },
    /// Una superficie layer è stata messa qui, con un commit che cambia i margini o la misura.
    LayerAt {
        origin: (i32, i32),
        size: (i32, i32),
    },
    /// Una superficie layer ha mostrato il primo buffer.
    Mapped,
    LockMapped,
    /// Un commit di text-input acceso: ciò che il metodo di scrittura sa del campo.
    TextInput(ContentHint, ContentPurpose),
    Unlocked,
    ClientGone,
    Violation(String),
}

enum Order {
    Locked,
    Focus,
    /// Il puntatore, in coordinate dello schermo.
    Pointer(f64, f64),
    Button(bool),
    Down(i32, f64, f64),
    Up(i32),
    Cancel,
}

pub struct Compositor {
    pub events: Receiver<Event>,
    orders: Option<Sender<Order>>,
    thread: Option<JoinHandle<()>>,
    socket: PathBuf,
    _dir: tempfile::TempDir,
}

impl Compositor {
    pub fn start() -> Self {
        Self::launch(false, false)
    }

    /// Con una tastiera nel seat e text-input-v3: GPUI chiede il secondo solo se c'è la prima.
    pub fn start_with_keyboard() -> Self {
        Self::launch(true, false)
    }

    /// Con un mouse nel seat.
    #[allow(dead_code)]
    pub fn start_with_pointer() -> Self {
        Self::launch(false, true)
    }

    fn launch(keyboard: bool, pointer: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("wayland-prova");
        let listener = ListeningSocket::bind_absolute(socket.clone()).unwrap();
        let (events, received) = channel();
        let (orders, taken) = channel();
        let thread = std::thread::spawn(move || serve(listener, events, taken, keyboard, pointer));
        Self {
            events: received,
            orders: Some(orders),
            thread: Some(thread),
            socket,
            _dir: dir,
        }
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    pub fn send_locked(&self) {
        self.order(Order::Locked);
    }

    /// Dà il fuoco della tastiera e del testo all'ultima superficie comparsa.
    pub fn focus(&self) {
        self.order(Order::Focus);
    }

    /// Porta il puntatore a questo punto dello schermo; la superficie lo riceve relativo a sé, com'è messa ora.
    pub fn pointer_to(&self, x: f64, y: f64) {
        self.order(Order::Pointer(x, y));
    }

    pub fn button(&self, down: bool) {
        self.order(Order::Button(down));
    }

    pub fn touch_down(&self, id: i32, x: f64, y: f64) {
        self.order(Order::Down(id, x, y));
    }

    pub fn touch_up(&self, id: i32) {
        self.order(Order::Up(id));
    }

    pub fn touch_cancel(&self) {
        self.order(Order::Cancel);
    }

    fn order(&self, order: Order) {
        self.orders
            .as_ref()
            .unwrap()
            .send(order)
            .expect("compositore vivo");
    }
}

impl Drop for Compositor {
    fn drop(&mut self) {
        self.orders.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn serve(
    listener: ListeningSocket,
    events: Sender<Event>,
    orders: Receiver<Order>,
    keyboard: bool,
    pointer: bool,
) {
    let mut display = Display::<State>::new().unwrap();
    let handle = display.handle();
    handle.create_global::<State, WlCompositor, _>(4, ());
    handle.create_global::<State, WlShm, _>(1, ());
    handle.create_global::<State, WlOutput, _>(3, ());
    handle.create_global::<State, WlSeat, _>(5, ());
    handle.create_global::<State, XdgWmBase, _>(1, ());
    handle.create_global::<State, ZwlrLayerShellV1, _>(4, ());
    handle.create_global::<State, ExtSessionLockManagerV1, _>(1, ());
    if keyboard {
        handle.create_global::<State, ZwpTextInputManagerV3, _>(1, ());
    }
    let mut state = State {
        events,
        keyboard,
        pointer,
        pointers: Vec::new(),
        pointer_at: (0., 0.),
        inside: false,
        held: false,
        outputs: Vec::new(),
        keyboards: Vec::new(),
        text_inputs: Vec::new(),
        content: PLAIN,
        enabled: false,
        clock: Instant::now(),
        serial: 0,
        surfaces: HashMap::new(),
        frames: Vec::new(),
        touches: Vec::new(),
        target: None,
        lock: None,
        locked: false,
    };
    loop {
        while let Ok(Some(stream)) = listener.accept() {
            let data = Arc::new(Watch(state.events.clone()));
            display.handle().insert_client(stream, data).unwrap();
        }
        loop {
            match orders.try_recv() {
                Ok(order) => state.obey(order),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if display.dispatch_clients(&mut state).is_err() {
            return;
        }
        let time = state.time();
        for frame in state.frames.drain(..) {
            frame.done(time);
        }
        let _ = display.flush_clients();
        std::thread::sleep(Duration::from_millis(4));
    }
}

/// GPUI apre una seconda connessione, breve, per scoprire la GPU: `ClientGone` vale per quella con una superficie.
struct Watch(Sender<Event>);

impl ClientData for Watch {
    fn disconnected(&self, _: ClientId, reason: DisconnectReason) {
        if let DisconnectReason::ProtocolError(error) = reason {
            let _ = self.0.send(Event::Violation(format!("{error:?}")));
        }
    }
}

enum Role {
    Layer {
        surface: ZwlrLayerSurfaceV1,
        namespace: String,
        size: (i32, i32),
        zone: i32,
        overlay: bool,
        keyboard: bool,
        anchor: zwlr_layer_surface_v1::Anchor,
        /// Sopra, destra, sotto, sinistra.
        margin: (i32, i32, i32, i32),
        origin: (i32, i32),
        shown_size: (i32, i32),
        /// La misura chiesta all'ultimo configure.
        configured: Option<(i32, i32)>,
    },
    Lock {
        acked: bool,
    },
}

#[derive(Default)]
struct Surface {
    role: Option<Role>,
    /// Il buffer da applicare al prossimo commit: `Some(None)` toglie quello mostrato.
    pending: Option<Option<WlBuffer>>,
    shown: Option<WlBuffer>,
    frames: Vec<WlCallback>,
}

/// Il tipo di un campo prima di `set_content_type`, e dopo ogni `enable`.
const PLAIN: (ContentHint, ContentPurpose) = (ContentHint::None, ContentPurpose::Normal);

struct State {
    events: Sender<Event>,
    keyboard: bool,
    pointer: bool,
    pointers: Vec<WlPointer>,
    pointer_at: (f64, f64),
    /// Il puntatore è sulla superficie, o l'ha premuta e non l'ha ancora lasciata.
    inside: bool,
    held: bool,
    outputs: Vec<WlOutput>,
    keyboards: Vec<WlKeyboard>,
    text_inputs: Vec<ZwpTextInputV3>,
    content: (ContentHint, ContentPurpose),
    enabled: bool,
    clock: Instant,
    serial: u32,
    surfaces: HashMap<ObjectId, Surface>,
    frames: Vec<WlCallback>,
    touches: Vec<WlTouch>,
    /// L'ultima superficie comparsa, che riceve i tocchi.
    target: Option<WlSurface>,
    lock: Option<ExtSessionLockV1>,
    locked: bool,
}

impl State {
    fn time(&self) -> u32 {
        self.clock.elapsed().as_millis() as u32
    }

    fn next_serial(&mut self) -> u32 {
        self.serial += 1;
        self.serial
    }

    fn tell(&self, event: Event) {
        let _ = self.events.send(event);
    }

    fn violation(&self, text: &str) {
        self.tell(Event::Violation(text.into()));
    }

    fn obey(&mut self, order: Order) {
        let (time, serial) = (self.time(), self.next_serial());
        if let Order::Locked = order {
            self.locked = true;
            self.lock.as_ref().expect("un blocco richiesto").locked();
            return;
        }
        if let Order::Focus = order {
            let target = self.target.as_ref().expect("una superficie mostrata");
            for keyboard in self.keyboards.iter().filter(|on| on.is_alive()) {
                keyboard.enter(serial, target, Vec::new());
            }
            for text_input in self.text_inputs.iter().filter(|on| on.is_alive()) {
                text_input.enter(target);
            }
            return;
        }
        if let Order::Pointer(..) | Order::Button(_) = order {
            self.point(order, time, serial);
            return;
        }
        for touch in self.touches.iter().filter(|touch| touch.is_alive()) {
            match order {
                Order::Down(id, x, y) => {
                    let target = self.target.as_ref().expect("una superficie mostrata");
                    touch.down(serial, time, target, id, x, y);
                    touch.frame();
                }
                Order::Up(id) => {
                    touch.up(serial, time, id);
                    touch.frame();
                }
                Order::Cancel => touch.cancel(),
                _ => {}
            }
        }
    }

    fn point(&mut self, order: Order, time: u32, serial: u32) {
        let target = self.target.clone().expect("una superficie mostrata");
        let Some(Role::Layer {
            origin, shown_size, ..
        }) = self
            .surfaces
            .get(&target.id())
            .and_then(|on| on.role.as_ref())
        else {
            return;
        };
        if let Order::Pointer(x, y) = order {
            self.pointer_at = (x, y);
        }
        let x = self.pointer_at.0 - f64::from(origin.0);
        let y = self.pointer_at.1 - f64::from(origin.1);
        let over = (0.0..f64::from(shown_size.0)).contains(&x)
            && (0.0..f64::from(shown_size.1)).contains(&y);
        let was = std::mem::replace(&mut self.inside, over || self.held);
        for pointer in self.pointers.iter().filter(|on| on.is_alive()) {
            match (was, self.inside) {
                (false, true) => pointer.enter(serial, &target, x, y),
                (true, false) => pointer.leave(serial, &target),
                (true, true) if matches!(order, Order::Pointer(..)) => pointer.motion(time, x, y),
                _ => {}
            }
            if let Order::Button(down) = order
                && self.inside
            {
                let state = if down {
                    wl_pointer::ButtonState::Pressed
                } else {
                    wl_pointer::ButtonState::Released
                };
                pointer.button(serial, time, 0x110, state);
            }
            pointer.frame();
        }
        if let Order::Button(down) = order {
            self.held = down && self.inside;
        }
    }

    fn commit(&mut self, wl_surface: &WlSurface) {
        let serial = self.next_serial();
        let Some(surface) = self.surfaces.get_mut(&wl_surface.id()) else {
            return;
        };
        let was_shown = surface.shown.is_some();
        if let Some(buffer) = surface.pending.take()
            && let Some(old) = std::mem::replace(&mut surface.shown, buffer)
            && surface.shown.as_ref() != Some(&old)
            && old.is_alive()
        {
            old.release();
        }
        self.frames.append(&mut surface.frames);
        let shown = surface.shown.is_some();
        let mut event = None;
        match &mut surface.role {
            Some(Role::Layer {
                surface,
                namespace,
                size,
                zone,
                overlay,
                keyboard,
                anchor,
                margin,
                origin,
                shown_size,
                configured,
            }) => {
                let exact = |asked: i32, all: i32| if asked == 0 { all } else { asked };
                let size_now = (exact(size.0, WIDTH), exact(size.1, HEIGHT));
                use zwlr_layer_surface_v1::Anchor;
                let along = |near: Anchor,
                             far: Anchor,
                             before: i32,
                             after: i32,
                             size: i32,
                             all: i32| {
                    match (anchor.contains(near), anchor.contains(far)) {
                        (true, false) => before,
                        (false, true) => all - size - after,
                        _ => (all - size) / 2,
                    }
                };
                let origin_now = (
                    along(
                        Anchor::Left,
                        Anchor::Right,
                        margin.3,
                        margin.1,
                        size_now.0,
                        WIDTH,
                    ),
                    along(
                        Anchor::Top,
                        Anchor::Bottom,
                        margin.0,
                        margin.2,
                        size_now.1,
                        HEIGHT,
                    ),
                );
                if (origin_now, size_now) != (*origin, *shown_size) {
                    (*origin, *shown_size) = (origin_now, size_now);
                    let _ = self.events.send(Event::LayerAt {
                        origin: origin_now,
                        size: size_now,
                    });
                }
                // Come un compositore vero: un'altra misura chiesta dopo è un altro configure.
                if *configured != Some(*size) {
                    if shown && configured.is_none() {
                        event = Some(Event::Violation("buffer prima del primo configure".into()));
                    }
                    *configured = Some(*size);
                    let size = size_now;
                    surface.configure(serial, size.0 as u32, size.1 as u32);
                    let namespace = namespace.clone();
                    event = event.or(Some(Event::LayerConfigured {
                        namespace,
                        size,
                        zone: *zone,
                        overlay: *overlay,
                        keyboard: *keyboard,
                    }));
                } else if shown && !was_shown {
                    self.target = Some(wl_surface.clone());
                    for output in self
                        .outputs
                        .iter()
                        .filter(|on| on.is_alive() && on.client() == wl_surface.client())
                    {
                        wl_surface.enter(output);
                    }
                    event = Some(Event::Mapped);
                }
            }
            Some(Role::Lock { acked }) => {
                if !*acked {
                    event = Some(Event::Violation(
                        "commit prima del primo ack_configure".into(),
                    ));
                } else if let Some(buffer) = &surface.shown {
                    if buffer.data::<Dimensions>() != Some(&Dimensions(WIDTH, HEIGHT)) {
                        event = Some(Event::Violation("buffer di misura diversa".into()));
                    } else if !was_shown {
                        self.target = Some(wl_surface.clone());
                        event = Some(Event::LockMapped);
                    }
                } else {
                    event = Some(Event::Violation("commit senza buffer".into()));
                }
            }
            None => {}
        }
        if let Some(event) = event {
            self.tell(event);
        }
    }
}

/// Un global senza eventi al bind.
macro_rules! silent_global {
    ($($interface:ty),*) => {$(
        impl GlobalDispatch<$interface, ()> for State {
            fn bind(
                _: &mut Self,
                _: &DisplayHandle,
                _: &Client,
                resource: New<$interface>,
                _: &(),
                init: &mut DataInit<'_, Self>,
            ) {
                init.init(resource, ());
            }
        }
    )*};
}

/// Un oggetto le cui richieste non interessano alle prove.
macro_rules! ignored {
    ($($interface:ty, $request:ty, $data:ty);* $(;)?) => {$(
        impl Dispatch<$interface, $data> for State {
            fn request(
                _: &mut Self,
                _: &Client,
                _: &$interface,
                _: $request,
                _: &$data,
                _: &DisplayHandle,
                _: &mut DataInit<'_, Self>,
            ) {
            }
        }
    )*};
}

#[derive(Debug, PartialEq)]
struct Dimensions(i32, i32);

silent_global!(
    WlCompositor,
    XdgWmBase,
    ZwlrLayerShellV1,
    ExtSessionLockManagerV1,
    ZwpTextInputManagerV3
);
ignored! {
    WlBuffer, wl_buffer::Request, Dimensions;
    WlCallback, wl_callback::Request, ();
    WlOutput, wl_output::Request, ();
    WlRegion, wl_region::Request, ();
    WlKeyboard, wl_keyboard::Request, ();
    WlTouch, wl_touch::Request, ();
    WlPointer, wl_pointer::Request, ();
    XdgToplevel, xdg_toplevel::Request, ();
}

impl Dispatch<XdgSurface, ()> for State {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &XdgSurface,
        request: xdg_surface::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let xdg_surface::Request::GetToplevel { id } = request {
            init.init(id, ());
        }
    }
}

/// Quanto basta perché nasca una finestra normale: nessun configure e nessun `xdg-decoration`.
impl Dispatch<XdgWmBase, ()> for State {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &XdgWmBase,
        request: xdg_wm_base::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let xdg_wm_base::Request::GetXdgSurface { id, .. } = request {
            init.init(id, ());
        }
    }
}

impl GlobalDispatch<WlShm, ()> for State {
    fn bind(
        _: &mut Self,
        _: &DisplayHandle,
        _: &Client,
        resource: New<WlShm>,
        _: &(),
        init: &mut DataInit<'_, Self>,
    ) {
        let shm = init.init(resource, ());
        shm.format(wl_shm::Format::Argb8888);
        shm.format(wl_shm::Format::Xrgb8888);
    }
}

impl GlobalDispatch<WlOutput, ()> for State {
    fn bind(
        state: &mut Self,
        _: &DisplayHandle,
        _: &Client,
        resource: New<WlOutput>,
        _: &(),
        init: &mut DataInit<'_, Self>,
    ) {
        let output = init.init(resource, ());
        output.geometry(
            0,
            0,
            60,
            100,
            wl_output::Subpixel::Unknown,
            "prova".into(),
            "prova".into(),
            wl_output::Transform::Normal,
        );
        output.mode(wl_output::Mode::Current, WIDTH, HEIGHT, 60_000);
        output.scale(1);
        output.done();
        state.outputs.push(output);
    }
}

impl GlobalDispatch<WlSeat, ()> for State {
    fn bind(
        state: &mut Self,
        _: &DisplayHandle,
        _: &Client,
        resource: New<WlSeat>,
        _: &(),
        init: &mut DataInit<'_, Self>,
    ) {
        let seat = init.init(resource, ());
        let mut capabilities = wl_seat::Capability::Touch;
        if state.keyboard {
            capabilities |= wl_seat::Capability::Keyboard;
        }
        if state.pointer {
            capabilities |= wl_seat::Capability::Pointer;
        }
        seat.capabilities(capabilities);
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &WlSeat,
        request: wl_seat::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_seat::Request::GetTouch { id } => state.touches.push(init.init(id, ())),
            wl_seat::Request::GetKeyboard { id } if state.keyboard => {
                state.keyboards.push(init.init(id, ()));
            }
            wl_seat::Request::GetPointer { id } if state.pointer => {
                state.pointers.push(init.init(id, ()));
            }
            wl_seat::Request::Release => {}
            _ => state.violation("chiesto al seat un dispositivo che non ha"),
        }
    }
}

impl Dispatch<ZwpTextInputManagerV3, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ZwpTextInputManagerV3,
        request: zwp_text_input_manager_v3::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let zwp_text_input_manager_v3::Request::GetTextInput { id, .. } = request {
            state.text_inputs.push(init.init(id, ()));
        }
    }
}

impl Dispatch<ZwpTextInputV3, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ZwpTextInputV3,
        request: zwp_text_input_v3::Request,
        _: &(),
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        match request {
            zwp_text_input_v3::Request::Enable => {
                state.enabled = true;
                state.content = PLAIN;
            }
            zwp_text_input_v3::Request::Disable => state.enabled = false,
            zwp_text_input_v3::Request::SetContentType {
                hint: WEnum::Value(hint),
                purpose: WEnum::Value(purpose),
            } => state.content = (hint, purpose),
            zwp_text_input_v3::Request::Commit if state.enabled => {
                let (hint, purpose) = state.content;
                state.tell(Event::TextInput(hint, purpose));
            }
            _ => {}
        }
    }
}

impl Dispatch<WlShm, ()> for State {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &WlShm,
        request: wl_shm::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let wl_shm::Request::CreatePool { id, .. } = request {
            init.init(id, ());
        }
    }
}

impl Dispatch<WlShmPool, ()> for State {
    fn request(
        _: &mut Self,
        _: &Client,
        _: &WlShmPool,
        request: wl_shm_pool::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let wl_shm_pool::Request::CreateBuffer {
            id, width, height, ..
        } = request
        {
            init.init(id, Dimensions(width, height));
        }
    }
}

impl Dispatch<WlCompositor, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &WlCompositor,
        request: wl_compositor::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_compositor::Request::CreateSurface { id } => {
                let surface = init.init(id, ());
                state.surfaces.insert(surface.id(), Surface::default());
            }
            wl_compositor::Request::CreateRegion { id } => {
                init.init(id, ());
            }
            _ => {}
        }
    }
}

impl Dispatch<WlSurface, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        surface: &WlSurface,
        request: wl_surface::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        match request {
            wl_surface::Request::Attach { buffer, .. } => {
                if let Some(surface) = state.surfaces.get_mut(&surface.id()) {
                    surface.pending = Some(buffer);
                }
            }
            wl_surface::Request::Frame { callback } => {
                let callback = init.init(callback, ());
                if let Some(surface) = state.surfaces.get_mut(&surface.id()) {
                    surface.frames.push(callback);
                }
            }
            wl_surface::Request::Commit => state.commit(surface),
            _ => {}
        }
    }

    fn destroyed(state: &mut Self, _: ClientId, surface: &WlSurface, _: &()) {
        let gone = state.surfaces.remove(&surface.id());
        if state.target.as_ref() == Some(surface) {
            state.target = None;
        }
        if gone.is_some_and(|surface| surface.role.is_some()) {
            state.tell(Event::ClientGone);
        }
    }
}

impl Dispatch<ZwlrLayerShellV1, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ZwlrLayerShellV1,
        request: zwlr_layer_shell_v1::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let zwlr_layer_shell_v1::Request::GetLayerSurface {
            id,
            surface,
            namespace,
            layer: level,
            ..
        } = request
        {
            let layer = init.init(id, surface.clone());
            if let Some(surface) = state.surfaces.get_mut(&surface.id()) {
                surface.role = Some(Role::Layer {
                    surface: layer,
                    namespace,
                    size: (0, 0),
                    zone: 0,
                    overlay: level == WEnum::Value(zwlr_layer_shell_v1::Layer::Overlay),
                    keyboard: false,
                    anchor: zwlr_layer_surface_v1::Anchor::empty(),
                    margin: (0, 0, 0, 0),
                    origin: (0, 0),
                    shown_size: (0, 0),
                    configured: None,
                });
            }
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, WlSurface> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ZwlrLayerSurfaceV1,
        request: zwlr_layer_surface_v1::Request,
        surface: &WlSurface,
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        let Some(Surface {
            role:
                Some(Role::Layer {
                    size,
                    zone,
                    keyboard,
                    anchor,
                    margin,
                    ..
                }),
            ..
        }) = state.surfaces.get_mut(&surface.id())
        else {
            return;
        };
        match request {
            zwlr_layer_surface_v1::Request::SetSize { width, height } => {
                *size = (width as i32, height as i32);
            }
            zwlr_layer_surface_v1::Request::SetAnchor {
                anchor: WEnum::Value(asked),
            } => *anchor = asked,
            zwlr_layer_surface_v1::Request::SetMargin {
                top,
                right,
                bottom,
                left,
            } => *margin = (top, right, bottom, left),
            zwlr_layer_surface_v1::Request::SetExclusiveZone { zone: asked } => *zone = asked,
            zwlr_layer_surface_v1::Request::SetKeyboardInteractivity {
                keyboard_interactivity,
            } => {
                *keyboard = keyboard_interactivity
                    != WEnum::Value(zwlr_layer_surface_v1::KeyboardInteractivity::None);
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtSessionLockManagerV1, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ExtSessionLockManagerV1,
        request: ext_session_lock_manager_v1::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let ext_session_lock_manager_v1::Request::Lock { id } = request {
            state.lock = Some(init.init(id, ()));
        }
    }
}

impl Dispatch<ExtSessionLockV1, ()> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ExtSessionLockV1,
        request: ext_session_lock_v1::Request,
        _: &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        match request {
            ext_session_lock_v1::Request::GetLockSurface { id, surface, .. } => {
                let lock_surface = init.init(id, surface.clone());
                let serial = state.next_serial();
                if let Some(surface) = state.surfaces.get_mut(&surface.id()) {
                    surface.role = Some(Role::Lock { acked: false });
                }
                lock_surface.configure(serial, WIDTH as u32, HEIGHT as u32);
            }
            ext_session_lock_v1::Request::UnlockAndDestroy if state.locked => {
                state.locked = false;
                state.tell(Event::Unlocked);
            }
            ext_session_lock_v1::Request::UnlockAndDestroy => {
                state.violation("sblocco prima di locked")
            }
            ext_session_lock_v1::Request::Destroy if state.locked => {
                state.violation("destroy a sessione bloccata");
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtSessionLockSurfaceV1, WlSurface> for State {
    fn request(
        state: &mut Self,
        _: &Client,
        _: &ExtSessionLockSurfaceV1,
        request: ext_session_lock_surface_v1::Request,
        surface: &WlSurface,
        _: &DisplayHandle,
        _: &mut DataInit<'_, Self>,
    ) {
        if let ext_session_lock_surface_v1::Request::AckConfigure { .. } = request
            && let Some(Surface {
                role: Some(Role::Lock { acked }),
                ..
            }) = state.surfaces.get_mut(&surface.id())
        {
            *acked = true;
        }
    }
}
