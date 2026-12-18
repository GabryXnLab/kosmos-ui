//! Menu contestuale (clic destro) con uscita animata (§C6): il menu si apre al punto del clic e, chiuso, resta montato
//! per `Motion::fast` (subito con il movimento ridotto). `PopupMenu` resta il contenuto e emette `DismissEvent`.
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::menu::MenuBuilder;
use crate::PopupMenu;

#[derive(Default)]
struct Slot {
    open: bool,
    position: Point<Pixels>,
    menu: Option<Entity<PopupMenu>>,
    /// Dove stava il focus prima dell'apertura: ci torna alla chiusura.
    previous_focus: Option<FocusHandle>,
}

#[derive(IntoElement)]
pub(crate) struct ContextMenuHost<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> {
    id: ElementId,
    element: E,
    build: Rc<MenuBuilder>,
}

impl<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> ContextMenuHost<E> {
    pub(crate) fn new(id: ElementId, element: E, build: Rc<MenuBuilder>) -> Self {
        Self { id, element, build }
    }
}

/// Identificatore del menu contestuale di un elemento con id (lo stesso che `context_menu` ne ricava).
pub(crate) fn host_id(element: &ElementId) -> ElementId {
    ElementId::Name(format!("context-menu-{element:?}").into())
}

/// Il menu contestuale dell'elemento con id `element` è aperto (compresa l'uscita animata, no).
pub(crate) fn is_open(element: &ElementId, window: &mut Window, cx: &mut App) -> bool {
    window.use_keyed_state(host_id(element), cx, |_, _| Slot::default()).read(cx).open
}

fn close(slot: &Entity<Slot>, parent: EntityId, window: &mut Window, cx: &mut App) {
    let focus = slot.update(cx, |s, _| {
        s.open = false;
        s.previous_focus.clone()
    });
    if let Some(f) = focus {
        f.focus(window, cx);
    }
    cx.notify(parent);
}

impl<E: InteractiveElement + ParentElement + Styled + IntoElement + 'static> RenderOnce for ContextMenuHost<E> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let slot = window.use_keyed_state(self.id.clone(), cx, |_, _| Slot::default());
        let parent = window.current_view();
        let open = slot.read(cx).open;
        let element = self.element.on_mouse_down(MouseButton::Right, {
            let slot = slot.clone();
            move |e, window, cx| {
                cx.stop_propagation();
                let focus = window.focused(cx);
                slot.update(cx, |s, _| *s = Slot { open: true, position: e.position, menu: None, previous_focus: focus });
                cx.notify(parent);
            }
        });
        let Some(t) = crate::overlays::presence::sample((self.id.clone(), "presence"), open, window, cx) else {
            return element.into_any_element();
        };
        let existing = slot.read(cx).menu.clone();
        let menu = match existing {
            Some(menu) => menu,
            None => {
                let b = self.build.clone();
                let menu = PopupMenu::build(window, cx, move |m, w, cx| b(m, w, cx));
                menu.focus_handle(cx).focus(window, cx);
                let slot_c = slot.clone();
                window.subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| close(&slot_c, parent, window, cx)).detach();
                slot.update(cx, |s, _| s.menu = Some(menu.clone()));
                menu
            }
        };
        let position = slot.read(cx).position;
        let menu = super::menu::trapped(&(self.id.clone(), "menu"), menu, cx);
        let slot_out = slot.clone();
        let layer = deferred(
            anchored().child(
                div().w(window.bounds().size.width).h(window.bounds().size.height).on_scroll(|_, _, cx| cx.stop_propagation()).child(
                    anchored().position(position).snap_to_window_with_margin(px(super::anchored::WINDOW_MARGIN)).child(
                        div()
                            .id((self.id, "menu"))
                            .opacity(t)
                            .occlude()
                            .on_mouse_down_out(move |_, window, cx| {
                                if slot_out.read(cx).open {
                                    close(&slot_out, parent, window, cx);
                                }
                            })
                            .child(menu),
                    ),
                ),
            ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY);
        element.child(layer).into_any_element()
    }
}
