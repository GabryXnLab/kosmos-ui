//! Il documento: riga radice, cursore, selezione e pila annulla/ripeti, con le regole di digitazione del §3.

use gpui_kit::*;

use super::cursor::{Cursor, Motion, normalize, step};
use super::model::{Node, Row, Shape, ShapeKind};
use super::tree::{MAX_DEPTH, cluster_start, depth, sanitize};

const UNDO_LIMIT: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Insert {
    Text(SharedString),
    Shape { kind: ShapeKind, wrap: Wrap },
}

/// Cosa finisce nella prima casella: niente, la selezione, o il termine a sinistra del cursore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    None,
    Selection,
    LeftTerm,
}

/// Parola che, appena digitata per intero, diventa un inserimento (`sqrt` → radice, `pi` → π, `sum` → Σ).
#[derive(Clone, Debug)]
pub struct AutoCommand {
    pub word: &'static str,
    pub insert: Insert,
}

/// La semantica, data dall'app.
pub trait MathSyntax {
    fn to_text(&self, row: &Row) -> String;
    /// Totale: mai errore. Il nome è quello del contratto, anche se prende `&self`.
    #[allow(clippy::wrong_self_convention)]
    fn from_text(&self, text: &str) -> Row;
    fn auto_commands(&self) -> &[AutoCommand];
    fn allows(&self, kind: &ShapeKind) -> bool;
}

#[derive(Clone)]
struct Snapshot {
    row: Row,
    cursor: Cursor,
}

/// Il documento prima di una composizione dell'IME, per toglierla per intero.
pub(super) struct Mark {
    row: Row,
    cursor: Cursor,
    anchor: Option<Cursor>,
    undo: usize,
}

/// Dove comincia il termine che finisce in `i` (§3): lettere, cifre, sagome attaccate, senza operatori né spazi.
fn left_term_start(nodes: &[Node], i: usize) -> usize {
    let mut j = i;
    while j > 0 {
        let k = cluster_start(nodes, j - 1);
        let belongs = match &nodes[k] {
            Node::Shape(_) => true,
            Node::Char(c) => c.is_alphanumeric() || *c == '.',
        };
        if !belongs {
            break;
        }
        j = k;
    }
    j
}

pub struct Doc {
    pub(super) root: Row,
    pub(super) cursor: Cursor,
    /// Con una selezione ha sempre lo stesso percorso del cursore.
    pub(super) anchor: Option<Cursor>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// L'ultima operazione è stata una digitazione semplice: la prossima si fonde nello stesso passo.
    pub(super) typing: bool,
}

impl Doc {
    /// La riga viene rimessa in forma: caselle nel numero giusto, niente caratteri di controllo, annidamento limitato.
    pub fn from_row(mut row: Row) -> Self {
        sanitize(&mut row, 0);
        let cursor = Cursor { path: vec![], index: row.0.len() };
        Self { root: row, cursor, anchor: None, undo: vec![], redo: vec![], typing: false }
    }

    pub fn row(&self) -> &Row {
        &self.root
    }

    pub fn cursor(&self) -> &Cursor {
        &self.cursor
    }

    /// Per le prove e per chi riapre un documento con il cursore altrove.
    pub fn set_cursor(&mut self, cursor: Cursor) {
        if let Some(r) = self.root.at(&cursor.path).filter(|r| cursor.index <= r.0.len()) {
            let index = cluster_start(&r.0, cursor.index);
            self.cursor = Cursor { path: cursor.path, index };
            self.anchor = None;
            self.typing = false;
        }
    }

    pub(super) fn sel_range(&self) -> Option<(usize, usize)> {
        let a = self.anchor.as_ref()?;
        (a.path == self.cursor.path && a.index != self.cursor.index)
            .then(|| (a.index.min(self.cursor.index), a.index.max(self.cursor.index)))
    }

    pub(super) fn checkpoint(&mut self) {
        self.undo.push(Snapshot { row: self.root.clone(), cursor: self.cursor.clone() });
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.typing = false;
    }

    pub fn undo(&mut self) -> bool {
        let Some(s) = self.undo.pop() else { return false };
        self.redo.push(Snapshot { row: std::mem::replace(&mut self.root, s.row), cursor: std::mem::replace(&mut self.cursor, s.cursor) });
        self.anchor = None;
        self.typing = false;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(s) = self.redo.pop() else { return false };
        self.undo.push(Snapshot { row: std::mem::replace(&mut self.root, s.row), cursor: std::mem::replace(&mut self.cursor, s.cursor) });
        self.anchor = None;
        self.typing = false;
        true
    }

    pub fn move_cursor(&mut self, m: Motion, extend_selection: bool) {
        self.typing = false;
        if !extend_selection {
            if let (Some((lo, hi)), Motion::Left | Motion::Right) = (self.sel_range(), m) {
                self.cursor.index = if m == Motion::Left { lo } else { hi };
                self.anchor = None;
                return;
            }
            self.cursor = step(&self.root, &self.cursor, m);
            self.anchor = None;
            return;
        }
        let anchor = self.anchor.clone().unwrap_or_else(|| self.cursor.clone());
        let head = step(&self.root, &self.cursor, m);
        let (a, h) = normalize(&anchor, &head);
        self.anchor = (a != h).then_some(a);
        self.cursor = h;
    }

    pub fn select_all(&mut self) {
        self.typing = false;
        self.anchor = Some(Cursor { path: vec![], index: 0 });
        self.cursor = Cursor { path: vec![], index: self.root.0.len() };
    }

    pub fn selection(&self) -> Option<Row> {
        let (lo, hi) = self.sel_range()?;
        Some(Row(self.root.at(&self.cursor.path)?.0[lo..hi].to_vec()))
    }

    pub fn replace_selection(&mut self, mut row: Row) {
        sanitize(&mut row, self.cursor.path.len());
        self.checkpoint();
        self.take_selection();
        self.put_nodes(row.0);
    }

    /// Una sagoma che supererebbe il tetto di annidamento non si inserisce.
    pub fn insert(&mut self, what: Insert) {
        if !self.fits(&what) {
            return;
        }
        self.checkpoint();
        self.apply(what);
    }

    /// La sagoma, con ciò che avvolge, resta sotto il tetto.
    fn fits(&self, what: &Insert) -> bool {
        let Insert::Shape { wrap, .. } = what else { return true };
        let Some(row) = self.root.at(&self.cursor.path) else { return false };
        let taken = match (wrap, self.sel_range()) {
            (Wrap::None, _) | (Wrap::Selection, None) => &[] as &[Node],
            (_, Some((lo, hi))) => &row.0[lo..hi],
            (Wrap::LeftTerm, None) => {
                let i = self.cursor.index.min(row.0.len());
                &row.0[left_term_start(&row.0, i)..i]
            }
        };
        self.cursor.path.len() + 1 + depth(taken) <= MAX_DEPTH
    }

    pub(super) fn mark(&self) -> Mark {
        Mark { row: self.root.clone(), cursor: self.cursor.clone(), anchor: self.anchor.clone(), undo: self.undo.len() }
    }

    pub(super) fn rewind(&mut self, m: Mark) {
        (self.root, self.cursor, self.anchor) = (m.row, m.cursor, m.anchor);
        self.undo.truncate(m.undo);
        self.typing = false;
    }

    /// Toglie la selezione (se c'è) e la restituisce; il cursore va al suo inizio.
    pub(super) fn take_selection(&mut self) -> Option<Row> {
        let range = self.sel_range();
        // Anche un'ancora senza selezione (Ctrl+A su un documento vuoto) finisce qui, o si estenderebbe scrivendo.
        self.anchor = None;
        let (lo, hi) = range?;
        let row = self.root.at_mut(&self.cursor.path)?;
        let taken = row.0.drain(lo..hi).collect();
        self.cursor.index = lo;
        Some(Row(taken))
    }

    fn put_nodes(&mut self, nodes: Vec<Node>) {
        let n = nodes.len();
        if let Some(row) = self.root.at_mut(&self.cursor.path) {
            let at = self.cursor.index.min(row.0.len());
            row.0.splice(at..at, nodes);
            self.cursor.index = at + n;
        }
    }

    /// Il termine a sinistra del cursore ([`left_term_start`]); un solo `Fence` tondo perde le parentesi.
    fn take_left_term(&mut self) -> Row {
        let Some(row) = self.root.at_mut(&self.cursor.path) else { return Row::default() };
        let i = self.cursor.index.min(row.0.len());
        let j = left_term_start(&row.0, i);
        let mut taken: Vec<Node> = row.0.drain(j..i).collect();
        self.cursor.index = j;
        if let [Node::Shape(Shape { kind: ShapeKind::Fence { open: '(', close: ')' }, slots })] = taken.as_mut_slice() {
            return slots.pop().unwrap_or_default();
        }
        Row(taken)
    }

    pub(super) fn apply(&mut self, what: Insert) {
        match what {
            Insert::Text(s) => {
                self.take_selection();
                self.put_nodes(s.chars().filter(|c| !c.is_control()).map(Node::Char).collect());
            }
            Insert::Shape { kind, wrap } => {
                let selected = self.take_selection();
                let taken = match (wrap, selected) {
                    (Wrap::None, _) => Row::default(),
                    (_, Some(sel)) => sel,
                    (Wrap::LeftTerm, None) => self.take_left_term(),
                    (Wrap::Selection, None) => Row::default(),
                };
                let content = kind.content_slot();
                let mut shape = Shape::new(kind);
                shape.slots[content] = taken;
                let target = shape.slots.iter().position(|r| r.0.is_empty()).unwrap_or(content);
                let end = shape.slots[target].0.len();
                let at = self.cursor.index;
                self.put_nodes(vec![Node::Shape(shape)]);
                self.cursor.path.push((at, target));
                self.cursor.index = end;
            }
        }
    }

    /// Digitazione: applica le regole del §3. `auto` sono i comandi automatici della sintassi.
    pub fn type_char(&mut self, c: char, auto: &[AutoCommand]) {
        if matches!(c, ')' | ']' | '|') && self.exit_fence(c) {
            return;
        }
        let fence = |open, close| Insert::Shape { kind: ShapeKind::Fence { open, close }, wrap: Wrap::None };
        let shape = |kind| Insert::Shape { kind, wrap: Wrap::None };
        match c {
            '/' => {
                let wrap = if self.sel_range().is_some() { Wrap::Selection } else { Wrap::LeftTerm };
                self.insert(Insert::Shape { kind: ShapeKind::Frac, wrap });
            }
            '^' => self.insert(shape(ShapeKind::Sup)),
            '_' => self.insert(shape(ShapeKind::Sub)),
            '(' => self.insert(fence('(', ')')),
            '[' => self.insert(fence('[', ']')),
            '|' => self.insert(fence('|', '|')),
            '*' => self.type_plain('·', auto),
            '-' => self.type_plain('−', auto),
            _ => self.type_plain(c, auto),
        }
    }

    /// Chiusura digitata a fine contenuto di un `Fence` che la usa: esce senza inserire nulla.
    fn exit_fence(&mut self, close: char) -> bool {
        let Some((&(n, _), parent)) = self.cursor.path.split_last() else { return false };
        let Some(Node::Shape(sh)) = self.root.at(parent).and_then(|r| r.0.get(n)) else { return false };
        let at_end = self.root.at(&self.cursor.path).is_some_and(|r| r.0.len() == self.cursor.index);
        if !matches!(sh.kind, ShapeKind::Fence { close: cl, .. } if cl == close) || !at_end || self.sel_range().is_some() {
            return false;
        }
        self.cursor = Cursor { path: parent.to_vec(), index: n + 1 };
        self.anchor = None;
        self.typing = false;
        true
    }

    fn type_plain(&mut self, ch: char, auto: &[AutoCommand]) {
        if !self.typing || self.sel_range().is_some() {
            self.checkpoint();
        }
        self.typing = true;
        self.take_selection();
        self.put_nodes(vec![Node::Char(ch)]);
        if ch.is_alphabetic() {
            self.try_auto(auto);
        }
    }

    /// Scatta se la fila di lettere che finisce nel cursore è per intero una parola, e non il prefisso di un'altra.
    fn try_auto(&mut self, auto: &[AutoCommand]) {
        let i = self.cursor.index;
        let Some(row) = self.root.at(&self.cursor.path) else { return };
        let mut j = i;
        while j > 0 && matches!(row.0[j - 1], Node::Char(c) if c.is_alphabetic()) {
            j -= 1;
        }
        let word: String = row.0[j..i].iter().filter_map(|n| if let Node::Char(c) = n { Some(*c) } else { None }).collect();
        let Some(cmd) = auto.iter().find(|a| a.word == word) else { return };
        if auto.iter().any(|o| o.word != cmd.word && o.word.starts_with(cmd.word)) || !self.fits(&cmd.insert) {
            return;
        }
        if let Some(row) = self.root.at_mut(&self.cursor.path) {
            row.0.drain(j..i);
        }
        self.cursor.index = j;
        self.apply(cmd.insert.clone());
        self.typing = false;
    }
}
