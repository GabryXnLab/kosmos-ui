use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::DragGhost;
use crate::Kosmos;

/// Rapporto del primo pannello rispettando i minimi in px di entrambi. Se non c'è spazio per i due minimi si
/// dividono in proporzione, così la maniglia non esce mai dal contenitore.
pub fn clamp_split(ratio: f32, total: f32, min_a: f32, min_b: f32) -> f32 {
    if total <= 0. {
        return ratio.clamp(0., 1.);
    }
    if min_a + min_b >= total {
        return if min_a + min_b > 0. { min_a / (min_a + min_b) } else { 0.5 };
    }
    ratio.clamp(min_a / total, 1. - min_b / total)
}

/// Dimensione in px del pannello a misura fissa: dentro `[min, max]` e senza schiacciare l'altro sotto il suo
/// minimo. Se non c'è spazio per i due minimi vince il minimo dell'altro. `total` zero (o NaN) è il contenitore
/// non ancora misurato; negativo è spazio finito.
pub fn clamp_pixels(px: f32, total: f32, min: f32, max: f32, min_other: f32) -> f32 {
    let room = if total != 0. && !total.is_nan() { total - min_other } else { f32::INFINITY };
    clamp_room(px, room, min, max)
}

/// Come `clamp_pixels`, con lo spazio per il pannello già noto: zero o negativo non è «ignoto».
pub(crate) fn clamp_room(px: f32, room: f32, min: f32, max: f32) -> f32 {
    let room = room.max(0.);
    px.min(max).min(room).max(min.min(room))
}

type ResizeEnd = Rc<dyn Fn(f32, &mut Window, &mut App)>;

fn finish_resize(state: &Entity<SplitState>, f: &ResizeEnd, ratio: bool, window: &mut Window, cx: &mut App) {
    if state.update(cx, |s, _| std::mem::take(&mut s.dragging)) {
        let s = state.read(cx);
        f(if ratio { s.ratio } else { s.pixels }, window, cx);
    }
}

#[derive(Clone, PartialEq)]
struct SplitDrag(ElementId);

struct SplitState {
    ratio: f32,
    pixels: f32,
    dragging: bool,
    origin: f32,
    total: f32,
}

/// Due pannelli separati da una maniglia sottile; per più di due si annidano gli `Split`.
/// Lo stato (rapporto) vive nella finestra sotto `id`: l'id deve essere stabile.
#[derive(IntoElement)]
pub struct Split {
    id: ElementId,
    axis: Axis,
    ratio: f32,
    min_a: f32,
    min_b: f32,
    first: Option<AnyElement>,
    second: Option<AnyElement>,
    sized: Option<(bool, f32)>,
    max: f32,
    on_resize_end: Option<ResizeEnd>,
    on_ratio_end: Option<ResizeEnd>,
}

impl Split {
    /// Pannelli affiancati (maniglia verticale).
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self::new(id, Axis::Horizontal)
    }

    /// Pannelli sovrapposti (maniglia orizzontale).
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self::new(id, Axis::Vertical)
    }

    fn new(id: impl Into<ElementId>, axis: Axis) -> Self {
        Self { id: id.into(), axis, ratio: 0.5, min_a: 120., min_b: 120., first: None, second: None, sized: None, max: f32::INFINITY, on_resize_end: None, on_ratio_end: None }
    }

    /// Rapporto iniziale del primo pannello (0..1).
    pub fn ratio(mut self, r: f32) -> Self {
        self.ratio = r;
        self
    }

    /// Dimensioni minime in px del primo e del secondo pannello.
    pub fn min(mut self, a: f32, b: f32) -> Self {
        self.min_a = a;
        self.min_b = b;
        self
    }

    /// Modalità a pixel: il primo pannello ha larghezza (altezza) fissa `px` e il secondo prende il resto.
    /// La misura sopravvive ai ridimensionamenti della finestra; `ratio` non si usa.
    pub fn first_px(mut self, px: f32) -> Self {
        self.sized = Some((true, px));
        self
    }

    /// Come `first_px`, ma a misura fissa è il secondo pannello (pannello laterale a destra o in basso).
    pub fn second_px(mut self, px: f32) -> Self {
        self.sized = Some((false, px));
        self
    }

    /// Massimo in px del pannello a misura fissa (modalità a pixel).
    pub fn max(mut self, px: f32) -> Self {
        self.max = px;
        self
    }

    /// Chiamato al rilascio della maniglia con la nuova misura in px del pannello fisso: qui si salva.
    pub fn on_resize_end(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize_end = Some(Rc::new(f));
        self
    }

    /// Come `on_resize_end` ma per la modalità a rapporto: al rilascio della maniglia riceve il nuovo rapporto (0..1).
    pub fn on_ratio_end(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_ratio_end = Some(Rc::new(f));
        self
    }

    pub fn first(mut self, el: impl IntoElement) -> Self {
        self.first = Some(el.into_any_element());
        self
    }

    pub fn second(mut self, el: impl IntoElement) -> Self {
        self.second = Some(el.into_any_element());
        self
    }
}

const GRIP: f32 = 7.;

impl RenderOnce for Split {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let horizontal = self.axis == Axis::Horizontal;
        let (hairline, stroke) = (k.theme.shape.hairline, k.theme.shape.stroke);
        let (min_a, min_b, id) = (self.min_a, self.min_b, self.id.clone());
        let init = self.ratio;
        let (sized_first, init_px) = self.sized.unwrap_or((true, 0.));
        let pixel_mode = self.sized.is_some();
        let max = self.max;
        let on_end = self.on_resize_end.clone();
        let on_ratio = self.on_ratio_end.clone();
        let state = window
            .use_keyed_state(self.id.clone(), cx, move |_, _| SplitState { ratio: init, pixels: init_px, dragging: false, origin: 0., total: 0. });
        let ratio = state.read(cx).ratio;
        let (min_sized, min_other) = if sized_first { (min_a, min_b) } else { (min_b, min_a) };
        let fixed = clamp_pixels(state.read(cx).pixels, state.read(cx).total, min_sized, max, min_other);

        let measure = {
            let state = state.clone();
            canvas(
                move |b, _, cx| {
                    let (origin, total) = if horizontal { (b.origin.x, b.size.width) } else { (b.origin.y, b.size.height) };
                    let (origin, total) = (f32::from(origin), f32::from(total));
                    if state.read(cx).total != total || state.read(cx).origin != origin {
                        state.update(cx, |s, _| (s.origin, s.total) = (origin, total));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
        };

        let line = div().flex_none().bg(p.line).when(horizontal, |d| d.w(hairline).h_full()).when(!horizontal, |d| d.h(hairline).w_full());
        let no_hover = crate::components::hover_off(window);
        let grip = {
            let state = state.clone();
            let drag_id = id.clone();
            let for_release = state.clone();
            let for_ratio = state.clone();
            div()
                .id(("split-grip", 0usize))
                .group("split-grip")
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .when(horizontal, |d| d.w(px(GRIP)).h_full().cursor_col_resize())
                .when(!horizontal, |d| d.h(px(GRIP)).w_full().cursor_row_resize())
                .on_drag(SplitDrag(id.clone()), |_, _, _, cx| cx.new(|_| DragGhost))
                .on_drag_move(move |e: &DragMoveEvent<SplitDrag>, window, cx| {
                    if e.drag(cx).0 != drag_id {
                        return;
                    }
                    let pos = if horizontal { e.event.position.x } else { e.event.position.y };
                    state.update(cx, |s, _| {
                        if s.total <= 0. {
                            return;
                        }
                        if pixel_mode {
                            let raw = if sized_first { f32::from(pos) - s.origin } else { s.origin + s.total - f32::from(pos) };
                            s.pixels = clamp_pixels(raw, s.total, min_sized, max, min_other);
                            s.dragging = true;
                        } else {
                            s.ratio = clamp_split((f32::from(pos) - s.origin) / s.total, s.total, min_a, min_b);
                            s.dragging = true;
                        }
                    });
                    window.refresh();
                })
                .when_some(on_end.filter(|_| pixel_mode), |d, f| {
                    let (up, up_out, f_out) = (for_release.clone(), for_release, f.clone());
                    d.on_mouse_up(MouseButton::Left, move |_, window, cx| finish_resize(&up, &f, false, window, cx))
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| finish_resize(&up_out, &f_out, false, window, cx))
                })
                .when_some(on_ratio.filter(|_| !pixel_mode), |d, f| {
                    let (up, up_out, f_out) = (for_ratio.clone(), for_ratio, f.clone());
                    d.on_mouse_up(MouseButton::Left, move |_, window, cx| finish_resize(&up, &f, true, window, cx))
                        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| finish_resize(&up_out, &f_out, true, window, cx))
                })
                .child(
                    line.group_hover("split-grip", move |st| if !no_hover {
                        let st = st.bg(p.accent);
                        if horizontal { st.w(stroke) } else { st.h(stroke) }
                    } else {
                        st
                    }),
                )
        };

        let pane = |el: Option<AnyElement>| div().min_w_0().min_h_0().overflow_hidden().children(el);
        div()
            .relative()
            .size_full()
            .flex()
            .when(!horizontal, |d| d.flex_col())
            .child(measure)
            .child(
                pane(self.first)
                    .map(|d| match (pixel_mode, sized_first) {
                        (false, _) => d.flex_none().when(horizontal, |d| d.w(relative(ratio))).when(!horizontal, |d| d.h(relative(ratio))),
                        (true, true) => d.flex_none().when(horizontal, |d| d.w(px(fixed))).when(!horizontal, |d| d.h(px(fixed))),
                        (true, false) => d.flex_1(),
                    })
                    .when(horizontal, |d| d.min_w(px(min_a)).h_full())
                    .when(!horizontal, |d| d.min_h(px(min_a)).w_full()),
            )
            .child(grip)
            .child(
                pane(self.second)
                    .when(pixel_mode && !sized_first, |d| d.flex_none().when(horizontal, |d| d.w(px(fixed))).when(!horizontal, |d| d.h(px(fixed))))
                    .when(!(pixel_mode && !sized_first), |d| d.flex_1())
                    .when(horizontal, |d| d.min_w(px(min_b)).h_full())
                    .when(!horizontal, |d| d.min_h(px(min_b)).w_full()),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{clamp_pixels, clamp_split};

    #[test]
    fn pixels_inside_untouched() {
        assert_eq!(clamp_pixels(300., 1000., 200., 500., 200.), 300.);
    }

    #[test]
    fn pixels_respect_min_max_and_room() {
        assert_eq!(clamp_pixels(50., 1000., 200., 500., 200.), 200.);
        assert_eq!(clamp_pixels(900., 1000., 200., 500., 200.), 500.);
        // la finestra si stringe: l'altro pannello tiene il suo minimo
        assert_eq!(clamp_pixels(500., 600., 200., 500., 200.), 400.);
        // nemmeno i due minimi ci stanno: vince il minimo dell'altro
        assert_eq!(clamp_pixels(300., 300., 200., 500., 200.), 100.);
    }

    #[test]
    fn pixels_negative_total_is_no_room() {
        assert_eq!(clamp_pixels(300., -8., 200., 500., 320.), 0.);
    }

    #[test]
    fn pixels_unmeasured_total_only_clamps_min_max() {
        assert_eq!(clamp_pixels(900., 0., 200., 500., 200.), 500.);
    }

    #[test]
    fn inside_is_untouched() {
        assert_eq!(clamp_split(0.4, 1000., 100., 100.), 0.4);
    }

    #[test]
    fn respects_min_a() {
        assert_eq!(clamp_split(0.02, 1000., 100., 100.), 0.1);
    }

    #[test]
    fn respects_min_b() {
        assert_eq!(clamp_split(0.99, 1000., 100., 200.), 0.8);
    }

    #[test]
    fn no_room_splits_proportionally() {
        assert_eq!(clamp_split(0.9, 150., 100., 50.), 100. / 150.);
    }

    #[test]
    fn unmeasured_total_only_clamps_unit_range() {
        assert_eq!(clamp_split(1.5, 0., 100., 100.), 1.);
        assert_eq!(clamp_split(-1., 0., 100., 100.), 0.);
    }

    #[test]
    fn zero_minimums_allow_full_range() {
        assert_eq!(clamp_split(0.0, 500., 0., 0.), 0.0);
        assert_eq!(clamp_split(1.0, 500., 0., 0.), 1.0);
    }
}
