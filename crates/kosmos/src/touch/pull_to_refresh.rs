use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layer::settle;
use super::{AxisDrag, DragLayer, MIN_TARGET, drag_frame, drag_state};
use crate::components::icon;
use crate::{IconButton, IconName, Kosmos, Labels, Spinner, TypeStyled};

type OnRefresh = Rc<dyn Fn(&mut Window, &mut App)>;

/// Area che scorre e si aggiorna tirandola giù quando è in cima. L'equivalente senza gesto è il bottone «Aggiorna»
/// nella riga in testa, accanto al titolo. Riempie il contenitore, che deve avere un'altezza.
///
/// L'aggiornamento è dell'app: `on_refresh` lo avvia e `refreshing` dice finché dura; l'area torna su da sola.
#[derive(IntoElement)]
pub struct PullToRefresh {
    id: ElementId,
    refreshing: bool,
    title: Option<SharedString>,
    handle: Option<ScrollHandle>,
    progress: Option<f32>,
    on_refresh: Option<OnRefresh>,
    children: Vec<AnyElement>,
}

impl PullToRefresh {
    pub fn new(id: impl Into<ElementId>, refreshing: bool) -> Self {
        Self { id: id.into(), refreshing, title: None, handle: None, progress: None, on_refresh: None, children: Vec::new() }
    }

    /// Titolo nella riga in testa, accanto al bottone.
    pub fn title(mut self, t: impl Into<SharedString>) -> Self {
        self.title = Some(t.into());
        self
    }

    /// Lo scorrimento dell'area, se l'app deve leggerlo o spostarlo.
    pub fn handle(mut self, h: &ScrollHandle) -> Self {
        self.handle = Some(h.clone());
        self
    }

    /// Un numero esterno al posto del dito, finché è `Some`: 1 = tirata fino alla soglia.
    pub fn progress(mut self, p: Option<f32>) -> Self {
        self.progress = p;
        self
    }

    pub fn on_refresh(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_refresh = Some(Rc::new(f));
        self
    }
}

impl ParentElement for PullToRefresh {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PullToRefresh {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp) = (*k.palette(), k.theme.shape, k.theme.space);
        let (now, animate, settle) = (cx.background_executor().now(), !cx.reduce_motion(), settle(cx));
        let (refreshing, progress) = (self.refreshing, self.progress);
        let hold = f32::from(MIN_TARGET + sp.s4);

        let state = drag_state(&self.id, window, cx, || AxisDrag::new(0).hard_min().must_reach());
        let own = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "scroll".into()), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        let scroll = self.handle.unwrap_or(own);
        let settled = state.update(cx, |st, _| {
            st.drag.layout(&[0., hold], hold * 2., settle, now);
            let settled = st.external(progress, animate, now);
            if settled.is_none() && !st.drag.held() && st.drag.current() != usize::from(refreshing) {
                st.drag.settle_to(usize::from(refreshing), animate, now);
            }
            settled
        });
        let refresh = self.on_refresh.filter(|_| !refreshing);
        if let (Some(1), Some(f)) = (settled, refresh.clone()) {
            window.defer(cx, move |w, cx| f(w, cx));
        }

        let position = drag_frame(&state, window, cx);
        let pulled = (position / hold).clamp(0., 1.);
        let sign = if refreshing { Spinner::new(ElementId::NamedChild(self.id.clone().into(), "spin".into())).size(s.icon).into_any_element() } else { icon(IconName::ArrowDown).size(s.icon).color(p.fg2).into_any_element() };
        let indicator = (position > 0.).then(|| div().absolute().top_0().left_0().right_0().h(px(position)).flex().items_center().justify_center().overflow_hidden().opacity(pulled).child(sign));

        let label = Labels::get(cx).touch.refresh.clone();
        let button = IconButton::new(ElementId::NamedChild(self.id.clone().into(), "refresh".into()), IconName::RotateCcw, label).side(Some(MIN_TARGET)).disabled(refreshing);
        let button = match refresh.clone() {
            Some(f) => button.on_click(move |_, w, cx| f(w, cx)), // componente: IconButton
            None => button,
        };
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(sp.s2)
            .child(div().flex_1().min_w_0().truncate().type_style(k.theme.type_scale.title, None).text_color(p.fg).children(self.title.map(crate::inspect::text)))
            .child(button);
        let scroll_seen = scroll.clone();
        let body = div()
            .id("pull-body")
            .relative()
            .top(px(position))
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(self.children);
        let layer = DragLayer::new(&state, Axis::Vertical)
            .can_start(move |start, _| !refreshing && start.delta > 0. && scroll.offset().y >= Pixels::ZERO)
            .on_release(move |ix, w, cx| {
                if ix == 1 && let Some(f) = &refresh {
                    f(w, cx)
                }
            });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .size_full()
            .child(header)
            .child(div().relative().flex_1().min_h_0().w_full().overflow_hidden().children(indicator).child(crate::inspect::scroll_area(body, "pull-body", crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Handle(scroll_seen))).child(layer))
    }
}
