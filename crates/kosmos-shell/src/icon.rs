use std::rc::Rc;

use gpui_kit::{
    App, Bounds, Context, CursorStyle, Entity, Hitbox, HitboxBehavior, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Size, Styled as _, Window, canvas,
    point, px, size,
};
use gpui_platform_linux::layer_margin::{self, Step};

use crate::expanding::display_size;
use crate::{Edge, Expanding};

/// How far the pointer travels with the button down before a click becomes a drag.
const SLOP: Pixels = px(4.);

/// What the user did with the icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconEvent {
    /// Pressed and let go in place: time to open the bar.
    Clicked,
    /// Dropped somewhere else: [`Expanding::position`] is worth remembering.
    Moved,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Icon {
    side: Pixels,
    at: Point<Pixels>,
    /// What the compositor was last asked for, if anything after opening.
    sent: Option<Bounds<Pixels>>,
    drag: Option<Drag>,
}

/// Pointer positions are relative to the surface that moves under it, so the icon moves by how far
/// the pointer is from where it took hold, and only by positions sent after the previous move took
/// effect: one sent before would count the same distance twice.
#[derive(Clone, Debug, PartialEq)]
struct Drag {
    hold: Point<Pixels>,
    moved: bool,
    pointer: Option<Point<Pixels>>,
    /// The steps the previous move still has to take.
    applying: bool,
    showing: bool,
}

impl Expanding {
    /// Lets the surface shrink to a square icon of this side ([`Form::Icon`](crate::Form::Icon)),
    /// which the user drags: the view draws it and puts [`icon_grip`](Self::icon_grip) over it,
    /// and calls [`settle`](Self::settle) in `render`. The surface then measures its distances
    /// from the screen's edges, over the room bars reserve.
    ///
    /// Needs Kosmos's copy of `gpui_platform_linux` (`patches/README.md`).
    pub fn icon(mut self, side: Pixels) -> Self {
        self.icon = Some(Icon {
            side,
            at: self.corner_margin(),
            sent: None,
            drag: None,
        });
        self
    }

    /// Where the icon starts, from an earlier [`position`](Self::position): after
    /// [`icon`](Self::icon), without which it does nothing.
    pub fn at(mut self, position: Point<Pixels>) -> Self {
        if let Some(icon) = &mut self.icon {
            icon.at = position;
        }
        self
    }

    /// Where the icon is, or will be: the distances of its sides from the vertical (`x`) and the
    /// horizontal (`y`) edge of the corner. Bar and panel open from there and don't change it.
    pub fn position(&self) -> Point<Pixels> {
        match &self.icon {
            Some(icon) => icon.at,
            None => self.corner_margin(),
        }
    }

    /// Moves the icon there. It stays whole on the display.
    pub fn set_position(&mut self, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
        if let Some(icon) = &mut self.icon {
            (icon.at, icon.drag) = (position, None);
        }
        self.settle(window, cx);
    }

    /// Keeps the surface whole on the display, which isn't known when it opens and can change:
    /// call it in `render`. Usually there is nothing to do.
    pub fn settle(&mut self, window: &mut Window, cx: &mut App) {
        let display = display_size(window, cx);
        let (before, placed) = (self.placed(None), self.placed(display));
        let Some(icon) = &self.icon else { return };
        let sent = icon.sent.unwrap_or(before);
        if placed.origin != sent.origin {
            self.move_to(placed, window, |_| {});
        }
        if placed.size != sent.size {
            self.icon.as_mut().expect("just seen").sent = Some(placed);
            window.resize(placed.size);
        }
    }

    pub(crate) fn icon_side(&self) -> Size<Pixels> {
        let side = self.icon.as_ref().map_or(px(1.), |icon| icon.side);
        size(side, side)
    }

    /// A change of form ends the drag and starts from the new place.
    pub(crate) fn reformed(&mut self, placed: Bounds<Pixels>, window: &Window) {
        if let Some(icon) = &mut self.icon {
            icon.drag = None;
            self.move_to(placed, window, |_| {});
        }
    }

    fn move_to(
        &mut self,
        placed: Bounds<Pixels>,
        window: &Window,
        on_step: impl FnMut(Step) + 'static,
    ) {
        let margins = self.margins(placed.origin);
        if let Some(icon) = &mut self.icon {
            icon.sent = Some(placed);
        }
        layer_margin::set(window.window_handle().window_id(), margins, on_step);
    }

    fn press(&mut self, pointer: Point<Pixels>, display: Option<Size<Pixels>>) {
        let at = self.placed(display).origin;
        if let Some(icon) = &mut self.icon {
            icon.at = at;
            icon.drag = Some(Drag {
                hold: pointer,
                moved: false,
                pointer: None,
                applying: false,
                showing: false,
            });
        }
    }

    fn pull(&mut self, pointer: Point<Pixels>) {
        let Some(drag) = self.icon.as_mut().and_then(|icon| icon.drag.as_mut()) else {
            return;
        };
        let away = pointer - drag.hold;
        drag.moved |= away.x.abs().max(away.y.abs()) >= SLOP;
        if drag.moved && !drag.applying {
            drag.pointer = Some(pointer);
        }
    }

    /// Where the last pointer position takes the icon, unless it is already there.
    fn pulled(&mut self, display: Option<Size<Pixels>>) -> Option<Bounds<Pixels>> {
        let (right, bottom) = (self.on(Edge::Right), self.on(Edge::Bottom));
        let icon = self.icon.as_mut()?;
        let drag = icon.drag.as_mut()?;
        let away = drag.pointer.take()? - drag.hold;
        let inward = |away: Pixels, far: bool| if far { -away } else { away };
        let from = icon.at;
        icon.at += point(inward(away.x, right), inward(away.y, bottom));
        let placed = self.placed(display);
        self.icon.as_mut()?.at = placed.origin;
        (placed.origin != from).then_some(placed)
    }

    fn on(&self, edge: Edge) -> bool {
        self.corner.0 == edge || self.corner.1 == edge
    }

    fn drag_mut(&mut self) -> Option<&mut Drag> {
        self.icon.as_mut()?.drag.as_mut()
    }

    fn release(&mut self, window: &Window, cx: &App) -> Option<IconEvent> {
        if let Some(placed) = self.pulled(display_size(window, cx)) {
            self.move_to(placed, window, |_| {});
        }
        let drag = self.icon.as_mut()?.drag.take()?;
        Some(if drag.moved {
            IconEvent::Moved
        } else {
            IconEvent::Clicked
        })
    }

    /// An invisible area as large as its parent, which must be positioned, to put over the drawing
    /// of the icon and only in that form: it drags the surface while the button is down, and tells
    /// `on_event` what the user did. `shape` finds this value in the view.
    pub fn icon_grip<V: 'static>(
        view: &Entity<V>,
        shape: fn(&mut V) -> Option<&mut Expanding>,
        on_event: impl Fn(&mut V, IconEvent, &mut Window, &mut Context<V>) + 'static,
    ) -> impl IntoElement {
        let view = view.clone();
        let on_event = Rc::new(on_event);
        canvas(
            |bounds: Bounds<Pixels>, window, _| {
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |_, hitbox: Hitbox, window, _| {
                window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
                let of = view.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    let ours = phase.bubble() && event.button == MouseButton::Left;
                    if ours && hitbox.is_hovered(window) {
                        let display = display_size(window, cx);
                        of.update(cx, |view, _| {
                            if let Some(shape) = shape(view) {
                                shape.press(event.position, display);
                            }
                        });
                    }
                });
                let end = move |of: &Entity<V>, window: &mut Window, cx: &mut App| {
                    of.update(cx, |view, cx| {
                        let done = shape(view).and_then(|shape| shape.release(window, cx));
                        if let Some(done) = done {
                            on_event(view, done, window, cx);
                        }
                    });
                };
                // Not bound to the hitbox: a fast pointer leaves the icon behind for a moment.
                let (of, lost) = (view.clone(), end.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    if event.pressed_button == Some(MouseButton::Left) {
                        of.update(cx, |view, _| {
                            if let Some(shape) = shape(view) {
                                shape.pull(event.position);
                            }
                        });
                        follow(&of, shape, window, cx);
                    } else if of.update(cx, |view, _| {
                        shape(view).is_some_and(|shape| {
                            // The release went elsewhere: what didn't move wasn't a click.
                            let moved = shape.drag_mut().map(|drag| drag.moved);
                            if moved == Some(false) {
                                shape.icon.as_mut().expect("it has a drag").drag = None;
                            }
                            moved == Some(true)
                        })
                    }) {
                        lost(&of, window, cx);
                    }
                });
                let of = view.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase.bubble() && event.button == MouseButton::Left {
                        end(&of, window, cx);
                    }
                });
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}

/// Moves the icon under the pointer, once per frame the compositor shows.
fn follow<V: 'static>(
    view: &Entity<V>,
    shape: fn(&mut V) -> Option<&mut Expanding>,
    window: &mut Window,
    cx: &mut App,
) {
    let display = display_size(window, cx);
    let handle = window.window_handle();
    let mut app = cx.to_async();
    let weak = view.downgrade();
    view.update(cx, |view, _| {
        let Some(shape_now) = shape(view) else { return };
        if !matches!(shape_now.drag_mut(), Some(drag) if !drag.applying && !drag.showing) {
            return;
        }
        let Some(placed) = shape_now.pulled(display) else {
            return;
        };
        if let Some(drag) = shape_now.drag_mut() {
            (drag.applying, drag.showing) = (true, true);
        }
        shape_now.move_to(placed, window, move |step| {
            // The window or the view may be gone by now: then there is nothing left to move.
            let _ = handle.update(&mut app, |_, window, cx| {
                let Some(view) = weak.upgrade() else { return };
                view.update(cx, |view, _| {
                    match (step, shape(view).and_then(|shape| shape.drag_mut())) {
                        (Step::Applied, Some(drag)) => drag.applying = false,
                        (Step::Shown, Some(drag)) => drag.showing = false,
                        (_, None) => {}
                    }
                });
                if step == Step::Shown {
                    follow(&view, shape, window, cx);
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Form;

    const SCREEN: Option<Size<Pixels>> = Some(size(px(1000.), px(700.)));

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    fn panel(corner: (Edge, Edge)) -> Expanding {
        let (bar, panel) = (size(px(300.), px(60.)), size(px(400.), px(600.)));
        Expanding::new(corner, px(10.), bar, panel)
            .icon(px(40.))
            .starting(Form::Icon)
    }

    fn drag(shape: &mut Expanding, to: Point<Pixels>) {
        shape.pull(to);
        shape.pulled(SCREEN);
    }

    #[test]
    fn the_icon_follows_the_pointer_from_either_corner() {
        let mut shape = panel((Edge::Top, Edge::Right));
        shape.press(at(20., 20.), SCREEN);
        drag(&mut shape, at(-80., 50.));
        assert_eq!(shape.position(), at(110., 40.));

        let mut shape = panel((Edge::Bottom, Edge::Left));
        shape.press(at(20., 20.), SCREEN);
        drag(&mut shape, at(120., -30.));
        assert_eq!(shape.position(), at(110., 60.));
    }

    #[test]
    fn the_icon_stops_whole_at_every_edge() {
        let mut shape = panel((Edge::Top, Edge::Right));
        shape.press(at(20., 20.), SCREEN);
        drag(&mut shape, at(5000., -5000.));
        assert_eq!(shape.position(), at(0., 0.));
        drag(&mut shape, at(-5000., 5000.));
        assert_eq!(shape.position(), at(960., 660.));
    }

    #[test]
    fn a_shaky_click_does_not_move_it() {
        let mut shape = panel((Edge::Top, Edge::Right));
        shape.press(at(20., 20.), SCREEN);
        drag(&mut shape, at(23., 17.));
        assert_eq!(shape.position(), at(10., 10.));
        assert!(!shape.drag_mut().unwrap().moved);
    }

    #[test]
    fn a_pointer_position_from_before_the_last_move_is_ignored() {
        let mut shape = panel((Edge::Top, Edge::Left));
        shape.press(at(20., 20.), SCREEN);
        drag(&mut shape, at(50., 20.));
        shape.drag_mut().unwrap().applying = true;
        drag(&mut shape, at(52., 20.));
        assert_eq!(shape.position(), at(40., 10.));
    }

    #[test]
    fn bar_and_panel_open_at_the_icon_and_whole() {
        let far = panel((Edge::Top, Edge::Right)).at(at(950., 650.));
        assert_eq!(far.placed(SCREEN).origin, at(950., 650.));
        let bar = far.clone().starting(Form::Compact);
        assert_eq!(bar.placed(SCREEN).origin, at(690., 630.));
        let open = far.starting(Form::Expanded);
        assert_eq!(open.placed(SCREEN).origin, at(590., 90.));
        assert_eq!(open.position(), at(950., 650.));
    }
}
