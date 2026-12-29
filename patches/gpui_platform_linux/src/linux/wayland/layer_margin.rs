//! Moving a layer-shell surface after it opens.
//!
//! Not part of the published crate: added by Kosmos, under the same Apache-2.0 license (see
//! `patches/README.md` in its repository).
//!
//! GPUI sets the margins of a layer surface only when it opens it. The two [`Step`]s tell when a
//! move took effect, because pointer positions are relative to the surface that moves. Everything
//! here belongs to the thread that runs the GPUI application.

use std::{cell::RefCell, rc::Rc};

use gpui::{Edges, Pixels, WindowId};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    protocol::wl_callback::{self, WlCallback},
};

use super::client::WaylandClientStatePtr;

/// How far a move has come. Each arrives once, in this order; the second only when the
/// compositor next shows the surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The compositor has the new margins: pointer positions sent from now on are relative to them.
    Applied,
    /// A frame with the new margins was due: the right pace for the next move.
    Shown,
}

type Callback = Rc<RefCell<dyn FnMut(Step)>>;

thread_local! {
    static LISTENERS: RefCell<Vec<(u64, Callback)>> = const { RefCell::new(Vec::new()) };
    static NEXT: RefCell<u64> = const { RefCell::new(0) };
}

/// The user data of the two callbacks of a move.
struct Move {
    id: u64,
    step: Step,
}

/// Sets the margins of the layer surface of `window` and commits them. Returns false, and never
/// calls `on_step`, if the window isn't one.
///
/// `on_step` runs while Wayland events are dispatched, outside any GPUI update.
pub fn set(
    window: WindowId,
    margins: Edges<Pixels>,
    on_step: impl FnMut(Step) + 'static,
) -> bool {
    let Some(client) = super::session_lock::client() else {
        return false;
    };
    let client = client.borrow();
    let found = client.windows.values().find(|on| on.handle().window_id() == window);
    let Some((layer_surface, surface)) =
        found.and_then(|on| Some((on.layer_surface()?, on.surface())))
    else {
        return false;
    };
    let Some(backend) = surface.backend().upgrade() else {
        return false;
    };
    let id = NEXT.with_borrow_mut(|next| {
        *next += 1;
        *next
    });
    LISTENERS.with_borrow_mut(|all| all.push((id, Rc::new(RefCell::new(on_step)))));
    let whole = |margin: Pixels| f32::from(margin).round() as i32;
    layer_surface.set_margin(
        whole(margins.top),
        whole(margins.right),
        whole(margins.bottom),
        whole(margins.left),
    );
    let qh = &client.globals.qh;
    surface.frame(qh, Move { id, step: Step::Shown });
    surface.commit();
    Connection::from_backend(backend).display().sync(qh, Move { id, step: Step::Applied });
    true
}

impl Dispatch<WlCallback, Move> for WaylandClientStatePtr {
    fn event(
        _: &mut Self,
        _: &WlCallback,
        event: wl_callback::Event,
        data: &Move,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let wl_callback::Event::Done { .. } = event else {
            return;
        };
        let callback = LISTENERS.with_borrow_mut(|all| {
            let index = all.iter().position(|(id, _)| *id == data.id)?;
            let callback = all[index].1.clone();
            if data.step == Step::Shown {
                all.remove(index);
            }
            Some(callback)
        });
        // No borrow is held: the callback may start the next move.
        if let Some(callback) = callback {
            (callback.borrow_mut())(data.step);
        }
    }
}
