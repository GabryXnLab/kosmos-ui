//! `ReorderList` (P-12): righe di altezza uguale che si riordinano trascinandole (le altre si scostano animate) o con
//! Alt+↑/↓ sulla riga a fuoco. Un solo evento `on_reorder(da, a)` a rilascio o tasto; l'ordine lo cambia l'app.
//! Ogni riga che cambia posto (anche quella lasciata) scivola dalla posizione in cui si vedeva a quella nuova (FLIP),
//! in `Motion::base`; con il movimento ridotto tutto è subito al suo posto.

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::{Control, FocusGroup};
use super::{Tween, mix};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Easing, Elevation, IconName, Kosmos, icon};

actions!(kosmos_reorder, [
    /// Sposta la riga a fuoco di un posto in su.
    MoveUp,
    /// Sposta la riga a fuoco di un posto in giù.
    MoveDown
]);

const KEY_CONTEXT: &str = "kosmos-reorder";

/// Registra Alt+↑ e Alt+↓ nelle liste riordinabili (chiamata da `install`).
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("alt-up", MoveUp, Some(KEY_CONTEXT)), KeyBinding::new("alt-down", MoveDown, Some(KEY_CONTEXT))]);
}

/// Posto d'arrivo della riga trascinata con il bordo superiore a `top` (righe di altezza `h`, `n` righe): quello in cui
/// cade il suo centro.
pub(crate) fn drop_slot(top: f32, h: f32, n: usize) -> usize {
    if n == 0 || h <= 0. {
        return 0;
    }
    (((top + h / 2.) / h).floor().max(0.) as usize).min(n - 1)
}

/// Scostamento (in righe) della riga `i` mentre la riga `from` è trascinata sul posto `to`.
pub(crate) fn shift(i: usize, from: usize, to: usize) -> f32 {
    if from < to && i > from && i <= to {
        -1.
    } else if to < from && i >= to && i < from {
        1.
    } else {
        0.
    }
}

/// Spostamento da tastiera della riga `i` su (`up`) o giù fra `n` righe; `None` al bordo.
pub(crate) fn key_move(i: usize, up: bool, n: usize) -> Option<(usize, usize)> {
    match up {
        true if i > 0 => Some((i, i - 1)),
        false if i + 1 < n => Some((i, i + 1)),
        _ => None,
    }
}

/// Riga di una [`ReorderList`]: chiave stabile (segue la riga quando cambia posto), nome accessibile e contenuto.
pub struct ReorderRow {
    key: SharedString,
    label: SharedString,
    content: AnyElement,
}

impl ReorderRow {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, content: impl IntoElement) -> Self {
        Self { key: key.into(), label: label.into(), content: content.into_any_element() }
    }
}

type OnReorder = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

/// Lista riordinabile. Le righe hanno l'altezza di `Shape::control_h_lg` (o `row_height`); la maniglia è a sinistra,
/// la riga intera si trascina. `on_reorder(da, a)`: la riga `da` va al posto `a` (gli indici sono quelli prima dello
/// spostamento).
///
/// ```ignore
/// ReorderList::new("ordine").rows(voci.iter().map(|v| ReorderRow::new(v.id.clone(), v.nome.clone(), v.nome.clone())))
///     .on_reorder(cx.listener(|this, &(da, a), _, cx| { let v = this.voci.remove(da); this.voci.insert(a, v); cx.notify(); }))
/// ```
#[derive(IntoElement)]
pub struct ReorderList {
    id: ElementId,
    rows: Vec<ReorderRow>,
    row_h: Option<Pixels>,
    on_reorder: Option<OnReorder>,
}

impl ReorderList {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), rows: Vec::new(), row_h: None, on_reorder: None }
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = ReorderRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Altezza di ogni riga (tutte uguali), se diversa da `Shape::control_h_lg`.
    pub fn row_height(mut self, h: Pixels) -> Self {
        self.row_h = Some(h);
        self
    }

    pub fn on_reorder(mut self, f: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static) -> Self {
        self.on_reorder = Some(Rc::new(move |a, b, w, cx| f(&(a, b), w, cx)));
        self
    }
}

/// Trascinamento in corso: riga presa, punto di presa nella riga e bordo superiore attuale (px dal contenitore).
#[derive(Clone, Copy)]
struct Drag {
    from: usize,
    grab: f32,
    top: f32,
}

#[derive(Default)]
struct State {
    drag: Option<Drag>,
    /// Chiave della riga presa: le righe possono cambiare durante il trascinamento.
    held: Option<SharedString>,
    /// Per chiave: posto nell'ultimo fotogramma, posizione vista (in righe) e corsa verso lo scostamento voluto.
    last: HashMap<SharedString, (usize, f32)>,
    tweens: HashMap<SharedString, Tween>,
}

/// Valore trascinato: la lista d'origine (le altre lo ignorano) e la riga.
struct RowDrag {
    list: ElementId,
    from: usize,
    key: SharedString,
}

/// Il fantasma del trascinamento è la riga stessa, disegnata dalla lista: GPUI ne chiede comunque una vista.
struct NoGhost;

impl Render for NoGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl RenderOnce for ReorderList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, m) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.motion);
        let h = self.row_h.unwrap_or(s.control_h_lg);
        let hf = f32::from(h);
        let n = self.rows.len();
        let reduce = cx.reduce_motion();
        let state = window.use_keyed_state(ElementId::NamedChild(self.id.clone().into(), "reorder".into()), cx, |_, _| State::default());
        // Rilasciato fuori dalla lista: GPUI ha chiuso il trascinamento senza `on_drop`, le righe tornano al loro posto.
        if state.read(cx).drag.is_some() && !cx.has_active_drag() {
            state.update(cx, |st, _| st.drag = None);
        }
        // L'indice della riga presa segue le righe di adesso; se non c'è più il trascinamento finisce senza eventi.
        state.update(cx, |st, _| {
            let at = self.rows.iter().position(|r| Some(&r.key) == st.held.as_ref());
            st.drag = st.drag.take().zip(at).map(|(d, from)| Drag { from, ..d });
        });
        let drag = state.read(cx).drag;
        let to = drag.map(|d| drop_slot(d.top, hf, n));
        let mut running = false;
        // Posizione vista di ogni riga, in righe (FLIP: chi ha cambiato posto parte da dove si vedeva).
        let positions: Vec<f32> = state.update(cx, |st, _| {
            let mut out = Vec::with_capacity(n);
            for (i, row) in self.rows.iter().enumerate() {
                let held = drag.filter(|d| d.from == i);
                let target = match (drag, to) {
                    (Some(d), Some(t)) => shift(i, d.from, t),
                    _ => 0.,
                };
                let prev = st.last.get(&row.key).copied();
                let tw = st.tweens.entry(row.key.clone()).or_insert_with(|| Tween::at(target));
                if let Some((_, seen)) = prev.filter(|(slot, _)| *slot != i) {
                    *tw = Tween::at(seen - i as f32);
                }
                let visual = match held {
                    Some(d) => {
                        let at = d.top / hf;
                        *tw = Tween::at(at - i as f32);
                        at
                    }
                    None if reduce => {
                        *tw = Tween::at(target);
                        i as f32 + target
                    }
                    None => {
                        tw.go(target, m.base, Easing::EaseOut);
                        running |= tw.running(m.base);
                        i as f32 + tw.value(m.base, Easing::EaseOut)
                    }
                };
                st.last.insert(row.key.clone(), (i, visual));
                out.push(visual);
            }
            if st.last.len() > n {
                let keys: std::collections::HashSet<_> = self.rows.iter().map(|r| r.key.clone()).collect();
                st.last.retain(|k, _| keys.contains(k));
                st.tweens.retain(|k, _| keys.contains(k));
            }
            out
        });
        if running {
            window.request_animation_frame();
        }

        let list_id = self.id.clone();
        let on_reorder = self.on_reorder.clone();
        let mut group = FocusGroup::new(ElementId::NamedChild(self.id.clone().into(), "group".into())).vertical();
        let mut held_el = None;
        let rows: Vec<AnyElement> = group.within(window, cx, |window, cx| {
            let mut v = Vec::with_capacity(n);
            for (i, row) in self.rows.into_iter().enumerate() {
                let held = drag.is_some_and(|d| d.from == i);
                let rid = ElementId::NamedChild(self.id.clone().into(), row.key.clone());
                let (st_down, list) = (state.clone(), self.id.clone());
                let (up, down) = (on_reorder.clone(), on_reorder.clone());
                let el = Control::new(rid, row.label, Role::ListItem)
                    .roving()
                    .build(s.r_sm, window, cx, |lv, d| {
                        // Meno di una fessura (`s1`) rispetto al passo: due righe arrotondate a contatto lasciavano
                        // intagli agli angoli e un bordo doppio.
                        d.w_full()
                            .h(h - sp.s1)
                            .flex()
                            .items_center()
                            .justify_start()
                            .gap(sp.s2)
                            .px(sp.s2)
                            .rounded(s.r_sm)
                            .border_1()
                            .when(held, |d| d.bg(p.raised).border_color(p.accent).shadow(p.shadow(Elevation::Float, s.card_shadow)))
                            .when(!held, |d| d.bg(mix(p.surface, p.hover, lv.hover)).border_color(p.line))
                            .cursor_grab()
                            .child(icon(IconName::GripVertical).size(s.icon).color(p.fg3))
                            .child(div().flex_1().min_w_0().child(row.content))
                    })
                    .on_action(move |_: &MoveUp, w, cx| {
                        if let (Some(f), Some((a, b))) = (&up, key_move(i, true, n)) {
                            f(a, b, w, cx);
                        }
                    })
                    .on_action(move |_: &MoveDown, w, cx| {
                        if let (Some(f), Some((a, b))) = (&down, key_move(i, false, n)) {
                            f(a, b, w, cx);
                        }
                    })
                    .on_drag(RowDrag { list, from: i, key: row.key.clone() }, move |d, grab, _, cx| {
                        let (from, grab) = (d.from, f32::from(grab.y));
                        st_down.update(cx, |st, _| {
                            st.drag = Some(Drag { from, grab, top: from as f32 * hf });
                            st.held = Some(d.key.clone());
                        });
                        cx.new(|_| NoGhost)
                    });
                let placed = div().absolute().left_0().right_0().top(h * positions[i]).h(h).child(el).into_any_element();
                // La riga presa si disegna per ultima, sopra le altre.
                if held {
                    held_el = Some(placed);
                } else {
                    v.push(placed);
                }
            }
            v
        });
        let (st_move, st_drop) = (state.clone(), state);
        let (list_move, list_drop) = (list_id.clone(), list_id);
        group
            .key_context(KEY_CONTEXT)
            .relative()
            .w_full()
            .h(h * n as f32)
            .probe(move || Probe::new(Role::List))
            .on_drag_move(move |e: &DragMoveEvent<RowDrag>, w: &mut Window, cx: &mut App| {
                let d = e.drag(cx);
                if d.list != list_move {
                    return;
                }
                let top = f32::from(e.event.position.y - e.bounds.top());
                st_move.update(cx, |st, _| {
                    if let Some(dr) = st.drag.as_mut() {
                        dr.top = (top - dr.grab).clamp(0., hf * (n.max(1) - 1) as f32);
                    }
                });
                w.refresh();
            })
            .on_drop(move |d: &RowDrag, w, cx| {
                if d.list != list_drop {
                    return;
                }
                let drag = st_drop.update(cx, |st, _| st.drag.take());
                if let (Some(dr), Some(f)) = (drag, &on_reorder) {
                    let to = drop_slot(dr.top, hf, n);
                    if to != dr.from {
                        f(dr.from, to, w, cx);
                    }
                }
                w.refresh();
            })
            .children(rows)
            .children(held_el)
    }
}

#[cfg(test)]
#[path = "reorder_tests.rs"]
mod tests;
