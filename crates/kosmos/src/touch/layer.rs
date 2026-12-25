//! Gli eventi di GPUI, dito e mouse, che muovono un [`AxisDrag`].
//!
//! GPUI riconosce già il gesto del dito: fino a 8 px è un tocco (clic sui figli), poi una corsa su un asse solo, data
//! come `ScrollEvent` di origine `Touch`. Da fermi si ascolta quella, così i controlli dentro il contenitore restano
//! toccabili. `TouchDragEvent` va invece preso al contatto, prima di sapere se è un tocco: lo si prende solo a molla in
//! corsa, quando il dito deve fermarla. Il mouse non ha riconoscitore: soglia e asse si decidono qui.
//!
//! Lo strato è l'ultimo figlio del contenitore e ascolta in cattura: un contenitore annidato decide prima di quello che
//! lo contiene, e tutti e due prima delle liste che scorrono.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::AxisDrag;
use crate::Kosmos;

/// Movimento del mouse oltre cui è un trascinamento (la soglia che GPUI usa per il dito).
const SLOP: f64 = 8.;

/// Il gesto che sta per cominciare, per decidere se il contenitore lo vuole.
#[derive(Clone, Copy, Debug)]
pub struct DragStart {
    /// Primo movimento, positivo verso gli arresti crescenti.
    pub delta: f32,
    /// Dove è cominciato, rispetto all'angolo in alto a sinistra del contenitore.
    pub local: Point<Pixels>,
}

/// Chi muove adesso il contenitore.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Source {
    #[default]
    None,
    /// Mouse premuto: non si sa ancora se trascina. `far` = ha già passato la soglia una volta.
    MousePending { start: Point<Pixels>, far: bool },
    Mouse { start: Point<Pixels> },
    /// Corsa del dito cominciata senza movimento (ha fermato un lancio): decide il primo spostamento.
    PanPending,
    Pan { offset: f32 },
    /// Dito preso al contatto, a molla in corsa.
    Touch { start: Point<Pixels> },
    External,
}

/// Stato di un contenitore trascinabile: il controllore, chi lo muove e la misura dell'ultimo disegno.
pub struct DragState {
    pub drag: AxisDrag,
    size: Size<Pixels>,
    source: Source,
    /// Dopo un rilascio GPUI continua a mandare l'inerzia del dito: qui la fa la molla, e la lista sotto non deve riceverla.
    swallow: bool,
    /// L'inerzia assorbita è finita: uno `Started` senza spostamento subito dopo è un dito che l'ha fermata.
    swallowed: bool,
    /// Quel dito, finché non si muove: GPUI non ne fa un tocco, ma per l'utente non c'era nulla da fermare.
    tap: Option<Point<Pixels>>,
}

impl DragState {
    /// Misura del contenitore nell'ultimo disegno (zero prima del primo).
    pub fn size(&self) -> Size<Pixels> {
        self.size
    }

    /// Un numero esterno guida il contenitore finché è `Some`. Quando torna `None` è un rilascio: restituisce l'arresto scelto.
    pub fn external(&mut self, progress: Option<f32>, animate: bool, now: std::time::Instant) -> Option<usize> {
        match progress {
            Some(p) => {
                self.source = Source::External;
                self.drag.drive(p, now);
                None
            }
            None if self.source == Source::External => {
                self.source = Source::None;
                Some(self.drag.release(animate, now))
            }
            None => None,
        }
    }
}

/// Lo stato del contenitore `id`, tenuto finché lo si chiede a ogni disegno.
pub fn drag_state(id: &ElementId, window: &mut Window, cx: &mut App, init: impl FnOnce() -> AxisDrag) -> Entity<DragState> {
    window.use_keyed_state(ElementId::NamedChild(id.clone().into(), "drag".into()), cx, |_, _| DragState { drag: init(), size: Size::default(), source: Source::None, swallow: false, swallowed: false, tap: None })
}

/// Posizione da disegnare in questo fotogramma; ne chiede un altro solo se la molla è in corsa.
pub fn drag_frame(state: &Entity<DragState>, window: &mut Window, cx: &mut App) -> f32 {
    let now = cx.background_executor().now();
    let (position, running) = state.update(cx, |s, _| {
        let running = s.drag.tick(now);
        (s.drag.position(now), running)
    });
    if running {
        window.request_animation_frame();
    }
    position
}

type CanStart = Rc<dyn Fn(DragStart, &App) -> bool>;
type OnRelease = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Strato invisibile che copre il contenitore (`relative`) e ne muove lo stato: va aggiunto come **ultimo** figlio.
#[derive(IntoElement)]
pub struct DragLayer {
    state: Entity<DragState>,
    axis: Axis,
    sign: f32,
    can_start: CanStart,
    on_release: OnRelease,
}

impl DragLayer {
    /// `axis` è l'asse del trascinamento; gli arresti crescono verso destra o verso il basso.
    pub fn new(state: &Entity<DragState>, axis: Axis) -> Self {
        Self { state: state.clone(), axis, sign: 1., can_start: Rc::new(|_, _| true), on_release: Rc::new(|_, _, _| {}) }
    }

    /// Gli arresti crescono verso sinistra o verso l'alto (pagine, foglio dal basso).
    pub fn reversed(mut self) -> Self {
        self.sign = -1.;
        self
    }

    /// Se il contenitore vuole questo gesto, chiesto una volta sola quando l'asse è deciso; altrimenti va a chi lo contiene
    /// o alla lista sotto.
    pub fn can_start(mut self, f: impl Fn(DragStart, &App) -> bool + 'static) -> Self {
        self.can_start = Rc::new(f);
        self
    }

    /// Al rilascio, con l'arresto verso cui il contenitore sta andando.
    pub fn on_release(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_release = Rc::new(f);
        self
    }
}

/// Ciò che i gestori di un fotogramma condividono.
#[derive(Clone)]
struct Live {
    state: Entity<DragState>,
    hitbox: Hitbox,
    axis: Axis,
    sign: f32,
    can_start: CanStart,
    on_release: OnRelease,
}

impl Live {
    fn along(&self, p: Point<Pixels>) -> f32 {
        self.sign * f32::from(p.along(self.axis))
    }

    fn source(&self, cx: &App) -> Source {
        self.state.read(cx).source
    }

    fn set(&self, source: Source, cx: &mut App) {
        self.state.update(cx, |s, _| s.source = source);
    }

    fn settling(&self, cx: &App) -> bool {
        self.state.read(cx).drag.settling(cx.background_executor().now())
    }

    fn grab(&self, source: Source, cx: &mut App) {
        let now = cx.background_executor().now();
        self.state.update(cx, |s, cx| {
            s.drag.grab(now);
            s.source = source;
            cx.notify();
        });
        cx.stop_propagation();
    }

    fn drag(&self, offset: f32, cx: &mut App) {
        let now = cx.background_executor().now();
        self.state.update(cx, |s, cx| {
            s.drag.drag(offset, now);
            cx.notify();
        });
        cx.stop_propagation();
    }

    fn release(&self, window: &mut Window, cx: &mut App) {
        let (now, animate) = (cx.background_executor().now(), !cx.reduce_motion());
        let to = self.state.update(cx, |s, cx| {
            s.source = Source::None;
            cx.notify();
            s.drag.release(animate, now)
        });
        (self.on_release)(to, window, cx);
    }

    /// Il sistema si è preso il dito: come se il gesto non ci fosse stato.
    fn cancel(&self, cx: &mut App) {
        let (now, animate) = (cx.background_executor().now(), !cx.reduce_motion());
        self.state.update(cx, |s, cx| {
            s.source = Source::None;
            s.drag.settle_to(s.drag.current(), animate, now);
            cx.notify();
        });
        cx.stop_propagation();
    }

    /// L'asse si decide qui, una volta: il gesto è di questo contenitore se va lungo il suo asse e lui lo vuole.
    fn wants(&self, moved: Point<Pixels>, start: Point<Pixels>, cx: &App) -> bool {
        let (x, y) = (moved.x.abs(), moved.y.abs());
        let axis = if x > y { Axis::Horizontal } else { Axis::Vertical };
        axis == self.axis && (self.can_start)(DragStart { delta: self.along(moved), local: start - self.hitbox.bounds.origin }, cx)
    }

    fn mouse_down(&self, e: &MouseDownEvent, window: &mut Window, cx: &mut App) {
        if e.button != MouseButton::Left || self.source(cx) == Source::External || !self.hitbox.is_hovered(window) {
            return;
        }
        if self.settling(cx) {
            window.prevent_default();
            self.grab(Source::Mouse { start: e.position }, cx);
        } else {
            self.set(Source::MousePending { start: e.position, far: false }, cx);
        }
    }

    fn mouse_move(&self, e: &MouseMoveEvent, window: &mut Window, cx: &mut App) {
        match self.source(cx) {
            Source::MousePending { .. } if !e.dragging() => self.set(Source::None, cx),
            Source::MousePending { start, far } => {
                let moved = e.position - start;
                if moved.magnitude() <= SLOP {
                    return;
                }
                // Al primo passo oltre la soglia un figlio che si trascina da sé (cursore, scheda) ha la precedenza.
                if !far {
                    self.set(Source::MousePending { start, far: true }, cx);
                } else if !cx.has_active_drag() && self.wants(moved, start, cx) {
                    self.grab(Source::Mouse { start }, cx);
                    self.drag(self.along(moved), cx);
                } else {
                    self.set(Source::None, cx);
                }
            }
            // Rilasciato fuori dalla finestra.
            Source::Mouse { .. } if !e.dragging() => self.release(window, cx),
            Source::Mouse { start } => self.drag(self.along(e.position - start), cx),
            _ => {}
        }
    }

    /// Non ferma l'evento: i controlli premuti sotto devono sapere che il bottone è salito (lo scudo del fotogramma
    /// mostra loro il puntatore altrove, quindi non è un clic).
    fn mouse_up(&self, e: &MouseUpEvent, window: &mut Window, cx: &mut App) {
        if e.button != MouseButton::Left {
            return;
        }
        match self.source(cx) {
            Source::Mouse { .. } => self.release(window, cx),
            Source::MousePending { .. } => self.set(Source::None, cx),
            _ => {}
        }
    }

    fn pan(&self, e: &ScrollEvent, window: &mut Window, cx: &mut App) {
        let ScrollDelta::Pixels(delta) = e.delta else { return };
        if e.source != ScrollSource::Touch {
            return;
        }
        let source = self.source(cx);
        if e.touch_phase == TouchPhase::Started {
            self.state.update(cx, |s, _| {
                s.swallow = false;
                s.tap = (std::mem::take(&mut s.swallowed) && delta == Point::default()).then_some(e.position);
            });
            if !self.hitbox.should_handle_scroll(window) || !matches!(source, Source::None | Source::PanPending) {
                return;
            }
            // Un dito su una corsa la ferma, qualunque sia il suo verso.
            if self.settling(cx) {
                self.state.update(cx, |s, _| s.tap = None);
                self.grab(Source::Pan { offset: 0. }, cx);
                self.pan_by(0., delta, cx);
            } else {
                self.pan_start(e.position, delta, cx);
            }
            return;
        }
        if let Some(position) = self.state.update(cx, |s, _| s.tap.take())
            && e.touch_phase == TouchPhase::Ended
        {
            tap(position, window, cx);
        }
        match (source, e.touch_phase) {
            (Source::Pan { offset }, TouchPhase::Moved) => self.pan_by(offset, delta, cx),
            (Source::Pan { offset }, TouchPhase::Ended) => {
                self.pan_by(offset, delta, cx);
                self.release(window, cx);
                self.state.update(cx, |s, _| s.swallow = true);
                cx.stop_propagation();
            }
            (Source::Pan { .. }, _) => self.cancel(cx),
            (Source::PanPending, TouchPhase::Moved) if self.hitbox.should_handle_scroll(window) => self.pan_start(e.position, delta, cx),
            (Source::PanPending, TouchPhase::Ended | TouchPhase::Cancelled) => self.set(Source::None, cx),
            (_, phase) if self.state.read(cx).swallow => {
                if phase != TouchPhase::Moved {
                    self.state.update(cx, |s, _| (s.swallow, s.swallowed) = (false, true));
                }
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    fn pan_start(&self, start: Point<Pixels>, delta: Point<Pixels>, cx: &mut App) {
        if delta == Point::default() {
            self.set(Source::PanPending, cx);
        } else if self.wants(delta, start, cx) {
            self.grab(Source::Pan { offset: 0. }, cx);
            self.pan_by(0., delta, cx);
        } else {
            self.set(Source::None, cx);
        }
    }

    /// Somma un passo della corsa. Un passo nullo (il rilascio) non è un campione: farebbe sembrare il dito più lento.
    fn pan_by(&self, offset: f32, delta: Point<Pixels>, cx: &mut App) {
        let step = self.along(delta);
        if step != 0. {
            self.set(Source::Pan { offset: offset + step }, cx);
            self.drag(offset + step, cx);
        } else {
            cx.stop_propagation();
        }
    }

    fn touch(&self, e: &TouchDragEvent, window: &mut Window, cx: &mut App) {
        match (self.source(cx), e.phase) {
            (Source::None | Source::PanPending, TouchPhase::Started) if self.hitbox.should_handle_scroll(window) && self.settling(cx) => {
                window.prevent_default();
                self.grab(Source::Touch { start: e.start_position }, cx);
            }
            (Source::Touch { start }, TouchPhase::Moved) => self.drag(self.along(e.position - start), cx),
            (Source::Touch { .. }, TouchPhase::Ended) => {
                self.release(window, cx);
                cx.stop_propagation();
            }
            (Source::Touch { .. }, TouchPhase::Cancelled) => self.cancel(cx),
            _ => {}
        }
    }
}

impl RenderOnce for DragLayer {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { state, axis, sign, can_start, on_release } = self;
        // Mentre il mouse trascina, uno scudo copre i figli: niente hover, e al rilascio nessun clic.
        let shield = matches!(state.read(cx).source, Source::Mouse { .. });
        let measured = state.clone();
        canvas(
            move |bounds, window, cx| {
                if measured.read(cx).size != bounds.size {
                    cx.defer(move |cx| {
                        measured.update(cx, |s, cx| {
                            s.size = bounds.size;
                            cx.notify();
                        })
                    });
                }
                window.insert_hitbox(bounds, if shield { HitboxBehavior::BlockMouse } else { HitboxBehavior::Normal })
            },
            move |_, hitbox, window, _| {
                let live = Live { state, hitbox, axis, sign, can_start, on_release };
                let l = live.clone();
                window.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| if phase == DispatchPhase::Capture { l.mouse_down(e, w, cx) });
                let l = live.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase == DispatchPhase::Capture { l.mouse_move(e, w, cx) });
                let l = live.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| if phase == DispatchPhase::Capture { l.mouse_up(e, w, cx) });
                let l = live.clone();
                window.on_mouse_event(move |e: &ScrollEvent, phase, w, cx| if phase == DispatchPhase::Capture { l.pan(e, w, cx) });
                window.on_mouse_event(move |e: &TouchDragEvent, phase, w, cx| if phase == DispatchPhase::Capture { live.touch(e, w, cx) });
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}

/// Il tocco che GPUI non dà a un dito che ha fermato un'inerzia: gli stessi due eventi, dopo quello in corso.
fn tap(position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    window.defer(cx, move |window, cx| {
        let button = MouseButton::Left;
        window.dispatch_event(MouseDownEvent { button, position, click_count: 1, ..Default::default() }.to_platform_input(), cx);
        window.dispatch_event(MouseUpEvent { button, position, click_count: 1, ..Default::default() }.to_platform_input(), cx);
    });
}

/// Durata delle molle del tocco: quella dei pannelli del tema.
pub(super) fn settle(cx: &App) -> std::time::Duration {
    Kosmos::get(cx).theme.motion.slow
}
