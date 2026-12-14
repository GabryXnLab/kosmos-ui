//! Albero della formula: una riga di nodi; un nodo è un carattere o una sagoma tipografica con N caselle.

use gpui_kit::*;

/// Nomi di funzione in tondo (anche macro LaTeX): una fila di lettere che coincide con uno di essi non è un prodotto
/// di variabili.
pub const FUNCTION_NAMES: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "log",
    "ln", "exp", "lim", "min", "max", "det", "gcd", "arg", "deg", "dim", "ker", "sup", "inf",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row(pub Vec<Node>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Char(char),
    Shape(Shape),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    pub kind: ShapeKind,
    pub slots: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    /// Caselle: [numeratore, denominatore].
    Frac,
    /// [radicando] o, con indice, [indice, radicando].
    Root { indexed: bool },
    /// [contenuto]; si attaccano al nodo che precede.
    Sup,
    Sub,
    /// [contenuto]; `( )`, `[ ]`, `| |`.
    Fence { open: char, close: char },
    /// Caselle per righe. Inserita vuota è quadrata (`cols` × `cols`).
    Grid { cols: usize },
    /// Operatore grande: [sotto, sopra, corpo] più, se `binder`, [variabile]. Senza `differential` la variabile si
    /// legge nel limite inferiore («variabile = sotto»); con `differential` si disegna «d variabile» in coda al corpo.
    Big { glyph: char, binder: bool, differential: bool },
    /// [sotto, corpo]: «lim» con l'argomento sotto.
    Under { label: SharedString },
}

impl ShapeKind {
    pub fn slot_count(&self) -> usize {
        match self {
            ShapeKind::Frac | ShapeKind::Under { .. } => 2,
            ShapeKind::Root { indexed } => 1 + usize::from(*indexed),
            ShapeKind::Sup | ShapeKind::Sub | ShapeKind::Fence { .. } => 1,
            ShapeKind::Grid { cols } => (*cols).max(1).pow(2),
            ShapeKind::Big { binder, .. } => 3 + usize::from(*binder),
        }
    }

    /// Casella che riceve la selezione o il termine a sinistra: radicando, numeratore, corpo.
    pub fn content_slot(&self) -> usize {
        match self {
            ShapeKind::Root { indexed } => usize::from(*indexed),
            ShapeKind::Big { .. } => 2,
            ShapeKind::Under { .. } => 1,
            _ => 0,
        }
    }
}

impl Shape {
    pub fn new(kind: ShapeKind) -> Self {
        let slots = vec![Row::default(); kind.slot_count()];
        Self { kind, slots }
    }

    /// Tutte le caselle vuote: la sagoma si può togliere senza perdere nulla.
    pub fn is_blank(&self) -> bool {
        self.slots.iter().all(|r| r.0.is_empty())
    }
}

impl Row {
    pub fn text(s: &str) -> Self {
        Row(s.chars().map(Node::Char).collect())
    }

    /// La riga raggiunta da un percorso di (nodo, casella); `None` se il percorso non esiste.
    pub fn at(&self, path: &[(usize, usize)]) -> Option<&Row> {
        let mut row = self;
        for &(n, s) in path {
            match row.0.get(n)? {
                Node::Shape(sh) => row = sh.slots.get(s)?,
                Node::Char(_) => return None,
            }
        }
        Some(row)
    }

    pub fn at_mut(&mut self, path: &[(usize, usize)]) -> Option<&mut Row> {
        let mut row = self;
        for &(n, s) in path {
            match row.0.get_mut(n)? {
                Node::Shape(sh) => row = sh.slots.get_mut(s)?,
                Node::Char(_) => return None,
            }
        }
        Some(row)
    }

    /// Per ogni nodo: fa parte di una fila di lettere che è un nome di funzione noto.
    pub fn function_runs(&self) -> Vec<bool> {
        let mut out = vec![false; self.0.len()];
        let mut i = 0;
        while i < self.0.len() {
            let mut j = i;
            while matches!(self.0.get(j), Some(Node::Char(c)) if c.is_alphabetic()) {
                j += 1;
            }
            if j > i {
                let word: String = self.0[i..j].iter().filter_map(|n| if let Node::Char(c) = n { Some(*c) } else { None }).collect();
                if FUNCTION_NAMES.contains(&word.as_str()) {
                    out[i..j].fill(true);
                }
                i = j;
            } else {
                i += 1;
            }
        }
        out
    }
}
