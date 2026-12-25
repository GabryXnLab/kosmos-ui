//! Cancellazione (§3): entra nelle sagome, le spacchetta o le toglie se vuote.

use super::cursor::{Motion, step};
use super::edit::Doc;
use super::model::Node;
use super::tree::{cluster_end, cluster_start};

impl Doc {
    pub fn backspace(&mut self) {
        if self.sel_range().is_some() {
            self.checkpoint();
            self.take_selection();
            return;
        }
        let i = self.cursor.index;
        if i > 0 {
            let nodes = self.root.at(&self.cursor.path).map_or(&[][..], |r| r.0.as_slice());
            match nodes.get(i - 1) {
                Some(Node::Shape(sh)) if !sh.is_blank() => self.cursor = step(&self.root, &self.cursor, Motion::Left),
                Some(_) => {
                    let lo = cluster_start(nodes, i - 1);
                    self.remove_range(lo, i);
                }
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
        let nodes = self.root.at(&self.cursor.path).map_or(&[][..], |r| r.0.as_slice());
        if i < nodes.len() {
            match &nodes[i] {
                Node::Shape(sh) if !sh.is_blank() => self.cursor = step(&self.root, &self.cursor, Motion::Right),
                _ => {
                    let hi = cluster_end(nodes, i + 1);
                    self.remove_range(i, hi);
                }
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

    /// Toglie i nodi `lo..hi` della riga del cursore, che resta al loro inizio.
    fn remove_range(&mut self, lo: usize, hi: usize) {
        self.checkpoint();
        if let Some(row) = self.root.at_mut(&self.cursor.path) {
            row.0.drain(lo..hi);
        }
        self.cursor.index = lo;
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
