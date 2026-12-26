//! Lo stato dei gesti: un puntatore (dito o mouse) che trascina e tocca, due dita grezze o il touchpad che ingrandiscono.

use std::time::Instant;

use gpui_kit::*;

use super::math::{self, Pose};
use super::ImageViewer;
use crate::tokens::{DOUBLE_TAP, MIN_TARGET};
use crate::touch::physics::VelocityTracker;

/// Movimento oltre cui non è più un tocco (la soglia che GPUI usa per il dito).
const SLOP: f32 = 8.;
/// Secondi di corsa che un lancio aggiunge a un'immagine ingrandita.
const GLIDE_S: f32 = 0.1;

/// Il dito o il mouse che trascina.
pub(super) struct Pointer {
    pub mouse: bool,
    start: (f32, f32),
    origin: (f32, f32),
    moved: bool,
    vx: VelocityTracker,
    vy: VelocityTracker,
}

/// Due dita come erano quando si sono posate.
pub(super) struct Pinch {
    pub(super) center: (f32, f32),
    distance: f32,
    pose: Pose,
}

fn span(a: (f32, f32), b: (f32, f32)) -> ((f32, f32), f32) {
    (((a.0 + b.0) / 2., (a.1 + b.1) / 2.), (a.0 - b.0).hypot(a.1 - b.1).max(1.))
}

impl ImageViewer {
    /// Il punto di finestra rispetto al centro della vista.
    pub(super) fn local(&self, p: Point<Pixels>) -> (f32, f32) {
        let c = self.bounds.center();
        (f32::from(p.x - c.x), f32::from(p.y - c.y))
    }

    pub(super) fn start_pinch(&mut self, cx: &mut Context<Self>) {
        self.freeze(cx);
        (self.pointer, self.last_tap, self.multi) = (None, None, true);
        let (center, distance) = span(self.fingers[0].1, self.fingers[1].1);
        self.pinch = Some(Pinch { center, distance, pose: self.pose });
    }

    pub(super) fn pinch_moved(&mut self, cx: &mut Context<Self>) {
        let Some(p) = &self.pinch else { return };
        let (center, distance) = span(self.fingers[0].1, self.fingers[1].1);
        let scale = math::rubber_scale(p.pose.scale * distance / p.distance);
        self.pose = math::zoom_about(p.pose, scale, p.center, center);
        cx.notify();
    }

    /// Il pinch del touchpad: variazioni di scala sommate dall'inizio.
    pub(super) fn trackpad(&mut self, e: &PinchEvent, cx: &mut Context<Self>) {
        let at = self.local(e.position);
        match e.phase {
            TouchPhase::Started => {
                self.freeze(cx);
                self.trackpad = Some((self.pose, 1.));
            }
            TouchPhase::Moved => {
                let Some((start, total)) = &mut self.trackpad else { return };
                *total += e.delta;
                let scale = math::rubber_scale(start.scale * *total);
                self.pose = math::zoom_about(*start, scale, at, at);
                cx.notify();
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if self.trackpad.take().is_some() {
                    self.settle_zoom(at, cx);
                }
            }
        }
    }

    pub(super) fn press(&mut self, position: Point<Pixels>, mouse: bool, cx: &mut Context<Self>) {
        if self.multi {
            return;
        }
        self.freeze(cx);
        let at = self.local(position);
        let origin = math::unpan(self.pose, self.fitted(), self.view());
        let mut p = Pointer { mouse, start: at, origin, moved: false, vx: VelocityTracker::default(), vy: VelocityTracker::default() };
        let now = cx.background_executor().now();
        p.vx.push(now, at.0);
        p.vy.push(now, at.1);
        self.pointer = Some(p);
    }

    pub(super) fn drag(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        let (at, now) = (self.local(position), cx.background_executor().now());
        let (fitted, view) = (self.fitted(), self.view());
        let Some(p) = &mut self.pointer else { return };
        p.vx.push(now, at.0);
        p.vy.push(now, at.1);
        let d = (at.0 - p.start.0, at.1 - p.start.1);
        p.moved |= d.0.hypot(d.1) > SLOP;
        if p.moved {
            self.pose = math::pan((p.origin.0 + d.0, p.origin.1 + d.1), self.pose.scale, fitted, view);
            cx.notify();
        }
    }

    pub(super) fn release(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.pointer.take() else { return };
        let now = cx.background_executor().now();
        if !p.moved {
            self.tap(p.start, now, cx);
            return;
        }
        self.last_tap = None;
        let v = (p.vx.velocity(now), p.vy.velocity(now));
        let (fitted, view) = (self.fitted(), self.view());
        if let Some(event) = math::swipe(self.pose, v.0, view.0) {
            cx.emit(event);
        }
        let glide = Pose { x: self.pose.x + v.0 * GLIDE_S, y: self.pose.y + v.1 * GLIDE_S, ..self.pose };
        self.settle(math::clamp(glide, fitted, view), v, cx);
    }

    /// Il sistema si è preso il dito.
    pub(super) fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.pointer.take().is_some() {
            let to = math::clamp(self.pose, self.fitted(), self.view());
            self.settle(to, (0., 0.), cx);
        }
    }

    fn tap(&mut self, at: (f32, f32), now: Instant, cx: &mut Context<Self>) {
        let near = f32::from(MIN_TARGET) / 2.;
        let double = self.last_tap.take().is_some_and(|(when, last)| now.saturating_duration_since(when) <= DOUBLE_TAP && (at.0 - last.0).hypot(at.1 - last.1) <= near);
        if double {
            self.toggle(at, cx);
        } else {
            self.last_tap = Some((now, at));
            // Un tocco può aver fermato la molla fuori dai limiti.
            let to = math::clamp(self.pose, self.fitted(), self.view());
            self.settle(to, (0., 0.), cx);
        }
    }
}
