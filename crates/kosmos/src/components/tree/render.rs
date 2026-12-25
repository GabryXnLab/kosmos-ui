//! Resa di `TreeView`: elenco virtualizzato (solo le righe visibili), righe di 28 px con guide di rientro, segno a
//! destra, intestazioni di sezione, rinomina in linea e indicatore di rilascio.

use gpui_kit::component::input::Input;
use gpui_kit::component::{Sizable, Size};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::dnd::{DragGhost, TreeDrag};
use super::view::ROW_H;
use super::unfold::{Placed, Slot};
use super::{Drop, Line, Modifiers, Row, TreeEvent, TreeView};
use crate::components::hover_level;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::{IconName, Kosmos, TypeStyled, icon, mix, tooltip};

fn mods(m: Modifiers) -> bool {
    m.shift || m.ctrl
}

fn modifiers(m: gpui_kit::Modifiers) -> Modifiers {
    Modifiers { shift: m.shift, ctrl: m.control || m.platform }
}

impl Render for TreeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        // Corsa dell'espansione (P-12): `t` è l'apertura curva; finita, l'elenco torna quello dello stato.
        let m = k.theme.motion;
        let t = match &self.unfold {
            Some(u) if u.since.elapsed() < m.base => {
                window.request_animation_frame();
                let e = crate::eased(u.since.elapsed(), m.base, crate::Easing::EaseInOut);
                if u.open { e } else { 1. - e }
            }
            _ => {
                self.unfold = None;
                1.
            }
        };
        let count = self.unfold.as_ref().map_or(self.lines.len(), |u| u.len(self.lines.len()));
        let sp = k.theme.space;
        let p = *k.palette();
        let focus = self.focus_handle(cx);
        let this = cx.entity();
        let bounds = self.bounds.clone();
        let list = uniform_list(SharedString::from(format!("{}-list", self.id)), count, move |range, window, cx| {
            let dragging = cx.has_active_drag();
            range
                .map(|l| {
                    let placed = this.read(cx).unfold.as_ref().map(|u| u.place(l, t));
                    let (l, ghost) = match placed.map(|p| p.slot) {
                        Some(Slot::Ghost(g)) => (l, this.read(cx).unfold.as_ref().and_then(|u| u.ghosts.get(g).copied())),
                        Some(Slot::Line(src)) => (src, None),
                        None => (l, None),
                    };
                    let el = if let Some(r) = ghost {
                        let hv = hover_level(&ElementId::from(("tv-row", l)), window, cx);
                        this.read(cx).row_line(l, r, false, &this, &k, hv)
                    } else {
                        let Some(&line) = this.read(cx).lines.get(l) else { return div().into_any_element() };
                        match line {
                        Line::Section(s) => {
                            let sec = this.read(cx).sections[s as usize].clone();
                            let closed = this.read(cx).closed_sections.contains(&sec.id);
                            section_line(l, sec.id, (sec.label.to_uppercase(), sec.count, sec.tone, closed), &this, &k, window, cx)
                        }
                        Line::Row(r) => {
                            let row = this.read(cx).rows[r as usize];
                            let hv = hover_level(&ElementId::from(("tv-row", l)), window, cx);
                            this.read(cx).row_line(l, row, dragging, &this, &k, hv)
                        }
                        }
                    };
                    match placed {
                        Some(pl) if pl.shown < 1. || pl.dy_rows != 0. => placed_row(el, pl),
                        _ => el,
                    }
                })
                .collect::<Vec<_>>()
        })
        .track_scroll(&self.scroll)
        .size_full();
        let me = cx.entity_id();
        div()
            .id(self.id.clone())
            .key_context("kosmos-tree")
            .track_focus(&focus)
            .capture_any_mouse_down(cx.listener(move |this, _, window, cx| {
                if this.rename.is_none() {
                    let f = this.focus_handle(cx);
                    window.focus(&f, cx);
                }
            }))
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "escape" && this.rename.is_some() {
                    this.cancel_rename(window, cx);
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.key_down(ev, window, cx)))
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .p(sp.s1_5)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .on_drag_move(cx.listener(move |this, e: &DragMoveEvent<TreeDrag>, _, cx| {
                        let d = e.drag(cx);
                        if d.view == me {
                            let from = d.item.clone();
                            this.drag_over(&from, e.event.position, e.bounds, cx);
                        }
                    }))
                    .on_drop(cx.listener(move |this, d: &TreeDrag, _, cx| {
                        if d.view == me {
                            this.drop_now(&d.item, cx);
                        }
                    }))
                    .child(canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {}).absolute().size_full())
                    .child(crate::inspect::scroll_area(list, self.id.clone(), crate::inspect::ScrollAxis::Y, crate::inspect::Extent::Handle(self.scroll.0.borrow().base_handle.clone()))),
            )
            .bg(p.bg)
    }
}

/// Riga durante l'espansione: spostata di `dy_rows` righe e scoperta dall'alto per `shown` (il resto è tagliato).
fn placed_row(el: AnyElement, pl: Placed) -> AnyElement {
    div()
        .relative()
        .top(px(ROW_H * pl.dy_rows))
        .h(px(ROW_H))
        .child(div().h(px(ROW_H * pl.shown)).overflow_hidden().opacity(pl.shown).child(el))
        .into_any_element()
}

/// Intestazione di sezione: un controllo del nucleo (clic e tastiera) che apre o chiude la sezione.
#[allow(clippy::too_many_arguments)]
fn section_line(l: usize, id: SharedString, (label, count, tone, closed): (String, Option<SharedString>, Option<crate::Tone>, bool), this: &Entity<TreeView>, k: &Kosmos, window: &mut Window, cx: &mut App) -> AnyElement {
    let (p, ty) = (*k.palette(), k.theme.type_scale);
    let sp = k.theme.space;
    let this = this.clone();
    let tone = tone.map_or(p.fg3, |t| t.color(&p));
    let on_click: crate::components::OnClick = Box::new(move |_, _, cx| {
        this.update(cx, |t, cx| {
            if let Some(s) = t.sections.iter().position(|s| s.id == id) {
                t.toggle_section(s as u32, cx);
            }
        })
    });
    let font = k.theme.fonts.mono;
    Control::new(("tv-sec", l).into(), label.clone().into(), Role::Button)
        .activate(Some(on_click))
        .build(k.theme.shape.r_xs, window, cx, move |lv, d| {
            d.h(px(ROW_H))
                .flex()
                .items_center()
                .justify_start()
                .gap(sp.s2)
                .pl(sp.s1_5)
                .pr(sp.s2)
                .type_style(ty.eyebrow, None)
                .text_color(mix(p.fg2, p.fg, lv.hover))
                .child(icon(if closed { IconName::ChevronRight } else { IconName::ChevronDown }).size(k.theme.shape.icon_xs).color(p.fg3))
                .child(div().size(sp.s2).flex_none().rounded_full().bg(tone))
                .child(div().flex_1().min_w_0().truncate().child(crate::inspect::text(label)))
                .children(count.map(|c| div().type_style(ty.small, None).font_family(font).text_color(p.fg3).child(c)))
        })
        .into_any_element()
}

impl TreeView {
    /// Riga `r` disegnata alla linea `l`. I gesti cercano la voce per id: i dati possono cambiare prima del ridisegno.
    #[allow(clippy::too_many_arguments)]
    fn row_line(&self, l: usize, r: Row, dragging: bool, this: &Entity<Self>, k: &Kosmos, (hover, on_hover): (f32, impl Fn(&bool, &mut Window, &mut App) + 'static)) -> AnyElement {
        let (p, s, ty) = (*k.palette(), k.theme.shape, k.theme.type_scale);
        let sp = k.theme.space;
        let it = &self.items[r.item as usize];
        let selected = self.sel.contains(r.item);
        let levels = usize::from(r.depth) + usize::from(!self.sections.is_empty());
        let drop = if dragging { self.drop } else { None };
        let (before, after, into) = (drop == Some(Drop::Before(r.item)), drop == Some(Drop::After(r.item)), drop == Some(Drop::Into(r.item)));
        let renaming = self.rename.as_ref().filter(|x| x.item == r.item);
        let item = r.item;
        let id = it.id.clone();

        let chevron = if r.branch {
            let (t, id) = (this.clone(), id.clone());
            div()
                .id(("tv-chv", l))
                .size(s.icon_xs)
                .flex_none()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    cx.stop_propagation();
                    t.update(cx, |t, cx| {
                        if let Some(item) = t.item_at(item, &id) {
                            t.set_open(item, !r.open, cx);
                        }
                    });
                })
                .child(icon(if r.open { IconName::ChevronDown } else { IconName::ChevronRight }).size(s.icon_xs).color(p.fg3))
        } else {
            div().id(("tv-chv", l)).size(s.icon_xs).flex_none()
        };
        let label = match renaming {
            Some(x) => div()
                .flex_1()
                .min_w_0()
                .h(s.control_h_xs)
                .overflow_hidden()
                .rounded(s.r_xs)
                .bg(p.raised)
                .border_1()
                .border_color(p.accent)
                .child(Input::new(&x.input).appearance(false).with_size(Size::Small))
                .into_any_element(),
            None => div()
                .id(("tv-lb", l))
                .flex_1()
                .min_w_0()
                .truncate()
                .child(crate::inspect::text(it.label.clone()))
                .tooltip(tooltip(it.hint.clone().unwrap_or_else(|| it.label.clone()), None))
                .into_any_element(),
        };
        let (t_ctx, t_down, t_click, t_ghost) = (this.clone(), this.clone(), this.clone(), this.clone());
        let (id_down, id_ctx, id_click) = (id.clone(), id.clone(), id.clone());
        let view = this.entity_id();
        div()
            .id(("tv-row", l))
            .relative()
            .h(px(ROW_H))
            .flex()
            .items_center()
            .gap(sp.s1_5)
            .pl(sp.s1_5 + sp.s3_5 * levels as f32)
            .pr(sp.s2)
            .rounded(s.r_xs)
            .type_style(ty.small, None)
            .text_color(if selected { p.fg } else { p.fg2 })
            .when(selected, |d| d.bg(p.soft(p.accent)).font_weight(FontWeight::MEDIUM))
            .when(!selected, |d| d.bg(p.hover.opacity(hover)).text_color(mix(p.fg2, p.fg, hover)).on_hover(on_hover))
            .when(into, |d| d.bg(p.soft(p.accent)).border_1().border_color(p.accent))
            .children((0..levels).map(|g| {
                let half = r.last && g + 1 == levels;
                div().absolute().left(sp.s3 + sp.s3_5 * g as f32).top_0().w(s.hairline).when(half, |d| d.h(px(ROW_H / 2.))).when(!half, |d| d.bottom_0()).bg(p.line)
            }))
            .when(selected, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(s.bar).bg(p.accent)))
            .when(before, |d| d.child(div().absolute().left_0().right_0().top(-s.hairline).h(s.stroke).bg(p.accent)))
            .when(after, |d| d.child(div().absolute().left_0().right_0().bottom(-s.hairline).h(s.stroke).bg(p.accent)))
            .child(chevron)
            .children(it.icon.clone().map(|i| icon(i).color(it.tone.map_or(p.fg3, |t| t.color(&p)))))
            .child(label)
            .children(it.badge.clone().map(|b| div().flex_none().font_family(k.theme.fonts.mono).text_color(p.fg3).child(b)))
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                let m = modifiers(e.modifiers);
                t_down.update(cx, |t, cx| {
                    t.cancel_rename_silent();
                    let Some(item) = t.item_at(item, &id_down) else { return };
                    // Una riga già selezionata non cambia selezione alla pressione: potrebbe essere l'inizio di un trascinamento.
                    if mods(m) || !t.sel.contains(item) {
                        t.select_item(item, m, cx);
                    }
                });
            })
            .on_mouse_down(MouseButton::Right, move |e, _, cx| {
                let at = e.position;
                t_ctx.update(cx, |t, cx| {
                    let Some(item) = t.item_at(item, &id_ctx) else { return };
                    if !t.sel.contains(item) {
                        t.select_item(item, Modifiers::default(), cx);
                    }
                    cx.emit(TreeEvent::Context { id: id_ctx.clone(), at });
                });
            })
            .on_click(move |e, _, cx| {
                let m = modifiers(e.modifiers());
                if mods(m) {
                    return;
                }
                t_click.update(cx, |t, cx| {
                    let Some(item) = t.item_at(item, &id_click) else { return };
                    if e.click_count() >= 2 {
                        cx.emit(TreeEvent::Open(id_click.clone()));
                    } else {
                        t.select_item(item, m, cx);
                    }
                });
            })
            .when(it.draggable, |d| {
                d.on_drag(TreeDrag { view, item: it.id.clone() }, move |_, _, _, cx| {
                    let t = t_ghost.read(cx);
                    let item = t.item_at(item, &id);
                    let n = item.map_or(0, |i| t.drag_items(i).len());
                    let label = item.map(|i| t.items[i as usize].label.clone()).unwrap_or_default();
                    cx.new(|_| DragGhost { label, more: n.saturating_sub(1) })
                })
            })
            .into_any_element()
    }
}
