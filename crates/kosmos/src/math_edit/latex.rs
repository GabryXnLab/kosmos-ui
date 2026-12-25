//! Uscita LaTeX: la forma standard che il compositore di testo e il resto del mondo leggono.

use super::model::{FUNCTION_NAMES, Node, Row, Shape, ShapeKind};
use super::tree::{MAX_DEPTH, chars_of};

static EMPTY: Row = Row(Vec::new());

/// La casella `i`, vuota se la sagoma è storta. In prestito: una copia sarebbe ricorsiva quanto l'albero.
fn slot(sh: &Shape, i: usize) -> &Row {
    sh.slots.get(i).unwrap_or(&EMPTY)
}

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
    /// Sagome aperte: oltre il tetto il contenuto esce come testo, senza altra ricorsione.
    depth: usize,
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
        // Gli apici (1) e pedici (2) già dati alla base corrente.
        let mut scripts = 0u8;
        let mut i = 0;
        while i < row.0.len() {
            match &row.0[i] {
                Node::Char(_) if funcs[i] => {
                    let j = (i..row.0.len()).find(|&j| !funcs[j] || !matches!(row.0[j], Node::Char(_))).unwrap_or(row.0.len());
                    let word: String = row.0[i..j].iter().filter_map(|n| if let Node::Char(c) = n { Some(*c) } else { None }).collect();
                    self.mac(&format!("\\{word}"));
                    scripts = 0;
                    i = j;
                    continue;
                }
                Node::Char(c) => {
                    self.ch(*c);
                    scripts = 0;
                }
                Node::Shape(sh) => {
                    // `x^{a}^{b}` non è LaTeX valido, neanche con un pedice in mezzo: il secondo apice (o pedice)
                    // della stessa base, e uno senza base, portano `{}`.
                    let bit = match sh.kind {
                        ShapeKind::Sup => 1,
                        ShapeKind::Sub => 2,
                        _ => 0,
                    };
                    if bit == 0 {
                        scripts = 0;
                    } else {
                        if i == 0 || scripts & bit != 0 {
                            self.text("{}");
                            scripts = 0;
                        }
                        scripts |= bit;
                    }
                    if self.depth >= MAX_DEPTH {
                        self.row(&chars_of(sh));
                    } else {
                        self.depth += 1;
                        self.shape(sh);
                        self.depth -= 1;
                    }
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
            // Nudi, `\` aprirebbe una macro con ciò che segue e `~` sarebbe solo uno spazio.
            '\\' => self.mac("\\backslash"),
            '~' => self.mac("\\sim"),
            'α'..='ω' | 'Γ' | 'Δ' | 'Θ' | 'Λ' | 'Ξ' | 'Π' | 'Φ' | 'Ψ' | 'Ω' => match greek(c) {
                Some(name) => self.mac(&format!("\\{name}")),
                None => self.text(&c.to_string()),
            },
            _ => self.text(&c.to_string()),
        }
    }

    fn shape(&mut self, sh: &Shape) {
        match &sh.kind {
            ShapeKind::Frac => {
                self.mac("\\frac");
                self.braced(slot(sh, 0));
                self.braced(slot(sh, 1));
            }
            ShapeKind::Root { indexed } => {
                self.mac("\\sqrt");
                if *indexed {
                    self.text("[");
                    let start = self.out.len();
                    self.row(slot(sh, 0));
                    // Un `]` nell'indice chiuderebbe l'argomento opzionale.
                    if self.out[start..].contains(']') {
                        self.out.insert(start, '{');
                        self.out.push('}');
                    }
                    self.out.push(']');
                    self.after_macro = false;
                }
                self.braced(slot(sh, usize::from(*indexed)));
            }
            ShapeKind::Sup => {
                self.text("^");
                self.braced(slot(sh, 0));
            }
            ShapeKind::Sub => {
                self.text("_");
                self.braced(slot(sh, 0));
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
                self.braced(slot(sh, 0));
                self.text(" ");
                self.row(slot(sh, 1));
            }
        }
    }

    fn fence(&mut self, sh: &Shape, open: char, close: char) {
        let inner = slot(sh, 0);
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
        self.row(inner);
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
        let var = if binder { slot(sh, 3) } else { &EMPTY };
        let (low, high) = (slot(sh, 0), slot(sh, 1));
        // Senza differenziale la variabile si legge nel limite inferiore: «k=1».
        let bound = !differential && !var.0.is_empty();
        if bound || !low.0.is_empty() {
            self.text("_{");
            if bound {
                self.row(var);
                self.text("=");
            }
            self.row(low);
            self.out.push('}');
            self.after_macro = false;
        }
        if !high.0.is_empty() {
            self.text("^");
            self.braced(high);
        }
        self.text(" ");
        self.row(slot(sh, 2));
        if differential {
            self.text(" \\, d");
            self.row(var);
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
