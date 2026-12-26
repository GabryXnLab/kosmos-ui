//! La vista: misura, molle, disegno dell'immagine, tastiera e accessibilità.

use std::sync::Arc;
use std::time::Instant;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::ImageViewerEvent;
use super::input::{Pinch, Pointer};
use super::math::{self, Pose};
use crate::components::OnClick;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::labels::fill;
use crate::touch::layer::settle;
use crate::touch::physics::Spring;
use crate::Labels;

/// La molla della scala lavora in millesimi: le sue soglie di arrivo sono in pixel.
const SCALE_UNIT: f32 = 1000.;
/// Un passo di `+`/`-` e di una freccia (frazione della vista).
const ZOOM_STEP: f32 = 1.5;
const PAN_STEP: f32 = 0.2;

struct Motion {
    to: Pose,
    springs: [Spring; 3],
}

/// Un'immagine a tutta la sua area (che deve avere un'altezza) con zoom e trascinamento: doppio tocco o Invio adattano
/// e ingrandiscono, `+` `-` `0` la scala, le frecce spostano. Ad immagine adattata, sfogliare di lato col dito o con
/// ← → emette [`ImageViewerEvent`]. I comandi sovrapposti al visore devono essere `occlude()`, o il dito resta suo.
/// L'immagine va ridotta dall'app entro il lato massimo di texture della GPU.
pub struct ImageViewer {
    id: SharedString,
    image: Arc<RenderImage>,
    name: SharedString,
    pub(super) bounds: Bounds<Pixels>,
    pub(super) pose: Pose,
    motion: Option<Motion>,
    pub(super) pointer: Option<Pointer>,
    pub(super) pinch: Option<Pinch>,
    pub(super) trackpad: Option<(Pose, f32)>,
    pub(super) fingers: Vec<(TouchId, (f32, f32))>,
    /// Da quando le dita sono state due finché non si alzano tutte: il puntatore di GPUI non conta.
    pub(super) multi: bool,
    pub(super) last_tap: Option<(Instant, (f32, f32))>,
}

impl EventEmitter<ImageViewerEvent> for ImageViewer {}

impl ImageViewer {
    /// `name` è il nome accessibile dell'immagine.
    pub fn new(image: Arc<RenderImage>, name: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        cx.on_release(|this: &mut Self, cx| cx.drop_image(this.image.clone(), None)).detach();
        let id = format!("image-viewer-{}", cx.entity_id().as_u64()).into();
        Self { id, image, name: name.into(), bounds: Bounds::default(), pose: Pose::FIT, motion: None, pointer: None, pinch: None, trackpad: None, fingers: Vec::new(), multi: false, last_tap: None }
    }

    /// Un'altra immagine, adattata. La precedente esce dalla memoria della GPU.
    pub fn set_image(&mut self, image: Arc<RenderImage>, name: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.image, image);
        if old.id != self.image.id {
            cx.drop_image(old, Some(window));
        }
        self.name = name.into();
        (self.pose, self.motion, self.pointer, self.pinch, self.trackpad, self.last_tap) = (Pose::FIT, None, None, None, None, None);
        cx.notify();
    }

    /// Ingrandimento rispetto all'immagine adattata, quello di arrivo se è in corso un'animazione.
    pub fn zoom(&self) -> f32 {
        self.motion.as_ref().map_or(self.pose, |m| m.to).scale
    }

    /// Un tocco grezzo (posizione in coordinate di finestra), prima del riconoscitore di GPUI: serve al pinch, un dito
    /// solo resta ai gesti di GPUI. `true` se il dito è del visore. Non controlla chi lo copre: si passano solo i tocchi
    /// destinati a lui.
    pub fn touch(&mut self, id: TouchId, phase: TouchPhase, position: Point<Pixels>, _window: &mut Window, cx: &mut Context<Self>) -> bool {
        let at = self.local(position);
        let known = self.fingers.iter().position(|f| f.0 == id);
        match (phase, known) {
            (TouchPhase::Started, None) if self.bounds.contains(&position) => {
                self.fingers.push((id, at));
                if self.fingers.len() == 2 {
                    self.start_pinch(cx);
                }
                true
            }
            (TouchPhase::Moved, Some(i)) => {
                self.fingers[i].1 = at;
                if i < 2 {
                    self.pinch_moved(cx);
                }
                true
            }
            (TouchPhase::Ended | TouchPhase::Cancelled, Some(i)) => {
                self.fingers.remove(i);
                if i < 2
                    && let Some(p) = self.pinch.take()
                {
                    self.settle_zoom(p.center, cx);
                }
                if self.fingers.is_empty() {
                    self.multi = false;
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn view(&self) -> (f32, f32) {
        (f32::from(self.bounds.size.width), f32::from(self.bounds.size.height))
    }

    pub(super) fn fitted(&self) -> (f32, f32) {
        let s = self.image.size(0);
        math::fit((i32::from(s.width) as f32, i32::from(s.height) as f32), self.view())
    }

    /// Ferma la molla dov'è adesso.
    pub(super) fn freeze(&mut self, cx: &mut Context<Self>) {
        self.tick(cx.background_executor().now());
        self.motion = None;
    }

    /// Avanza la molla; `true` se serve un altro fotogramma.
    fn tick(&mut self, now: Instant) -> bool {
        let Some(m) = &self.motion else { return false };
        if m.springs.iter().all(|s| s.done(now)) {
            self.pose = m.to;
            self.motion = None;
            return false;
        }
        let [s, x, y] = m.springs;
        self.pose = Pose { scale: s.position(now) / SCALE_UNIT, x: x.position(now), y: y.position(now) };
        true
    }

    pub(super) fn settle(&mut self, to: Pose, velocity: (f32, f32), cx: &mut Context<Self>) {
        if cx.reduce_motion() || to == self.pose {
            (self.pose, self.motion) = (to, None);
        } else {
            let (now, time) = (cx.background_executor().now(), settle(cx));
            let spring = |from, v, to| Spring::new(from, v, to, time, now);
            let springs = [spring(self.pose.scale * SCALE_UNIT, 0., to.scale * SCALE_UNIT), spring(self.pose.x, velocity.0, to.x), spring(self.pose.y, velocity.1, to.y)];
            self.motion = Some(Motion { to, springs });
        }
        cx.notify();
    }

    /// Fine di un pinch: la scala torna nei limiti attorno a `at`.
    pub(super) fn settle_zoom(&mut self, at: (f32, f32), cx: &mut Context<Self>) {
        let scale = self.pose.scale.clamp(1., math::MAX_SCALE);
        let to = math::clamp(math::zoom_about(self.pose, scale, at, at), self.fitted(), self.view());
        self.settle(to, (0., 0.), cx);
    }

    pub(super) fn toggle(&mut self, at: (f32, f32), cx: &mut Context<Self>) {
        self.freeze(cx);
        let to = math::toggle(self.pose, at, self.fitted(), self.view());
        self.settle(to, (0., 0.), cx);
    }

    fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.freeze(cx);
        let scale = (self.pose.scale * factor).clamp(1., math::MAX_SCALE);
        let to = math::clamp(math::zoom_about(self.pose, scale, (0., 0.), (0., 0.)), self.fitted(), self.view());
        self.settle(to, (0., 0.), cx);
    }

    /// Una freccia: `dx`, `dy` in passi verso il lato da vedere.
    fn arrow(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        self.freeze(cx);
        if self.pose.fitted() && dx != 0. {
            cx.emit(if dx < 0. { ImageViewerEvent::Previous } else { ImageViewerEvent::Next });
            return;
        }
        let view = self.view();
        let moved = Pose { x: self.pose.x - dx * view.0 * PAN_STEP, y: self.pose.y - dy * view.1 * PAN_STEP, ..self.pose };
        let to = math::clamp(moved, self.fitted(), view);
        self.settle(to, (0., 0.), cx);
    }

    fn key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        match key {
            "left" => self.arrow(-1., 0., cx),
            "right" => self.arrow(1., 0., cx),
            "up" => self.arrow(0., -1., cx),
            "down" => self.arrow(0., 1., cx),
            "+" | "=" => self.zoom_by(ZOOM_STEP, cx),
            "-" => self.zoom_by(1. / ZOOM_STEP, cx),
            "0" => self.settle(Pose::FIT, (0., 0.), cx),
            _ => return false,
        }
        true
    }

    /// Misura la vista, disegna l'immagine e ascolta dito, mouse e touchpad.
    fn surface(cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (measure, this) = (cx.entity(), cx.entity());
        canvas(
            move |bounds, window, cx| {
                measure.update(cx, |v, _| {
                    if v.bounds.size != bounds.size && v.motion.is_none() && v.pointer.is_none() && v.pinch.is_none() {
                        v.bounds = bounds;
                        v.pose = math::clamp(v.pose, v.fitted(), v.view());
                    }
                    v.bounds = bounds;
                });
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |bounds, hitbox, window, cx| {
                let v = this.read(cx);
                let (fitted, pose, image) = (v.fitted(), v.pose, v.image.clone());
                if fitted.0 > 0. {
                    let drawn = size(px(fitted.0 * pose.scale), px(fitted.1 * pose.scale));
                    let center = bounds.center() + point(px(pose.x), px(pose.y));
                    let at = Bounds::new(center - point(drawn.width / 2., drawn.height / 2.), drawn);
                    window.with_content_mask(Some(ContentMask { bounds }), |window| {
                        if let Err(e) = window.paint_image(at, at, Corners::default(), image, 0, false) {
                            eprintln!("kosmos: immagine non disegnata: {e}");
                        }
                    });
                }

                let (view, hit) = (this.clone(), hitbox.clone());
                window.on_mouse_event(move |e: &TouchDragEvent, phase, window, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    if e.phase == TouchPhase::Started {
                        if window.default_prevented() || !hit.is_hovered_at(e.start_position, window) {
                            return;
                        }
                        window.prevent_default();
                    } else if view.read(cx).pointer.as_ref().is_none_or(|p| p.mouse) {
                        return;
                    }
                    cx.stop_propagation();
                    view.update(cx, |v, cx| match e.phase {
                        TouchPhase::Started => v.press(e.position, false, cx),
                        TouchPhase::Moved => v.drag(e.position, cx),
                        TouchPhase::Ended => {
                            v.drag(e.position, cx);
                            v.release(cx);
                        }
                        TouchPhase::Cancelled => v.cancel(cx),
                    });
                });
                let (view, hit) = (this.clone(), hitbox.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase.bubble() && e.button == MouseButton::Left && hit.is_hovered(window) {
                        view.update(cx, |v, cx| v.press(e.position, true, cx));
                    }
                });
                let view = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase.bubble() && view.read(cx).pointer.as_ref().is_some_and(|p| p.mouse) {
                        view.update(cx, |v, cx| if e.dragging() { v.drag(e.position, cx) } else { v.release(cx) });
                    }
                });
                let view = this.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase.bubble() && e.button == MouseButton::Left && view.read(cx).pointer.as_ref().is_some_and(|p| p.mouse) {
                        view.update(cx, |v, cx| v.release(cx));
                    }
                });
                window.on_mouse_event(move |e: &PinchEvent, phase, window, cx| {
                    if phase.bubble() && hitbox.is_hovered(window) {
                        this.update(cx, |v, cx| v.trackpad(e, cx));
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

impl Render for ImageViewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.tick(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        let percent = (self.zoom() * 100.).round() as u32;
        let name: SharedString = if self.pose.fitted() {
            self.name.clone()
        } else {
            let template = Labels::get(cx).touch.zoomed.clone();
            fill(&fill(&template, "name", &self.name), "n", percent).into()
        };
        let this = cx.entity();
        let activate: OnClick = Box::new(move |e, _, cx| {
            if e.is_keyboard() {
                this.update(cx, |v, cx| v.toggle((0., 0.), cx));
            }
        });
        let surface = Self::surface(cx);
        let (keys, click, more, less) = (cx.entity(), cx.entity(), cx.entity(), cx.entity());
        Control::new(ElementId::Name(self.id.clone()), name, Role::Image)
            .value(format!("{percent}%"))
            .own_press()
            .ring_inside(Pixels::ZERO)
            .activate(Some(activate))
            .build(Pixels::ZERO, window, cx, |_, d| {
                d.relative()
                    .size_full()
                    .overflow_hidden()
                    .child(surface)
                    .on_key_down(move |e, _, cx| {
                        if keys.update(cx, |v, cx| v.key(&e.keystroke.key, cx)) {
                            cx.stop_propagation();
                        }
                    })
                    // Il lettore di schermo: senza, «attiva» sarebbe un clic sintetico del mouse, che da solo non fa nulla.
                    .on_a11y_action(AccessibleAction::Click, move |_, _, cx| click.update(cx, |v, cx| v.toggle((0., 0.), cx)))
                    .on_a11y_action(AccessibleAction::Increment, move |_, _, cx| more.update(cx, |v, cx| v.zoom_by(ZOOM_STEP, cx)))
                    .on_a11y_action(AccessibleAction::Decrement, move |_, _, cx| less.update(cx, |v, cx| v.zoom_by(1. / ZOOM_STEP, cx)))
            })
    }
}
