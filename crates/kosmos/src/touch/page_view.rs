use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layer::settle;
use super::{AxisDrag, DragLayer, MIN_TARGET, drag_frame, drag_state};
use crate::components::interact::{Control, FocusGroup};
use crate::components::{OnClick, mix};
use crate::inspect::Role;
use crate::labels::fill;
use crate::{Kosmos, Labels};

type BuildPage = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Pagine affiancate a tutta larghezza, una alla volta: si sfogliano col dito o col mouse, o dai segni in basso (← e →
/// fra i segni, Invio apre la pagina). Riempie il contenitore, che deve avere un'altezza.
///
/// La pagina corrente è dell'app (`index`, `on_change`). Si costruiscono solo le pagine che si vedono: una da ferme,
/// due durante lo sfoglio.
#[derive(IntoElement)]
pub struct PageView {
    id: ElementId,
    count: usize,
    index: usize,
    page: BuildPage,
    names: Vec<SharedString>,
    progress: Option<f32>,
    on_change: Option<OnChange>,
}

impl PageView {
    pub fn new<E: IntoElement>(id: impl Into<ElementId>, count: usize, index: usize, page: impl Fn(usize, &mut Window, &mut App) -> E + 'static) -> Self {
        Self { id: id.into(), count, index: index.min(count.saturating_sub(1)), page: Box::new(move |i, w, cx| page(i, w, cx).into_any_element()), names: Vec::new(), progress: None, on_change: None }
    }

    /// Nomi accessibili delle pagine; senza, «Pagina 2».
    pub fn names<S: Into<SharedString>>(mut self, names: impl IntoIterator<Item = S>) -> Self {
        self.names = names.into_iter().map(Into::into).collect();
        self
    }

    /// Un numero esterno al posto del dito, finché è `Some`: 0 = prima pagina, 1 = ultima.
    pub fn progress(mut self, p: Option<f32>) -> Self {
        self.progress = p;
        self
    }

    /// Chiamata con la pagina scelta, mai con la corrente.
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for PageView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, sp) = (*k.palette(), k.theme.space);
        let (now, animate, settle) = (cx.background_executor().now(), !cx.reduce_motion(), settle(cx));
        let (count, index, progress) = (self.count, self.index, self.progress);

        let state = drag_state(&self.id, window, cx, || AxisDrag::new(index).one_step());
        let (width, settled) = state.update(cx, |st, _| {
            let width = f32::from(st.size().width);
            let stops: Vec<f32> = (0..count).map(|i| i as f32 * width).collect();
            st.drag.layout(&stops, width, settle, now);
            let settled = st.external(progress, animate, now);
            if settled.is_none() && !st.drag.held() && st.drag.current() != index {
                st.drag.settle_to(index, animate && width > 0., now);
            }
            (width, settled)
        });
        let change = self.on_change.map(|f| -> OnChange {
            Rc::new(move |to, w, cx| {
                if to != index {
                    f(to, w, cx)
                }
            })
        });
        if let (Some(ix), Some(f)) = (settled, change.clone()) {
            window.defer(cx, move |w, cx| f(ix, w, cx));
        }

        let position = drag_frame(&state, window, cx);
        // Prima del primo disegno la larghezza non c'è: si mostra la pagina corrente, ferma.
        let at = if width > 0. { position / width } else { index as f32 };
        let pages: Vec<AnyElement> = (0..count)
            .filter(|i| (*i as f32 - at).abs() < 0.999)
            .map(|i| div().id(("page", i)).absolute().top_0().left(relative(i as f32 - at)).size_full().child((self.page)(i, window, cx)).into_any_element())
            .collect();

        let labels = Labels::get(cx).navigation.page.clone();
        let names: Vec<SharedString> = (0..count).map(|i| self.names.get(i).cloned().unwrap_or_else(|| fill(&labels, "n", i + 1).into())).collect();
        let mut dots = FocusGroup::new(ElementId::NamedChild(self.id.clone().into(), "dots".into())).flex().flex_none().flex_wrap().justify_center();
        let radius = k.theme.shape.control_radius();
        let marks: Vec<AnyElement> = dots.within(window, cx, |window, cx| {
            names
                .into_iter()
                .enumerate()
                .map(|(i, name)| {
                    // Il segno segue la posizione, non la pagina scelta: durante lo sfoglio passa dall'uno all'altro.
                    let near = (1. - (i as f32 - at).abs()).clamp(0., 1.);
                    let go = change.clone().map(|f| -> OnClick { Box::new(move |_, w, cx| f(i, w, cx)) });
                    Control::new(ElementId::NamedChild(self.id.clone().into(), format!("dot-{i}").into()), name, Role::Tab)
                        .selected(i == index)
                        .roving()
                        .activate(go)
                        .build(radius, window, cx, |_, d| d.flex().flex_none().items_center().justify_center().size(MIN_TARGET).child(div().size(sp.s2).rounded(sp.s1).bg(mix(p.line_strong, p.accent, near))))
                        .into_any_element()
                })
                .collect()
        });

        let mut layer = DragLayer::new(&state, Axis::Horizontal).reversed();
        if let Some(f) = change {
            layer = layer.on_release(move |ix, w, cx| f(ix, w, cx));
        }
        let seen_id = self.id.clone();
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .size_full()
            .child(crate::inspect::scroll_area(div().relative().flex_1().min_h_0().w_full().overflow_hidden().children(pages).child(layer), seen_id, crate::inspect::ScrollAxis::X, crate::inspect::Extent::Pages(count)))
            .when(count > 1, |d| d.child(dots.children(marks)))
    }
}
