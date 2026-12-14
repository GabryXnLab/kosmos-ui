//! Uscita LaTeX: la forma standard che il compositore di testo e il resto del mondo leggono.

use super::model::{FUNCTION_NAMES, Node, Row, Shape, ShapeKind};

pub fn to_latex(row: &Row) -> String {
    let mut w = Writer::default();
    w.row(row);
    w.out
}

#[derive(Default)]
struct Writer {
    out: String,
    /// L'ultimo pezzo è una macro che finisce in lettera: se segue una lettera serve uno spazio.
    after_macro: bool,
}

impl Writer {
    fn text(&mut self, s: &str) {
        if self.after_macro && s.starts_with(|c: char| c.is_ascii_alphabetic()) {
            self.out.push(' ');
        }
        self.after_macro = false;
        self.out.push_str(s);
    }

    fn mac(&mut self, s: &str) {
        self.text(s);
        self.after_macro = s.ends_with(|c: char| c.is_ascii_alphabetic());
    }

    /// Argomento fra graffe: dentro, lo stato delle macro riparte da zero.
    fn braced(&mut self, row: &Row) {
        self.text("{");
        self.row(row);
        self.out.push('}');
        self.after_macro = false;
    }

    fn row(&mut self, row: &Row) {
        let funcs = row.function_runs();
        let mut i = 0;
        while i < row.0.len() {
            match &row.0[i] {
                Node::Char(_) if funcs[i] => {
                    let j = (i..row.0.len()).find(|&j| !funcs[j] || !matches!(row.0[j], Node::Char(_))).unwrap_or(row.0.len());
                    let word: String = row.0[i..j].iter().filter_map(|n| if let Node::Char(c) = n { Some(*c) } else { None }).collect();
                    self.mac(&format!("\\{word}"));
                    i = j;
                    continue;
                }
                Node::Char(c) => self.ch(*c),
                Node::Shape(sh) => {
                    // `x^{a}^{b}` non è LaTeX valido: un secondo apice (o pedice) di fila e uno senza base portano `{}`.
                    let is_script = matches!(sh.kind, ShapeKind::Sup | ShapeKind::Sub);
                    let repeated = i > 0 && matches!(&row.0[i - 1], Node::Shape(p) if p.kind == sh.kind);
                    if is_script && (i == 0 || repeated) {
                        self.text("{}");
                    }
                    self.shape(sh);
                }
            }
            i += 1;
        }
    }

    fn ch(&mut self, c: char) {
        match c {
            '−' => self.text("-"),
            '·' => self.mac("\\cdot"),
            '×' => self.mac("\\times"),
            '±' => self.mac("\\pm"),
            '÷' => self.mac("\\div"),
            '≤' => self.mac("\\le"),
            '≥' => self.mac("\\ge"),
            '≠' => self.mac("\\ne"),
            '≈' => self.mac("\\approx"),
            '→' => self.text(" \\to "),
            '∞' => self.mac("\\infty"),
            '∈' => self.mac("\\in"),
            '%' | '$' | '#' | '&' | '_' | '{' | '}' => self.text(&format!("\\{c}")),
            '^' => self.text("\\^{}"),
            'α'..='ω' | 'Γ' | 'Δ' | 'Θ' | 'Λ' | 'Ξ' | 'Π' | 'Φ' | 'Ψ' | 'Ω' => match greek(c) {
                Some(name) => self.mac(&format!("\\{name}")),
                None => self.text(&c.to_string()),
            },
            _ => self.text(&c.to_string()),
        }
    }

    fn shape(&mut self, sh: &Shape) {
        let slot = |i: usize| sh.slots.get(i).cloned().unwrap_or_default();
        match &sh.kind {
            ShapeKind::Frac => {
                self.mac("\\frac");
                self.braced(&slot(0));
                self.braced(&slot(1));
            }
            ShapeKind::Root { indexed } => {
                self.mac("\\sqrt");
                if *indexed {
                    self.text("[");
                    self.row(&slot(0));
                    self.out.push(']');
                    self.after_macro = false;
                }
                self.braced(&slot(usize::from(*indexed)));
            }
            ShapeKind::Sup => {
                self.text("^");
                self.braced(&slot(0));
            }
            ShapeKind::Sub => {
                self.text("_");
                self.braced(&slot(0));
            }
            ShapeKind::Fence { open, close } => self.fence(sh, *open, *close),
            ShapeKind::Grid { cols } => self.grid(sh, *cols, "matrix"),
            ShapeKind::Big { glyph, binder, differential } => self.big(sh, *glyph, *binder, *differential),
            ShapeKind::Under { label } => {
                if label.is_empty() {
                    return;
                }
                if FUNCTION_NAMES.contains(&label.as_ref()) {
                    self.mac(&format!("\\{label}"));
                } else {
                    self.mac(&format!("\\operatorname{{{label}}}"));
                }
                self.text("_");
                self.braced(&slot(0));
                self.text(" ");
                self.row(&slot(1));
            }
        }
    }

    fn fence(&mut self, sh: &Shape, open: char, close: char) {
        let inner = sh.slots.first().cloned().unwrap_or_default();
        if let [Node::Shape(g @ Shape { kind: ShapeKind::Grid { cols }, .. })] = inner.0.as_slice() {
            let env = match open {
                '(' => Some("pmatrix"),
                '[' => Some("bmatrix"),
                '|' => Some("vmatrix"),
                _ => None,
            };
            if let Some(env) = env {
                self.grid(g, *cols, env);
                return;
            }
        }
        self.mac(&format!("\\left{}", delim(open)));
        self.row(&inner);
        self.mac(&format!("\\right{}", delim(close)));
    }

    fn grid(&mut self, sh: &Shape, cols: usize, env: &str) {
        let cols = cols.max(1);
        self.text(&format!("\\begin{{{env}}}"));
        for (k, cell) in sh.slots.iter().enumerate() {
            if k > 0 {
                self.text(if k % cols == 0 { "\\\\ " } else { " & " });
            }
            self.row(cell);
        }
        self.text(&format!("\\end{{{env}}}"));
    }

    fn big(&mut self, sh: &Shape, glyph: char, binder: bool, differential: bool) {
        let slot = |i: usize| sh.slots.get(i).cloned().unwrap_or_default();
        let name = match glyph {
            '∫' => "\\int",
            '∬' => "\\iint",
            '∭' => "\\iiint",
            '∮' => "\\oint",
            'Σ' | '∑' => "\\sum",
            'Π' | '∏' => "\\prod",
            '⋃' => "\\bigcup",
            '⋂' => "\\bigcap",
            _ => "",
        };
        if name.is_empty() {
            self.text(&glyph.to_string());
        } else {
            self.mac(name);
        }
        let var = if binder { slot(3) } else { Row::default() };
        let (low, high) = (slot(0), slot(1));
        let low = if binder && !differential && !var.0.is_empty() {
            let mut r = var.clone();
            r.0.push(Node::Char('='));
            r.0.extend(low.0);
            r
        } else {
            low
        };
        if !low.0.is_empty() {
            self.text("_");
            self.braced(&low);
        }
        if !high.0.is_empty() {
            self.text("^");
            self.braced(&high);
        }
        self.text(" ");
        self.row(&slot(2));
        if differential {
            self.text(" \\, d");
            self.row(&var);
        }
    }
}

fn delim(c: char) -> String {
    match c {
        '{' => "\\{".into(),
        '}' => "\\}".into(),
        '‖' => "\\|".into(),
        other => other.to_string(),
    }
}

fn greek(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => "alpha", 'β' => "beta", 'γ' => "gamma", 'δ' => "delta", 'ε' => "epsilon", 'ζ' => "zeta", 'η' => "eta",
        'θ' => "theta", 'λ' => "lambda", 'μ' => "mu", 'ν' => "nu", 'ξ' => "xi", 'π' => "pi", 'ρ' => "rho",
        'σ' => "sigma", 'τ' => "tau", 'φ' => "phi", 'χ' => "chi", 'ψ' => "psi", 'ω' => "omega",
        'Γ' => "Gamma", 'Δ' => "Delta", 'Θ' => "Theta", 'Λ' => "Lambda", 'Ξ' => "Xi", 'Π' => "Pi", 'Φ' => "Phi",
        'Ψ' => "Psi", 'Ω' => "Omega",
        _ => return None,
    })
}
