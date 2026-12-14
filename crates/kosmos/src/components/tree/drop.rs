//! Destinazione di un rilascio sulle righe visibili.

use super::{Row, TreeItemGeom};

/// Dove cade il trascinamento; gli indici sono di voce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drop {
    Before(u32),
    Into(u32),
    After(u32),
}

/// Destinazione per l'ordinata `y` (relativa alla cima della prima riga, righe alte `row_h`).
/// Quarto alto = prima, quarto basso = dopo, metà centrale = dentro se la voce è `droppable`
/// (altrimenti si divide a metà fra prima e dopo). `None` fuori dalle righe o se il bersaglio è una voce
/// trascinata o un suo discendente (rilasciare un nodo in se stesso lo staccherebbe dall'albero).
pub fn drop_target(rows: &[Row], items: &[TreeItemGeom], dragged: &[u32], y: f32, row_h: f32) -> Option<Drop> {
    if y < 0.0 || row_h <= 0.0 {
        return None;
    }
    let at = (y / row_h) as usize;
    let row = rows.get(at)?;
    if on_dragged_branch(rows, at, dragged) {
        return None;
    }
    let f = y / row_h - at as f32;
    let item = row.item;
    Some(if items.get(item as usize).is_some_and(|g| g.droppable) {
        if f < 0.25 {
            Drop::Before(item)
        } else if f >= 0.75 {
            Drop::After(item)
        } else {
            Drop::Into(item)
        }
    } else if f < 0.5 {
        Drop::Before(item)
    } else {
        Drop::After(item)
    })
}

/// La riga o uno dei suoi antenati è fra i trascinati: si risale per profondità decrescente, O(profondità).
fn on_dragged_branch(rows: &[Row], at: usize, dragged: &[u32]) -> bool {
    let mut depth = rows[at].depth;
    if dragged.contains(&rows[at].item) {
        return true;
    }
    for r in rows[..at].iter().rev() {
        if depth == 0 {
            break;
        }
        if r.depth < depth {
            depth = r.depth;
            if dragged.contains(&r.item) {
                return true;
            }
        }
    }
    false
}
