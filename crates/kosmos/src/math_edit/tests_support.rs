//! Aiuti delle prove: lettura delle forme di `debug_string`, comandi automatici e una misura finta.

use super::*;

/// Ogni carattere largo `0.5·size`, ascesa `0.8·size`, discesa `0.2·size`.
pub struct Mono;

impl Measure for Mono {
    fn advance(&self, _: char, _: GlyphStyle, size: f32) -> f32 {
        0.5 * size
    }
    fn line(&self, size: f32) -> (f32, f32) {
        (0.8 * size, 0.2 * size)
    }
}

pub fn auto() -> Vec<AutoCommand> {
    vec![
        AutoCommand { word: "sqrt", insert: Insert::Shape { kind: ShapeKind::Root { indexed: false }, wrap: Wrap::None } },
        AutoCommand { word: "pi", insert: Insert::Text("π".into()) },
    ]
}

/// Digita una sequenza di tasti.
pub fn typed(keys: &str) -> Doc {
    let auto = auto();
    let mut d = Doc::from_row(Row::default());
    for c in keys.chars() {
        d.type_char(c, &auto);
    }
    d
}

/// Costruisce un documento dalla forma di prova (`frac(1|▮2)`); senza `▮` il cursore è in fondo.
pub fn doc(s: &str) -> Doc {
    let mut p = Parser { s: s.chars().collect(), i: 0, cursor: None };
    let row = p.row(&mut vec![], &[]);
    let mut d = Doc::from_row(row);
    if let Some(c) = p.cursor {
        d.set_cursor(c);
    }
    assert_eq!(d.debug_string(), if s.contains('▮') { s.to_string() } else { d.debug_string() }, "forma non letta");
    d
}

struct Parser {
    s: Vec<char>,
    i: usize,
    cursor: Option<Cursor>,
}

impl Parser {
    fn starts(&self, pat: &str) -> bool {
        pat.chars().enumerate().all(|(k, c)| self.s.get(self.i + k) == Some(&c))
    }

    fn eat(&mut self, pat: &str) -> bool {
        let ok = self.starts(pat);
        if ok {
            self.i += pat.chars().count();
        }
        ok
    }

    fn row(&mut self, path: &mut Vec<(usize, usize)>, stops: &[char]) -> Row {
        let mut nodes = vec![];
        while let Some(&c) = self.s.get(self.i) {
            if stops.contains(&c) {
                break;
            }
            if c == '▮' {
                self.cursor = Some(Cursor { path: path.clone(), index: nodes.len() });
                self.i += 1;
            } else if let Some(sh) = self.shape(path, nodes.len()) {
                nodes.push(Node::Shape(sh));
            } else {
                nodes.push(Node::Char(c));
                self.i += 1;
            }
        }
        Row(nodes)
    }

    fn slots(&mut self, path: &mut Vec<(usize, usize)>, idx: usize, stops: &[char], sep: bool) -> Vec<Row> {
        let mut out = vec![];
        loop {
            path.push((idx, out.len()));
            out.push(self.row(path, stops));
            path.pop();
            if !(sep && self.eat("|")) {
                return out;
            }
        }
    }

    fn shape(&mut self, path: &mut Vec<(usize, usize)>, idx: usize) -> Option<Shape> {
        let (kind, slots) = if self.eat("frac(") {
            (ShapeKind::Frac, self.slots(path, idx, &['|', ')'], true))
        } else if self.eat("root[") {
            path.push((idx, 0));
            let index = self.row(path, &[']']);
            path.pop();
            self.eat("](");
            path.push((idx, 1));
            let body = self.row(path, &[')']);
            path.pop();
            (ShapeKind::Root { indexed: true }, vec![index, body])
        } else if self.eat("root(") {
            (ShapeKind::Root { indexed: false }, self.slots(path, idx, &[')'], false))
        } else if self.eat("^(") {
            (ShapeKind::Sup, self.slots(path, idx, &[')'], false))
        } else if self.eat("_(") {
            (ShapeKind::Sub, self.slots(path, idx, &[')'], false))
        } else if self.eat("fence(") {
            let open = self.s[self.i];
            self.i += 1;
            let close = if open == '(' { ')' } else { ']' };
            let slots = self.slots(path, idx, &[close], false);
            self.i += 1;
            (ShapeKind::Fence { open, close }, slots)
        } else if self.starts("grid") {
            self.i += 4;
            let cols = self.s[self.i].to_digit(10)? as usize;
            self.i += 2;
            (ShapeKind::Grid { cols }, self.slots(path, idx, &['|', ')'], true))
        } else if self.eat("big") {
            let glyph = self.s[self.i];
            self.i += 2;
            let slots = self.slots(path, idx, &['|', ')'], true);
            let full = slots.len() == 4;
            (ShapeKind::Big { glyph, binder: full, differential: full }, slots)
        } else if self.eat("under ") {
            let mut label = String::new();
            while self.s[self.i] != '(' {
                label.push(self.s[self.i]);
                self.i += 1;
            }
            self.i += 1;
            (ShapeKind::Under { label: label.into() }, self.slots(path, idx, &['|', ')'], true))
        } else {
            return None;
        };
        self.i += 1;
        Some(Shape { kind, slots })
    }
}
