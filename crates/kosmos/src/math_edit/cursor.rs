//! Cursore e movimento: funzioni pure su (radice, cursore), nell'ordine di lettura delle caselle.

use super::model::{Node, Row, Shape, ShapeKind};
use super::tree::{cluster_end, cluster_start};

/// Posizione: percorso di (indice del nodo, indice della casella) dalla radice, poi indice nella riga di arrivo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cursor {
    pub path: Vec<(usize, usize)>,
    pub index: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    NextSlot,
    PrevSlot,
}

fn len_at(root: &Row, path: &[(usize, usize)]) -> usize {
    root.at(path).map_or(0, |r| r.0.len())
}

fn shape_in<'a>(root: &'a Row, parent: &[(usize, usize)], n: usize) -> Option<&'a Shape> {
    match root.at(parent)?.0.get(n)? {
        Node::Shape(sh) => Some(sh),
        Node::Char(_) => None,
    }
}

fn with(c: &Cursor, step: (usize, usize), index: usize) -> Cursor {
    let mut path = c.path.clone();
    path.push(step);
    Cursor { path, index }
}

pub(super) fn step(root: &Row, c: &Cursor, m: Motion) -> Cursor {
    let Some(row) = root.at(&c.path) else { return c.clone() };
    let c = &Cursor { path: c.path.clone(), index: c.index.min(row.0.len()) };
    match m {
        Motion::Left => left(root, c, row),
        Motion::Right => right(root, c, row),
        Motion::Up => vertical(root, c, true),
        Motion::Down => vertical(root, c, false),
        Motion::Home => Cursor { path: c.path.clone(), index: 0 },
        Motion::End => Cursor { path: c.path.clone(), index: row.0.len() },
        Motion::NextSlot => slot_jump(root, c, row, true),
        Motion::PrevSlot => slot_jump(root, c, row, false),
    }
}

fn left(root: &Row, c: &Cursor, row: &Row) -> Cursor {
    if c.index > 0 {
        if let Node::Shape(sh) = &row.0[c.index - 1]
            && !sh.slots.is_empty()
        {
            let last = sh.slots.len() - 1;
            return with(c, (c.index - 1, last), sh.slots[last].0.len());
        }
        return Cursor { path: c.path.clone(), index: cluster_start(&row.0, c.index - 1) };
    }
    let Some((&(n, s), parent)) = c.path.split_last() else { return c.clone() };
    if s > 0 {
        let mut path = c.path.clone();
        path.last_mut().unwrap_or(&mut (0, 0)).1 = s - 1;
        let index = len_at(root, &path);
        Cursor { path, index }
    } else {
        Cursor { path: parent.to_vec(), index: n }
    }
}

fn right(root: &Row, c: &Cursor, row: &Row) -> Cursor {
    if c.index < row.0.len() {
        if let Node::Shape(sh) = &row.0[c.index]
            && !sh.slots.is_empty()
        {
            return with(c, (c.index, 0), 0);
        }
        return Cursor { path: c.path.clone(), index: cluster_end(&row.0, c.index + 1) };
    }
    let Some((&(n, s), parent)) = c.path.split_last() else { return c.clone() };
    let slots = shape_in(root, parent, n).map_or(0, |sh| sh.slots.len());
    if s + 1 < slots {
        let mut path = c.path.clone();
        path.last_mut().unwrap_or(&mut (0, 0)).1 = s + 1;
        Cursor { path, index: 0 }
    } else {
        Cursor { path: parent.to_vec(), index: n + 1 }
    }
}

enum Vert {
    Slot(usize),
    Exit,
    None,
}

fn vert_target(kind: &ShapeKind, s: usize, slots: usize, up: bool) -> Vert {
    let slot_if = |cond: bool, t: usize| if cond { Vert::Slot(t) } else { Vert::None };
    match kind {
        ShapeKind::Frac | ShapeKind::Root { indexed: true } => if up { slot_if(s == 1, 0) } else { slot_if(s == 0, 1) },
        ShapeKind::Under { .. } => if up { slot_if(s == 0, 1) } else { slot_if(s == 1, 0) },
        ShapeKind::Sup => if up { Vert::None } else { Vert::Exit },
        ShapeKind::Sub => if up { Vert::Exit } else { Vert::None },
        // I limiti stanno sopra e sotto il corpo; la variabile non ha un verso verticale.
        ShapeKind::Big { .. } => {
            if up { slot_if(s == 0 || s == 2, 1) } else { slot_if(s == 1 || s == 2, 0) }
        }
        ShapeKind::Grid { cols } => {
            let cols = (*cols).max(1);
            let rows = slots.div_ceil(cols);
            if up { slot_if(s >= cols, s.wrapping_sub(cols)) } else { slot_if(s / cols + 1 < rows && s + cols < slots, s + cols) }
        }
        ShapeKind::Root { .. } | ShapeKind::Fence { .. } => Vert::None,
    }
}

fn vertical(root: &Row, c: &Cursor, up: bool) -> Cursor {
    let mut path = c.path.clone();
    let mut index = c.index;
    while let Some((n, s)) = path.pop() {
        let Some(sh) = shape_in(root, &path, n) else { break };
        match vert_target(&sh.kind, s, sh.slots.len(), up) {
            Vert::Slot(t) => {
                path.push((n, t));
                let index = root.at(&path).map_or(0, |r| cluster_start(&r.0, index.min(r.0.len())));
                return Cursor { path, index };
            }
            Vert::Exit => return Cursor { path, index: n + 1 },
            Vert::None => index = n,
        }
    }
    c.clone()
}

fn slot_jump(root: &Row, c: &Cursor, row: &Row, forward: bool) -> Cursor {
    if let Some((&(n, s), parent)) = c.path.split_last() {
        let slots = shape_in(root, parent, n).map_or(0, |sh| sh.slots.len());
        let mut path = c.path.clone();
        return if forward && s + 1 < slots {
            path.last_mut().unwrap_or(&mut (0, 0)).1 = s + 1;
            Cursor { path, index: 0 }
        } else if !forward && s > 0 {
            path.last_mut().unwrap_or(&mut (0, 0)).1 = s - 1;
            let index = len_at(root, &path);
            Cursor { path, index }
        } else {
            Cursor { path: parent.to_vec(), index: if forward { n + 1 } else { n } }
        };
    }
    // Riga radice: entra nella prossima (o precedente) sagoma con caselle.
    let has_slots = |n: &Node| matches!(n, Node::Shape(sh) if !sh.slots.is_empty());
    if forward {
        if let Some(j) = (c.index..row.0.len()).find(|&j| has_slots(&row.0[j])) {
            return with(c, (j, 0), 0);
        }
    } else if let Some(j) = (0..c.index).rev().find(|&j| has_slots(&row.0[j]))
        && let Node::Shape(sh) = &row.0[j]
    {
        let last = sh.slots.len() - 1;
        return with(c, (j, last), sh.slots[last].0.len());
    }
    c.clone()
}

/// Porta ancora e testa nella riga che contiene entrambi: se sono in caselle diverse la selezione si allarga alla
/// sagoma intera (§3). Restituisce (ancora, testa) con lo stesso percorso.
pub(super) fn normalize(anchor: &Cursor, head: &Cursor) -> (Cursor, Cursor) {
    let k = anchor.path.iter().zip(&head.path).take_while(|(a, b)| a == b).count();
    if anchor.path.len() == k && head.path.len() == k {
        return (anchor.clone(), head.clone());
    }
    let span = |c: &Cursor| match c.path.get(k) {
        Some(&(n, _)) => (n, n + 1),
        None => (c.index, c.index),
    };
    let ((a_lo, a_hi), (h_lo, h_hi)) = (span(anchor), span(head));
    let anchor_first = match (anchor.path.get(k), head.path.get(k)) {
        // Chi sta nella riga comune viene dopo solo se ha superato la sagoma in cui sta l'altro.
        (Some(&(n, _)), None) => head.index > n,
        (None, Some(&(n, _))) => anchor.index <= n,
        (a, h) => a <= h,
    };
    let (a, h) = if anchor_first { (a_lo, h_hi) } else { (a_hi, h_lo) };
    let path = anchor.path[..k].to_vec();
    (Cursor { path: path.clone(), index: a }, Cursor { path, index: h })
}
