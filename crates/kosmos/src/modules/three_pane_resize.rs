//! Larghezze e maniglie di trascinamento di `ThreePane`: vincoli puri (testati senza finestra) e stato del trascinamento.

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::Kosmos;
use crate::panels::{DragGhost, clamp_room};

/// Larghezza minima del centro: i laterali non lo schiacciano sotto questa misura.
pub const CENTER_MIN: f32 = 320.;

/// Un laterale ridimensionabile: larghezza richiesta e limiti.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideSize {
    pub width: f32,
    pub min: f32,
    pub max: f32,
}

/// Larghezze effettive dei due laterali dentro `total` px (maniglie incluse in `handles`): ciascuno resta in
/// `[min, max]` e il centro tiene almeno `center_min`. Un laterale compresso o assente passa la larghezza fissa (`Err`) al
/// posto di una `SideSize`. Prima si assesta il sinistro (lasciando all'altro almeno il suo minimo), poi il destro.
pub fn fit_sides(total: f32, handles: f32, center_min: f32, left: Result<SideSize, f32>, right: Result<SideSize, f32>) -> (f32, f32) {
    let least = |s: &Result<SideSize, f32>| s.as_ref().map_or_else(|f| *f, |s| s.min);
    let avail = total - handles;
    // Con `total` misurato lo spazio residuo vale anche a zero o sotto; senza misura valgono solo i limiti.
    let room = |left_over: f32| if total > 0. { left_over } else { f32::INFINITY };
    let l = match left {
        Ok(s) => clamp_room(s.width, room(avail - center_min - least(&right)), s.min, s.max),
        Err(f) => f,
    };
    let r = match right {
        Ok(s) => clamp_room(s.width, room(avail - l - center_min), s.min, s.max),
        Err(f) => f,
    };
    (l, r)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Side {
    Left,
    Right,
}

#[derive(Clone, PartialEq)]
struct PaneDrag(ElementId, Side);

/// Stato del trascinamento, nella finestra sotto l'id del `ThreePane`.
#[derive(Default)]
pub(crate) struct ResizeState {
    /// Larghezze scelte con la maniglia; finché sono `None` vale quella data dall'app.
    pub left: Option<f32>,
    pub right: Option<f32>,
    dragging: Option<Side>,
    origin: f32,
    total: f32,
}

impl ResizeState {
    pub fn total(&self) -> f32 {
        self.total
    }

    /// Larghezza in px dal bordo dato, per un puntatore a `pos`.
    fn width_at(&self, side: Side, pos: f32) -> f32 {
        match side {
            Side::Left => pos - self.origin,
            Side::Right => self.origin + self.total - pos,
        }
    }
}

pub(crate) type OnResizeEnd = std::rc::Rc<dyn Fn(Option<f32>, Option<f32>, &mut Window, &mut App)>;

/// Rileva origine e larghezza del contenitore a ogni fotogramma.
pub(crate) fn measure(state: &Entity<ResizeState>) -> impl IntoElement {
    let state = state.clone();
    canvas(
        move |b, _, cx| {
            let (origin, total) = (f32::from(b.origin.x), f32::from(b.size.width));
            if state.read(cx).total != total || state.read(cx).origin != origin {
                state.update(cx, |s, _| (s.origin, s.total) = (origin, total));
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
}

/// Maniglia fra due pannelli: occupa lo spazio del gutter, si accende al passaggio. `fit` rimette nei limiti la
/// larghezza trascinata, dato il totale (stessi vincoli di `fit_sides`); al rilascio `on_end` riceve le larghezze scelte.
pub(crate) fn handle(
    id: &ElementId,
    side: Side,
    state: &Entity<ResizeState>,
    fit: impl Fn(Side, f32, f32) -> f32 + 'static,
    on_end: Option<OnResizeEnd>,
    no_hover: bool,
    cx: &App,
) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let (p, gutter) = (*k.palette(), k.theme.shape.gutter);
    let (hairline, stroke) = (k.theme.shape.hairline, k.theme.shape.stroke);
    let group = SharedString::from(format!("three-pane-grip-{side:?}"));
    let (drag_id, drag_state) = (id.clone(), state.clone());
    let (up, up_out) = (state.clone(), state.clone());
    let finish = move |st: &Entity<ResizeState>, w: &mut Window, cx: &mut App| {
        if st.update(cx, |s, _| s.dragging.take()).is_some() {
            let (l, r) = {
                let s = st.read(cx);
                (s.left, s.right)
            };
            if let Some(f) = &on_end {
                f(l, r, w, cx);
            }
        }
    };
    let finish_out = finish.clone();
    div()
        .id((id.clone(), match side { Side::Left => "grip-l", Side::Right => "grip-r" }))
        .group(group.clone())
        .flex_none()
        .flex()
        .justify_center()
        .w(gutter.max(k.theme.space.s2))
        .h_full()
        .cursor_col_resize()
        .on_drag(PaneDrag(id.clone(), side), |_, _, _, cx| cx.new(|_| DragGhost))
        .on_drag_move(move |e: &DragMoveEvent<PaneDrag>, window, cx| {
            let d = e.drag(cx);
            if d.0 != drag_id || d.1 != side {
                return;
            }
            drag_state.update(cx, |s, _| {
                if s.total <= 0. {
                    return;
                }
                let w = fit(side, s.width_at(side, f32::from(e.event.position.x)), s.total);
                match side {
                    Side::Left => s.left = Some(w),
                    Side::Right => s.right = Some(w),
                }
                s.dragging = Some(side);
            });
            window.refresh();
        })
        .on_mouse_up(MouseButton::Left, move |_, w, cx| finish(&up, w, cx))
        .on_mouse_up_out(MouseButton::Left, move |_, w, cx| finish_out(&up_out, w, cx))
        .child(div().w(hairline).h_full().group_hover(group, move |st| if !no_hover { st.bg(p.accent).w(stroke) } else { st }))
}

#[cfg(test)]
mod tests {
    use super::{SideSize, fit_sides};

    const L: SideSize = SideSize { width: 288., min: 200., max: 420. };
    const R: SideSize = SideSize { width: 312., min: 240., max: 480. };

    #[test]
    fn widths_inside_limits_are_kept() {
        assert_eq!(fit_sides(1400., 16., 320., Ok(L), Ok(R)), (288., 312.));
    }

    #[test]
    fn widths_follow_min_and_max() {
        let (l, r) = fit_sides(1400., 16., 320., Ok(SideSize { width: 50., ..L }), Ok(SideSize { width: 900., ..R }));
        assert_eq!((l, r), (200., 480.));
    }

    #[test]
    fn center_keeps_its_minimum_when_the_window_shrinks() {
        // 784 utili: il sinistro lascia 320 al centro e 240 (minimo) al destro
        let (l, r) = fit_sides(800., 16., 320., Ok(L), Ok(R));
        assert_eq!((l, r), (224., 240.));
        assert!(784. - l - r >= 320.);
    }

    #[test]
    fn no_room_left_is_not_an_unknown_width() {
        // Il sinistro compresso occupa più di quanto c'è: al destro non resta nulla (residuo -8, 0 e 6).
        for total in [296., 304., 310.] {
            assert_eq!(fit_sides(total, 16., 320., Err(288.), Ok(R)), (288., 0.), "{total}");
        }
        // Maniglie larghe quanto il contenitore: residuo zero anche per il sinistro.
        assert_eq!(fit_sides(16., 16., 320., Ok(L), Err(0.)), (0., 0.));
    }

    #[test]
    fn unmeasured_total_keeps_requested_widths() {
        assert_eq!(fit_sides(0., 16., 320., Ok(L), Ok(R)), (288., 312.));
    }

    #[test]
    fn collapsed_side_is_not_negotiable() {
        assert_eq!(fit_sides(1000., 8., 320., Err(56.), Ok(R)), (56., 312.));
        assert_eq!(fit_sides(1000., 8., 320., Ok(L), Err(56.)), (288., 56.));
        // il destro compresso lascia più posto al sinistro
        assert_eq!(fit_sides(700., 8., 320., Ok(SideSize { width: 420., ..L }), Err(56.)), (316., 56.));
    }
}
