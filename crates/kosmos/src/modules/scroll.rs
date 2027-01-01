//! Contenitori che scorrono (CONTRATTI §C2, A-02b): [`Scroll`] (colonna che scorre in verticale) e [`Reel`] (nastro
//! che scorre in orizzontale). L'id è obbligatorio: lo stato dello scorrimento ne dipende. Per scrollbar e velo di
//! bordo c'è [`ScrollArea`](crate::ScrollArea); queste sono il `div` che scorre e basta.
//!
//! [`Scroll`] gestisce sia lo scorrimento nativo di GPUI (`ScrollEvent` da rotella o tocco) sia il trascinamento
//! verticale col puntatore (`MouseDown`/`MouseMove`/`MouseUp`) oltre la soglia di 8 px, rispettando i clic brevi e i
//! gesti orizzontali dei figli (`TouchSlider`, `SwipeRow`, `PageView`, `Reel`). Il trascinamento, e il campo a fuoco
//! riportato in vista quando l'area si accorcia, valgono solo nei temi da dito (`Theme::touch`).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::lay::{Kind, Lay, flex_methods, primitive};

/// Soglia oltre cui un trascinamento verticale avvia lo scorrimento (stessa soglia usata dal tocco di GPUI).
const SLOP: f64 = 8.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum DragPhase {
    #[default]
    None,
    /// Pressione iniziata nell'area: `far` diventa vero al primo passo oltre `SLOP`, lasciando precedenza ai figli trascinabili.
    Pending { start: Point<Pixels>, far: bool },
    Dragging { start: Point<Pixels>, start_offset_y: f32 },
}

#[derive(Default)]
pub(crate) struct ScrollDragState {
    phase: DragPhase,
    /// Altezza dell'area al fotogramma precedente.
    height: Pixels,
}

/// Il campo di testo a fuoco e dove stava all'ultimo disegno: lo scrive il campo, lo legge lo `Scroll` che si accorcia.
pub(crate) struct FocusedField(pub(crate) FocusHandle, pub(crate) Bounds<Pixels>);

impl Global for FocusedField {}

/// Quanto scorrere perché il campo resti intero quando l'area `now` si è accorciata da `before` (tastiera a schermo):
/// zero se il campo non stava nell'area di prima o ci sta ancora.
fn reveal_shift(now: Bounds<Pixels>, before: Pixels, field: Bounds<Pixels>, margin: Pixels) -> Pixels {
    let inside = field.center().x >= now.left() && field.center().x < now.right() && field.top() >= now.top() && field.top() < now.top() + before;
    if !inside || now.size.height >= before {
        return Pixels::ZERO;
    }
    (field.bottom() + margin - now.bottom()).max(Pixels::ZERO).min(field.top() - now.top())
}

/// Stato per fotogramma del trascinamento verticale su [`Scroll`].
pub(crate) struct ScrollDrag {
    handle: ScrollHandle,
    state: Entity<ScrollDragState>,
    hitbox: Option<Hitbox>,
}

/// Adattatore interno per chiamare il metodo di default `StatefulInteractiveElement::track_scroll` su un `Div`
/// che possiede già un `element_id`.
struct HandleSlot(Div);

impl InteractiveElement for HandleSlot {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.0.interactivity()
    }
}

impl StatefulInteractiveElement for HandleSlot {}

fn attach_handle(div: Div, handle: &ScrollHandle) -> Div {
    HandleSlot(div).track_scroll(handle).0
}

pub(crate) fn prepare_drag(lay: &mut Lay, window: &mut Window, cx: &mut App) {
    // Solo nei temi da dito: con mouse e tastiera premere e spostare non scorre la pagina (serve a selezionare).
    if !crate::Kosmos::get(cx).theme.controls.for_finger() {
        return;
    }
    let Some(elem_id) = Element::id(&lay.div) else { return };
    let handle = match &lay.scroll_handle {
        Some(h) => h.clone(),
        None => {
            let key = ElementId::NamedChild(elem_id.clone().into(), "scroll-handle".into());
            let h = window.use_keyed_state(key, cx, |_, _| ScrollHandle::new()).read(cx).clone();
            let d = std::mem::replace(&mut lay.div, div());
            lay.div = attach_handle(d, &h);
            lay.scroll_handle = Some(h.clone());
            h
        }
    };
    let drag_key = ElementId::NamedChild(elem_id.into(), "scroll-drag".into());
    let state = window.use_keyed_state(drag_key, cx, |_, _| ScrollDragState::default());
    lay.scroll_drag = Some(ScrollDrag { handle, state, hitbox: None });
}

impl ScrollDrag {
    /// Prima del disegno del contenuto: porta in vista il campo a fuoco se l'area si è appena accorciata.
    pub(crate) fn reveal(&self, bounds: Bounds<Pixels>, window: &Window, cx: &mut App) {
        let before = self.state.update(cx, |s, _| std::mem::replace(&mut s.height, bounds.size.height));
        let Some(field) = cx.try_global::<FocusedField>().filter(|f| f.0.is_focused(window)) else { return };
        // Sotto il campo resta il posto dell'anello di focus.
        let shift = reveal_shift(bounds, before, field.1, crate::Kosmos::get(cx).theme.space.s2);
        if shift > Pixels::ZERO {
            let offset = self.handle.offset();
            self.handle.set_offset(point(offset.x, offset.y - shift));
        }
    }

    pub(crate) fn prepaint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        // Mentre si trascina, uno scudo blocca hover e clic accidentali sui figli al rilascio.
        let shield = matches!(self.state.read(cx).phase, DragPhase::Dragging { .. });
        self.hitbox = Some(window.insert_hitbox(bounds, if shield { HitboxBehavior::BlockMouse } else { HitboxBehavior::Normal }));
    }

    pub(crate) fn paint(&self, window: &mut Window) {
        let Some(hitbox) = self.hitbox.clone() else { return };
        let current_view = window.current_view();

        let (state, h) = (self.state.clone(), hitbox.clone());
        // tocco: avvia l'osservazione del trascinamento verticale senza fermare la propagazione ai figli
        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && e.button == MouseButton::Left && h.is_hovered(window) {
                state.update(cx, |s, _| s.phase = DragPhase::Pending { start: e.position, far: false });
            }
        });

        let (state, handle) = (self.state.clone(), self.handle.clone());
        // tocco: in bolla i contenitori e i controlli figli (slider, righe scorrevoli, Scroll annidati) decidono prima
        window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            let current = state.read(cx).phase;
            match current {
                DragPhase::Pending { .. } if !e.dragging() => {
                    state.update(cx, |s, _| s.phase = DragPhase::None);
                }
                DragPhase::Pending { start, far } => {
                    let moved = e.position - start;
                    if moved.magnitude() <= SLOP {
                        return;
                    }
                    if !far {
                        state.update(cx, |s, _| s.phase = DragPhase::Pending { start, far: true });
                    } else if !cx.has_active_drag() && moved.y.abs() > moved.x.abs() {
                        let max_y = f32::from(handle.max_offset().y).max(0.);
                        let offset = handle.offset();
                        let cur_y = f32::from(offset.y);
                        let dy = f32::from(moved.y);
                        let can_scroll = max_y > 0. && ((dy > 0. && cur_y < 0.) || (dy < 0. && cur_y > -max_y));
                        if can_scroll {
                            let next_y = (cur_y + dy).clamp(-max_y, 0.);
                            state.update(cx, |s, _| s.phase = DragPhase::Dragging { start, start_offset_y: cur_y });
                            handle.set_offset(point(offset.x, px(next_y)));
                            cx.notify(current_view);
                            cx.stop_propagation();
                        } else {
                            state.update(cx, |s, _| s.phase = DragPhase::None);
                        }
                    } else {
                        state.update(cx, |s, _| s.phase = DragPhase::None);
                    }
                }
                DragPhase::Dragging { .. } if !e.dragging() => {
                    state.update(cx, |s, cx| {
                        s.phase = DragPhase::None;
                        cx.notify();
                    });
                }
                DragPhase::Dragging { start, start_offset_y } => {
                    let max_y = f32::from(handle.max_offset().y).max(0.);
                    let offset = handle.offset();
                    let next_y = (start_offset_y + f32::from(e.position.y - start.y)).clamp(-max_y, 0.);
                    handle.set_offset(point(offset.x, px(next_y)));
                    cx.notify(current_view);
                    cx.stop_propagation();
                }
                DragPhase::None => {}
            }
        });

        let state = self.state.clone();
        // tocco: chiude il trascinamento anche se un figlio ferma la bolla di MouseUp
        window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || e.button != MouseButton::Left {
                return;
            }
            let prev = state.read(cx).phase;
            if prev != DragPhase::None {
                let was_dragging = matches!(prev, DragPhase::Dragging { .. });
                state.update(cx, |s, cx| {
                    s.phase = DragPhase::None;
                    if was_dragging {
                        cx.notify();
                    }
                });
            }
        });
    }
}

fn scrolling(kind: Kind, id: ElementId, y: bool) -> Lay {
    let mut l = Lay::new(kind);
    let i = l.div.interactivity();
    i.element_id = Some(id);
    if y {
        i.base_style.overflow.y = Some(Overflow::Scroll);
    } else {
        i.base_style.overflow.x = Some(Overflow::Scroll);
    }
    l
}

/// Colonna che scorre. Verticale (`flex flex_col id overflow_y_scroll`): dentro una colonna di altezza data va con
/// `.grow().no_min_h()`; da sola si ferma a `.max_h(..)`.
pub struct Scroll(Lay);

impl Scroll {
    #[track_caller]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(scrolling(Kind::Scroll, id.into(), true))
    }

}

/// Nastro che scorre. Orizzontale (`flex flex_row id overflow_x_scroll`).
pub struct Reel(Lay);

impl Reel {
    #[track_caller]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self(scrolling(Kind::Reel, id.into(), false))
    }

}

// `track_scroll(&ScrollHandle)`: lo stato dello scorrimento in mano all'app, per scorrere da codice o leggerne l'offset.
impl StatefulInteractiveElement for Scroll {
    fn track_scroll(mut self, scroll_handle: &ScrollHandle) -> Self {
        self.0.scroll_handle = Some(scroll_handle.clone());
        let d = std::mem::replace(&mut self.0.div, div());
        self.0.div = attach_handle(d, scroll_handle);
        self
    }
}
impl StatefulInteractiveElement for Reel {}

primitive!(Scroll);
primitive!(Reel);
flex_methods!(Scroll);
flex_methods!(Reel);
