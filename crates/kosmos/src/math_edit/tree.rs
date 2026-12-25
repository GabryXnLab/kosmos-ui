//! Confini sull'albero: grafemi (il documento è fatto di `char`), tetto di annidamento e forme storte in ingresso.

use super::model::{Node, Row, Shape, ShapeKind};

/// Sagome una dentro l'altra, al massimo: layout, uscite, copie e confronti dell'albero sono ricorsivi.
pub(super) const MAX_DEPTH: usize = 64;

/// Segni che si attaccano al carattere di prima (accenti e frecce combinanti, selettori, toni, ZWJ, etichette).
/// Non è UAX #29 per intero: basta a non spezzare in due ciò che si vede come un segno solo.
fn is_extender(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{200d}' | '\u{20d0}'..='\u{20ff}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{fe20}'..='\u{fe2f}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}')
}

fn is_flag(c: char) -> bool {
    matches!(c, '\u{1f1e6}'..='\u{1f1ff}')
}

/// I nodi `i - 1` e `i` fanno un solo grafema.
fn joins(nodes: &[Node], i: usize) -> bool {
    if i == 0 {
        return false;
    }
    let (Some(Node::Char(a)), Some(Node::Char(b))) = (nodes.get(i - 1), nodes.get(i)) else { return false };
    if is_extender(*b) || *a == '\u{200d}' {
        return true;
    }
    // Le bandiere vanno a coppie.
    is_flag(*a) && is_flag(*b) && nodes[..i].iter().rev().take_while(|n| matches!(n, Node::Char(c) if is_flag(*c))).count() % 2 == 1
}

/// Il confine di grafema in `i` o prima.
pub(super) fn cluster_start(nodes: &[Node], mut i: usize) -> usize {
    while joins(nodes, i) {
        i -= 1;
    }
    i
}

/// Il confine di grafema in `i` o dopo.
pub(super) fn cluster_end(nodes: &[Node], mut i: usize) -> usize {
    while joins(nodes, i) {
        i += 1;
    }
    i
}

/// Quante sagome una dentro l'altra ci sono in `nodes` (senza ricorsione).
pub(super) fn depth(nodes: &[Node]) -> usize {
    let mut max = 0;
    let mut stack = vec![(nodes, 0)];
    while let Some((nodes, d)) = stack.pop() {
        for n in nodes {
            if let Node::Shape(sh) = n {
                max = max.max(d + 1);
                stack.extend(sh.slots.iter().map(|s| (s.0.as_slice(), d + 1)));
            }
        }
    }
    max
}

/// I caratteri di una sagoma in ordine di lettura (senza ricorsione).
pub(super) fn chars_of(shape: &Shape) -> Row {
    let mut out = Vec::new();
    let mut stack: Vec<&Node> = shape.slots.iter().rev().flat_map(|s| s.0.iter().rev()).collect();
    while let Some(n) = stack.pop() {
        match n {
            Node::Char(c) => out.push(Node::Char(*c)),
            Node::Shape(sh) => stack.extend(sh.slots.iter().rev().flat_map(|s| s.0.iter().rev())),
        }
    }
    Row(out)
}

/// Come [`chars_of`] ma smontando la sagoma: anche il rilascio di un albero profondo è ricorsivo, così no.
fn into_chars(shape: Shape) -> Vec<Node> {
    let mut out = Vec::new();
    let mut stack = vec![Node::Shape(shape)];
    while let Some(n) = stack.pop() {
        match n {
            Node::Shape(sh) => stack.extend(sh.slots.into_iter().rev().flat_map(|s| s.0.into_iter().rev())),
            c => out.push(c),
        }
    }
    out
}

fn is_control(n: &Node) -> bool {
    matches!(n, Node::Char(c) if c.is_control())
}

/// Le caselle che la sagoma deve avere: quelle che avanzano finiscono in coda all'ultima, senza perdere testo.
fn fit_slots(sh: &mut Shape) {
    let want = match sh.kind {
        // Una griglia non quadrata è lecita: si completa solo l'ultima riga.
        ShapeKind::Grid { cols } => sh.slots.len().div_ceil(cols.max(1)).max(1) * cols.max(1),
        _ => sh.kind.slot_count(),
    };
    if sh.slots.len() > want {
        let extra: Vec<Node> = sh.slots.drain(want..).flat_map(|r| r.0).collect();
        if let Some(last) = sh.slots.last_mut() {
            last.0.extend(extra);
        }
    }
    sh.slots.resize_with(want, Row::default);
}

/// Rimette in forma una riga venuta da fuori, che sta già dentro `level` sagome: via i caratteri di controllo (il
/// disegno del testo non accetta a capo), caselle nel numero giusto, e oltre il tetto le sagome diventano testo.
pub(super) fn sanitize(row: &mut Row, level: usize) {
    row.0.retain(|n| !is_control(n));
    let mut i = 0;
    while i < row.0.len() {
        if !matches!(row.0[i], Node::Shape(_)) {
            i += 1;
        } else if level < MAX_DEPTH {
            if let Node::Shape(sh) = &mut row.0[i] {
                fit_slots(sh);
                for s in &mut sh.slots {
                    sanitize(s, level + 1);
                }
            }
            i += 1;
        } else if let Node::Shape(sh) = row.0.remove(i) {
            let mut chars = into_chars(sh);
            chars.retain(|n| !is_control(n));
            let len = chars.len();
            row.0.splice(i..i, chars);
            i += len;
        }
    }
}
