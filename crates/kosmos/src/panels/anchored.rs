use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::{Align, POPUP_PRIORITY, Placement, Positioner};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// Distanza fra innesco e contenuto (px) e margine minimo dal bordo della finestra.
pub(crate) const GAP: f32 = 6.;
pub(crate) const WINDOW_MARGIN: f32 = 8.;

#[derive(Default)]
struct Measured {
    bounds: Bounds<Pixels>,
    captured: bool,
}

/// Innesco più contenuto posizionato accanto: `Positioner::side` di gpui-base sceglie il lato, ribalta sul lato
/// opposto se non c'è spazio e tiene il contenuto dentro la finestra. `root` è l'elemento dell'innesco già
/// provvisto dei suoi gestori (clic, hover); i limiti misurati sono quelli del fotogramma precedente.
#[derive(IntoElement)]
pub(crate) struct Anchored {
    pub(crate) id: ElementId,
    pub(crate) root: Stateful<Div>,
    pub(crate) trigger: AnyElement,
    pub(crate) content: Option<AnyElement>,
    pub(crate) placement: Placement,
    pub(crate) align: Align,
    /// Lato su cui il contenuto è finito (dopo l'eventuale ribaltamento), per chi vuole disegnarci sopra.
    pub(crate) resolved: Option<Rc<Cell<Option<Placement>>>>,
}

impl RenderOnce for Anchored {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id, "anchored"), cx, |_, _| Measured::default());
        let (bounds, captured) = {
            let s = state.read(cx);
            (s.bounds, s.captured)
        };
        let measure = canvas(
            {
                let state = state.clone();
                move |bounds, window, cx| {
                    let first = state.update(cx, |s, _| {
                        let first = !s.captured;
                        s.bounds = bounds;
                        s.captured = true;
                        first
                    });
                    if first {
                        window.request_animation_frame();
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
        .top_0()
        .left_0();
        let resolved = self.resolved;
        let root = self.root.child(self.trigger).child(measure);
        match self.content {
            Some(content) if captured => root.child(
                deferred(
                    Positioner::side(bounds)
                        .placement(self.placement)
                        .align(self.align)
                        .offset(px(GAP))
                        .margin(px(WINDOW_MARGIN))
                        .occlude()
                        .on_position(move |p| {
                            if let Some(r) = &resolved {
                                r.set(p.placement);
                            }
                        })
                        .child(content),
                )
                .with_priority(POPUP_PRIORITY),
            ),
            _ => root,
        }
    }
}
