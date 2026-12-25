use std::rc::Rc;

use gpui_kit::base::Sheet as BaseSheet;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layer::settle;
use super::{AxisDrag, DragLayer, MIN_TARGET, drag_frame, drag_state};
use crate::components::interact::Control;
use crate::inspect::{Inspect, Probe, Role};
use crate::{Elevation, IconButton, IconName, Kosmos, Labels, TypeStyled, safe_insets};

type OnOpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Foglio dal basso con punti d'arresto: segue il dito, si lascia riprendere a metà corsa e si chiude tirandolo giù.
///
/// Lo stato aperto è dell'app: `open` dice se c'è, `on_open_change` arriva quando il gesto, Esc, il velo o la X lo
/// chiudono (o un numero esterno lo apre). Si mette come ultimo figlio della vista radice, sempre: da chiuso non disegna
/// nulla. Da tastiera la maniglia passa da un arresto all'altro e la X chiude.
#[derive(IntoElement)]
pub struct BottomSheet {
    id: ElementId,
    title: SharedString,
    open: bool,
    stops: Vec<f32>,
    body: Option<AnyElement>,
    progress: Option<f32>,
    on_open_change: Option<OnOpenChange>,
}

/// Fuoco e scorrimento del foglio, tenuti anche da chiuso.
struct SheetFocus {
    handle: FocusHandle,
    restore: Option<WeakFocusHandle>,
    scroll: ScrollHandle,
    open: bool,
}

impl BottomSheet {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), open: false, stops: vec![1.], body: None, progress: None, on_open_change: None }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Altezze d'arresto come frazioni (0-1) dell'altezza disponibile, in qualunque ordine; si apre sulla più bassa.
    pub fn stops(mut self, stops: impl IntoIterator<Item = f32>) -> Self {
        self.stops = stops.into_iter().filter(|s| *s > 0.).map(|s| s.min(1.)).collect();
        if self.stops.is_empty() {
            self.stops.push(1.);
        }
        self.stops.sort_by(f32::total_cmp);
        self
    }

    pub fn body(mut self, el: impl IntoElement) -> Self {
        self.body = Some(el.into_any_element());
        self
    }

    /// Un numero esterno al posto del dito, finché è `Some`: 0 = chiuso, 1 = l'arresto più alto. Quando torna `None` il
    /// foglio va all'arresto scelto da posizione e velocità, come al rilascio.
    pub fn progress(mut self, p: Option<f32>) -> Self {
        self.progress = p;
        self
    }

    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for BottomSheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let (now, animate, settle) = (cx.background_executor().now(), !cx.reduce_motion(), settle(cx));
        // Il fondo del foglio arriva al bordo dello schermo: ogni arresto aggiunge il margine basso alla parte utile.
        let safe = safe_insets(window, cx);
        let full = f32::from((window.viewport_size().height - sp.s12 - safe.top - safe.bottom).max(MIN_TARGET));
        let floor = f32::from(safe.bottom);
        let stops: Vec<f32> = std::iter::once(0.).chain(self.stops.iter().map(|f| f * full + floor)).collect();
        let (last, top) = (stops.len() - 1, stops.last().copied().unwrap_or(0.));

        let state = drag_state(&self.id, window, cx, || AxisDrag::new(0).hard_min());
        let (open, progress) = (self.open, self.progress);
        let settled = state.update(cx, |st, _| {
            st.drag.layout(&stops, full, settle, now);
            let settled = st.external(progress, animate, now);
            // L'app comanda: il foglio va dove dice `open`, salvo mentre qualcuno lo muove o lo ha appena lasciato.
            if settled.is_none() && !st.drag.held() && open != (st.drag.current() > 0) {
                st.drag.settle_to(usize::from(open), animate, now);
            }
            settled
        });
        let change = self.on_open_change;
        if let (Some(ix), Some(f)) = (settled, change.clone()) {
            window.defer(cx, move |w, cx| f(ix > 0, w, cx));
        }

        let focus = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "sheet-focus".into()), cx, |_, cx| SheetFocus { handle: cx.focus_handle(), restore: None, scroll: ScrollHandle::new(), open: false });
        let was_open = focus.read(cx).open;
        if open != was_open {
            let handle = focus.read(cx).handle.clone();
            let restore = if open { window.focused(cx).map(|h| h.downgrade()) } else { None };
            let previous = focus.update(cx, |f, _| {
                f.open = open;
                std::mem::replace(&mut f.restore, restore)
            });
            if open {
                window.focus(&handle, cx);
            } else if handle.contains_focused(window, cx) && let Some(h) = previous.and_then(|h| h.upgrade()) {
                window.focus(&h, cx);
            }
        }

        let position = drag_frame(&state, window, cx);
        let current = state.read(cx).drag.current();
        if position <= 0. && !open && progress.is_none() {
            return Empty.into_any_element();
        }
        let (handle, scroll) = (focus.read(cx).handle.clone(), focus.read(cx).scroll.clone());

        let close = {
            let change = change.clone();
            move |w: &mut Window, cx: &mut App| {
                if let Some(f) = &change {
                    f(false, w, cx)
                }
            }
        };
        // Tastiera e accessibilità: la maniglia fa il giro degli arresti che il dito raggiunge trascinando.
        let labels = Labels::get(cx);
        let (close_label, grip_label) = (labels.common.close.clone(), if current < last { labels.touch.expand.clone() } else { labels.touch.collapse.clone() });
        let cycle = state.clone();
        let radius = s.control_radius();
        let grip = (last > 1).then(|| {
            Control::new(ElementId::NamedChild(self.id.clone().into(), "grip".into()), grip_label, Role::Button)
                .activate(Some(Box::new(move |_, _, cx| {
                    let (now, animate) = (cx.background_executor().now(), !cx.reduce_motion());
                    cycle.update(cx, |st, cx| {
                        let next = if st.drag.current() < last { st.drag.current() + 1 } else { 1 };
                        st.drag.settle_to(next, animate, now);
                        cx.notify();
                    });
                })))
                .build(radius, window, cx, |_, d| d.flex().flex_none().items_center().justify_center().size(MIN_TARGET).child(div().w(sp.s8).h(sp.s1).rounded(radius).bg(p.line_strong)))
        });
        let close_x = close.clone();
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(sp.s2)
            .h(MIN_TARGET + sp.s2)
            .pl(sp.s4 + safe.left)
            .pr(sp.s4 + safe.right)
            .border_b_1()
            .border_color(p.line)
            .child({
                let t = self.title.clone();
                div().flex_1().min_w_0().truncate().type_style(k.theme.type_scale.title, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).probe(|| Probe::new(Role::Heading).text(t).level(2)).child(self.title)
            })
            .children(grip)
            .child(IconButton::new(ElementId::NamedChild(self.id.clone().into(), "close".into()), IconName::X, close_label).side(Some(MIN_TARGET)).on_click(move |_, w, cx| close_x(w, cx))); // componente: IconButton
        // Il corpo è alto come l'arresto maggiore e a metà sporge sotto la finestra: il margine in fondo lo lascia scorrere tutto.
        let hidden = px(top - stops[current.max(1).min(last)]);
        let scroll_seen = scroll.clone();
        let body = div()
            .id("bottom-sheet-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .pl(sp.s4 + safe.left)
            .pr(sp.s4 + safe.right)
            .pt(sp.s3)
            .pb(sp.s4 + hidden + safe.bottom)
            .text_color(p.fg)
            .type_style(k.theme.type_scale.body, None)
            .children(self.body);
        let release = change;
        let layer = DragLayer::new(&state, Axis::Vertical)
            .reversed()
            .can_start({
                let state = state.clone();
                // Dal corpo, a foglio tutto aperto, si trascina solo tirando giù una lista già in cima: il resto è scorrimento.
                move |start, cx| start.local.y <= MIN_TARGET + sp.s2 || state.read(cx).drag.current() < last || (start.delta < 0. && scroll.offset().y >= Pixels::ZERO)
            })
            .on_release(move |ix, w, cx| {
                if ix == 0 && let Some(f) = &release {
                    f(false, w, cx)
                }
            });
        let panel = div()
            .id("bottom-sheet-panel")
            .absolute()
            .left_0()
            .right_0()
            .bottom(px((position - top).min(0.)))
            .h(px(position.max(top)))
            .flex()
            .flex_col()
            .occlude()
            .rounded_t(s.r_lg)
            .overflow_hidden()
            .bg(p.surface)
            .border_t_1()
            .border_color(p.line_strong)
            .shadow(p.shadow(Elevation::Modal, s.card_shadow))
            .child(header)
            .child(crate::inspect::scroll_area(body, "bottom-sheet-body", crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Handle(scroll_seen)))
            .child(layer);
        let seen = (position / stops[1]).clamp(0., 1.);
        BaseSheet::new(cx)
            .focus_handle(handle)
            .overlay(div().absolute().inset_0().bg(p.scrim).opacity(seen))
            .overlay_closable(open)
            .request_close(close)
            .surface(panel)
            .into_any_element()
    }
}
