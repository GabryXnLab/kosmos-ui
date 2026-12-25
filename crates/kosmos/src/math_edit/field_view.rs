//! `MathField`: l'elemento del campo formula, con le dimensioni e gli stati di `Field` (riposo, fuoco, errore,
//! disabilitato); la formula è un `canvas` con il `Layout` e `paint`. Lo stato è un `MathFieldState` del chiamante.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::cursor::Cursor;
use super::field::MathFieldState;
use super::paint::{Scene, paint_formula};
use super::scroll::scroll_to_caret;
use super::text_measure::TextMeasure;
use super::tree::cluster_start;
use crate::components::interact::focus_ring;
use crate::components::field_chips::{example_chip, unit_chip};
use crate::components::set_keyboard_target_math;
use crate::components::use_example_visible;
use crate::{Kosmos, Labels, TypeStyled};

type UseExample = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// Margine attorno alla formula per l'alone del cursore.
const GLOW: f32 = 4.;
/// Bordo del campo (`border_1` sopra e sotto).
const BORDER: f32 = 2.;

/// Altezza minima del campo: quella dei controlli, ma mai meno della formula con margine e bordo, così un contenitore
/// che stringe le sue righe non lascia le sagome alte fuori dal campo.
pub(super) fn min_field_height(control_h: Pixels, formula_h: f32) -> Pixels {
    control_h.max(px(formula_h + 2. * GLOW + BORDER))
}

#[derive(IntoElement)]
pub struct MathField {
    state: Entity<MathFieldState>,
    width: Option<Pixels>,
    full_width: bool,
    invalid: bool,
    disabled: bool,
    keyboard: bool,
    unit: Option<SharedString>,
    example: Option<SharedString>,
    on_use_example: Option<UseExample>,
}

impl MathField {
    pub fn new(state: &Entity<MathFieldState>) -> Self {
        Self { state: state.clone(), width: None, full_width: false, invalid: false, disabled: false, keyboard: false, unit: None, example: None, on_use_example: None }
    }

    /// Contenuto non valido: bordo `err`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Non modificabile: opacità ridotta, senza fuoco né cursore.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, w: Pixels) -> Self {
        self.width = Some(w);
        self
    }

    /// Larghezza piena in una colonna (`flex_col`), come `Field::full_width`.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Unità di misura in coda al campo, come `Field::unit`.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Esempio nel testo della sintassi: finché il contenuto è diverso compare «Usa l'esempio», che lo scrive (`set_text`).
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
        self.example = Some(example.into());
        self
    }

    /// Chiamata dopo «Usa l'esempio» (il `set_text` non emette `Changed`): l'app applica il nuovo contenuto.
    pub fn on_use_example(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_use_example = Some(std::rc::Rc::new(f));
        self
    }

    /// Opt-in alla tastiera a schermo (`KeyboardDock`): con il fuoco il campo diventa il bersaglio dei tasti.
    pub fn math_keyboard(mut self, on: bool) -> Self {
        self.keyboard = on;
        self
    }
}

impl MathFieldState {
    /// Mouse: clic (con Maiusc estende), trascinamento e rilascio.
    fn pointer(&mut self, pos: Point<Pixels>, phase: Pointer, extend: bool, cx: &mut Context<Self>) {
        let Some(cached) = self.current() else { return };
        let o = self.origin.get();
        let mut hit = cached.layout.hit(f32::from(pos.x - o.x), f32::from(pos.y - o.y));
        // Il layout può essere quello di prima dell'ultima modifica: la posizione va riportata dentro il documento.
        let Some(row) = self.doc.root.at(&hit.path) else {
            self.drag_from = None;
            return;
        };
        hit.index = cluster_start(&row.0, hit.index.min(row.0.len()));
        match phase {
            Pointer::Down => {
                self.marked = 0;
                let from = if extend && self.doc.cursor.path == hit.path { self.doc.cursor.clone() } else { hit.clone() };
                self.doc.set_cursor(hit.clone());
                self.drag_from = Some(from);
                self.select_to(hit);
            }
            Pointer::Move => {
                if self.drag_from.is_some() {
                    self.select_to(hit);
                }
            }
            Pointer::Up => self.drag_from = None,
        }
        cx.notify();
    }

    /// La selezione esiste solo dentro una riga: oltre la riga di partenza il cursore si ferma sul bordo.
    fn select_to(&mut self, hit: Cursor) {
        let Some(from) = self.drag_from.clone() else { return };
        if from.path == hit.path && from.index != hit.index {
            self.doc.anchor = Some(from);
            self.doc.cursor = hit;
        } else if from.path == hit.path {
            self.doc.anchor = None;
            self.doc.cursor = hit;
        }
    }
}

#[derive(Clone, Copy)]
enum Pointer {
    Down,
    Move,
    Up,
}

impl RenderOnce for MathField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, c) = (*k.palette(), k.theme.shape, k.theme.controls);
        let focus = self.state.read(cx).focus.clone();
        let focused = !self.disabled && focus.contains_focused(window, cx);
        if focused && self.keyboard {
            set_keyboard_target_math(&self.state, window, cx);
        }
        let base = f32::from(k.theme.type_scale.body.size);
        let cached = self.state.read(cx).laid_out(window, base, k.theme.fonts.ui);
        let (fw, fh) = cached.layout.size();
        let (st, origin_cell, scroll_cell) = (self.state.clone(), self.state.read(cx).origin.clone(), self.state.read(cx).scroll.clone());
        let (cursor, sel) = {
            let d = self.state.read(cx).doc();
            (d.cursor().clone(), d.sel_range())
        };
        let placeholder = self.state.read(cx).placeholder_shown().cloned();
        let off = |c: Hsla| if self.disabled { p.disabled_of(c, p.surface) } else { c };
        let mut cp = p;
        (cp.fg, cp.fg2, cp.accent) = (off(p.fg), off(p.fg2), off(p.accent));
        let (ui, disabled) = (k.theme.fonts.ui, self.disabled);
        let canvas_el = canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                let caret_x = cached.layout.caret(&cursor).x + GLOW;
                let off = scroll_to_caret(scroll_cell.get(), caret_x, fw + 2. * GLOW, f32::from(bounds.size.width));
                scroll_cell.set(off);
                let origin = point(bounds.origin.x + px(GLOW - off), bounds.origin.y + px(GLOW));
                origin_cell.set(origin);
                if focused {
                    window.handle_input(&focus, ElementInputHandler::new(bounds, st.clone()), cx);
                }
                let text = TextMeasure::new(window.text_system(), ui);
                let scene = Scene { layout: &cached.layout, row: &cached.row, cursor: &cursor, sel, text: &text, pal: &cp, origin, focused, placeholder: placeholder.as_deref() };
                window.with_content_mask(Some(ContentMask { bounds }), |window| paint_formula(window, cx, &scene));
            },
        )
        .flex_1()
        .min_w_0()
        .h(px(fh + 2. * GLOW));

        let id = self.state.entity_id().as_u64() as usize;
        let (down, moved, up, up_out, keys) = (self.state.clone(), self.state.clone(), self.state.clone(), self.state.clone(), self.state.clone());
        let focus = self.state.read(cx).focus.clone();
        div()
            .id(("campo-formula", id))
            .key_context("campo-formula")
            .flex()
            .items_center()
            .min_h(min_field_height(s.control_h, fh))
            .px(k.theme.space.s3)
            .rounded(c.field_radius.px(&s))
            .bg(off(c.inset_bg.color(&p)))
            .when(focused, |d| d.child(focus_ring(&k, c.field_radius.px(&s), self.invalid)))
            .border_1()
            .border_color(off(if self.invalid { p.err } else if focused { p.accent } else { p.line_strong }))
            .type_style(k.theme.type_scale.body, None)
            .text_color(p.fg)
            .map(|d| match (self.width, self.full_width) {
                (Some(w), _) => d.w(w).flex_none(),
                (None, true) => d.w_full().flex_none(),
                (None, false) => d.flex_1().min_w(s.control_h * 4.),
            })
            .when(!disabled, |d| {
                d.track_focus(&focus)
                    .cursor_text()
                    .on_key_down(move |ev, _, cx| keys.update(cx, |s, cx| s.key_down(ev, cx)))
                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        down.update(cx, |s, cx| {
                            s.focus(window, cx);
                            s.pointer(ev.position, Pointer::Down, ev.modifiers.shift, cx);
                        })
                    })
                    .on_mouse_move(move |ev, _, cx| {
                        if ev.dragging() {
                            moved.update(cx, |s, cx| s.pointer(ev.position, Pointer::Move, false, cx));
                        }
                    })
                    .on_mouse_up(MouseButton::Left, move |ev, _, cx| up.update(cx, |s, cx| s.pointer(ev.position, Pointer::Up, false, cx)))
                    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| up_out.update(cx, |s, _| s.drag_from = None))
            })
            .child(canvas_el)
            .when_some(self.unit, |d, u| d.child(unit_chip(u, &k, &p)))
            .when_some(self.example.filter(|e| !disabled && use_example_visible(&self.state.read(cx).text(), Some(e))), |d, e| {
                let (state, then) = (self.state.clone(), self.on_use_example.clone());
                d.child(example_chip(id, Labels::get(cx).field.use_example.clone(), &k, &p, window, cx, move |w, cx| {
                    state.update(cx, |s, cx| s.set_text(&e, cx));
                    if let Some(f) = &then {
                        f(w, cx);
                    }
                }))
            })
    }
}
