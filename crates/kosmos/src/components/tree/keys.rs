//! Tastiera: frecce, Home/Fine, Pag su/giù, ←/→ chiudono e aprono, Invio, F2, Canc, Ins, tipo-per-cercare.

use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::nav::{self, Step};
use super::{Modifiers, TreeEvent, TreeView};
use crate::Kosmos;

/// Righe di un salto di Pag su/giù.
const PAGE: usize = 10;
/// Pausa dopo la quale il testo digitato per cercare ricomincia.
const TYPE_RESET: Duration = Duration::from_secs(1);

impl TreeView {
    pub(super) fn key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.rename.is_some() {
            return;
        }
        let m = ev.keystroke.modifiers;
        let row = self.cursor_row();
        let step = |s| nav::step(self.rows.len(), row, s, PAGE);
        let to = match ev.keystroke.key.as_str() {
            "up" => step(Step::Up),
            "down" => step(Step::Down),
            "home" => step(Step::Home),
            "end" => step(Step::End),
            "pageup" => step(Step::PageUp),
            "pagedown" => step(Step::PageDown),
            "left" => return self.left(row, cx),
            "right" => return self.right(row, cx),
            "enter" => {
                if let Some(r) = row {
                    cx.emit(TreeEvent::Open(self.items[self.rows[r].item as usize].id.clone()));
                }
                return;
            }
            "f2" => {
                if let Some(r) = row {
                    self.begin_rename(self.rows[r].item, window, cx);
                }
                return;
            }
            "delete" => {
                if let Some(r) = row {
                    let at = self.row_point(r, cx);
                    cx.emit(TreeEvent::Context { id: self.items[self.rows[r].item as usize].id.clone(), at });
                }
                return;
            }
            "insert" => return self.create_near(row, cx),
            "n" if m.control || m.platform => return self.create_near(row, cx),
            "escape" => {
                self.typed = (String::new(), None);
                return;
            }
            _ => return self.type_ahead(ev, row, cx),
        };
        if let Some(to) = to {
            self.select_row(to, Modifiers { shift: m.shift, ctrl: false }, cx);
            self.scroll_to_row(to);
        }
    }

    fn left(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        let Some(r) = row else { return };
        let cur = self.rows[r];
        if cur.open && cur.branch {
            self.set_open(cur.item, false, cx);
        } else if let Some(p) = nav::parent_row(&self.rows, r) {
            self.select_row(p, Modifiers::default(), cx);
            self.scroll_to_row(p);
        }
    }

    fn right(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        let Some(r) = row else { return };
        let cur = self.rows[r];
        if cur.branch && !cur.open {
            self.set_open(cur.item, true, cx);
        } else if let Some(c) = nav::first_child(&self.rows, r) {
            self.select_row(c, Modifiers::default(), cx);
            self.scroll_to_row(c);
        }
    }

    /// Nuovo elemento: dentro la voce se ha la freccia, altrimenti accanto a lei; senza cursore, in radice.
    fn create_near(&mut self, row: Option<usize>, cx: &mut Context<Self>) {
        let parent = row.and_then(|r| {
            let (row, it) = (self.rows[r], &self.items[self.rows[r].item as usize]);
            if row.branch { Some(it.id.clone()) } else { it.parent.clone() }
        });
        cx.emit(TreeEvent::CreateIn { parent });
    }

    fn type_ahead(&mut self, ev: &KeyDownEvent, row: Option<usize>, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        let Some(ch) = ev.keystroke.key_char.as_deref().filter(|c| !m.control && !m.alt && !m.platform && !c.trim().is_empty()) else { return };
        let now = Instant::now();
        if self.typed.1.is_none_or(|t| now.duration_since(t) > TYPE_RESET) {
            self.typed.0.clear();
        }
        self.typed = (std::mem::take(&mut self.typed.0) + ch, Some(now));
        let items = &self.items;
        if let Some(to) = nav::find_prefix(&self.rows, |i| &items[i as usize].label, row, &self.typed.0) {
            self.select_row(to, Modifiers::default(), cx);
            self.scroll_to_row(to);
        }
    }

    /// Punto di finestra al centro della riga `r` (per il menu aperto da tastiera); se la riga è fuori vista, il bordo.
    fn row_point(&self, r: usize, cx: &App) -> Point<Pixels> {
        let b = self.bounds.get();
        let off = self.scroll.0.borrow().base_handle.offset().y;
        let y = (px(self.line_of_row[r] as f32 * super::view::ROW_H + super::view::ROW_H / 2.) + off).clamp(Pixels::ZERO, b.size.height);
        point(b.origin.x + Kosmos::get(cx).theme.space.s6, b.origin.y + y)
    }
}
