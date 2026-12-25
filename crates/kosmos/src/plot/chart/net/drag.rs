//! Il gesto in corso sul grafo a rete e come sopravvive a dati nuovi.

use gpui_kit::SharedString;

use super::NetState;

pub(in crate::plot::chart::net) enum Drag {
    None,
    Pan { last: [f32; 2] },
    Node { i: usize, down: [f32; 2], moved: bool, open: bool },
    /// Trascinamento dentro la minimappa: il centro della vista segue il mouse.
    Mini,
}

impl NetState {
    /// Il nodo preso, per id e posizione: una ricostruzione rinumera i nodi.
    pub(super) fn held_node(&self) -> Option<(SharedString, [f32; 2])> {
        match self.drag {
            Drag::Node { i, .. } => Some((self.nodes[i].id.clone(), self.pos[i])),
            _ => None,
        }
    }

    /// Dopo una ricostruzione: vista e minimappa continuano da sé; il nodo preso si ritrova per id e, se già spostato,
    /// resta dov'era in mano. Se non c'è più il gesto finisce.
    pub(super) fn regrab(&mut self, held: Option<(SharedString, [f32; 2])>) {
        let Drag::Node { i, moved, .. } = &mut self.drag else { return };
        let Some((at, p)) = held.and_then(|(id, p)| self.index.get(&id).map(|&at| (at, p))) else {
            self.drag = Drag::None;
            return;
        };
        *i = at;
        if *moved {
            self.layout.pin(at, p);
            self.nodes[at].pinned = true;
            self.pos.copy_from_slice(self.layout.positions());
            self.scene.sync(&self.pos);
        }
    }
}
