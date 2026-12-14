//! Cancellazione (§3): entra nelle sagome, le spacchetta o le toglie se vuote.

use super::cursor::{Motion, step};
use super::edit::Doc;
use super::model::Node;

impl Doc {
    pub fn backspace(&mut self) {
        if self.sel_range().is_some() {
            self.checkpoint();
            self.take_selection();
            return;
        }
        let i = self.cursor.index;
        if i > 0 {
            match self.root.at(&self.cursor.path).and_then(|r| r.0.get(i - 1)) {
                Some(Node::Shape(sh)) if !sh.is_blank() => self.cursor = step(&self.root, &self.cursor, Motion::Left),
                Some(_) => self.remove_at(i - 1, true),
                None => {}
            }
        } else if let Some(&(_, s)) = self.cursor.path.last() {
            self.checkpoint();
            self.unpack(s, false);
        }
        self.typing_off();
    }

    pub fn delete(&mut self) {
        if self.sel_range().is_some() {
            self.checkpoint();
            self.take_selection();
            return;
        }
        let i = self.cursor.index;
        let len = self.root.at(&self.cursor.path).map_or(0, |r| r.0.len());
        if i < len {
            match self.root.at(&self.cursor.path).and_then(|r| r.0.get(i)) {
                Some(Node::Shape(sh)) if !sh.is_blank() => self.cursor = step(&self.root, &self.cursor, Motion::Right),
                _ => self.remove_at(i, false),
            }
        } else if let Some(&(_, s)) = self.cursor.path.last() {
            self.checkpoint();
            self.unpack(s, true);
        }
        self.typing_off();
    }

    fn typing_off(&mut self) {
        self.typing = false;
    }

    /// Toglie il nodo `at` della riga del cursore; il cursore resta dov'è, o arretra se il nodo lo precedeva.
    fn remove_at(&mut self, at: usize, before_cursor: bool) {
        self.checkpoint();
        if let Some(row) = self.root.at_mut(&self.cursor.path) {
            row.0.remove(at);
        }
        if before_cursor {
            self.cursor.index -= 1;
        }
    }

    /// Spacchetta la sagoma che contiene il cursore: le caselle si riversano nella riga, in ordine. Il cursore sta
    /// all'inizio (`at_end` falso) o alla fine della casella `slot`; una sagoma vuota sparisce.
    fn unpack(&mut self, slot: usize, at_end: bool) {
        let Some((n, _)) = self.cursor.path.pop() else { return };
        let Some(row) = self.root.at_mut(&self.cursor.path) else { return };
        if !matches!(row.0.get(n), Some(Node::Shape(_))) {
            return;
        }
        let Node::Shape(sh) = row.0.remove(n) else { return };
        let (mut at, mut cursor) = (n, n);
        for (k, s) in sh.slots.into_iter().enumerate() {
            if k == slot && !at_end {
                cursor = at;
            }
            let len = s.0.len();
            row.0.splice(at..at, s.0);
            at += len;
            if k == slot && at_end {
                cursor = at;
            }
        }
        self.cursor.index = cursor;
    }
}
