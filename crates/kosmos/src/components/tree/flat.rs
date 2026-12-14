//! Appiattimento puro dell'albero in righe visibili: lineare nelle voci, buffer riusati.

/// Voce vista dalla geometria. `parent` è l'indice nel vettore (non valido o `None` = radice).
#[derive(Clone, Copy, Debug)]
pub struct TreeItemGeom<'a> {
    pub parent: Option<u32>,
    pub label: &'a str,
    pub expandable: bool,
    pub droppable: bool,
}

/// Riga visibile. Con il filtro attivo `open` è «mostra i figli che corrispondono».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// Indice della voce.
    pub item: u32,
    pub depth: u16,
    /// Figli mostrati sotto la riga.
    pub open: bool,
    /// Ultima fra le righe visibili dello stesso genitore (guide di rientro).
    pub last: bool,
    /// Ha la freccia: figli reali o `expandable`.
    pub branch: bool,
}

const NONE: u32 = u32::MAX;

/// Appiattitore con i buffer di lavoro riusati fra le chiamate: nessuna allocazione a regime.
#[derive(Default)]
pub struct Flattener {
    first_child: Vec<u32>,
    next_sibling: Vec<u32>,
    keep: Vec<bool>,
    stack: Vec<(u32, u16, bool)>,
    needle: Vec<char>,
    needle_ascii: Vec<u8>,
}

impl Flattener {
    pub fn new() -> Self {
        Self::default()
    }

    /// Riempie `out` (svuotato prima). `open[i]` = voce `i` espansa (indice mancante = chiusa).
    ///
    /// Filtro (ignora maiuscole, sottostringa dell'etichetta; vuoto = nessun filtro): restano le voci che
    /// corrispondono e i loro antenati, che si mostrano aperti anche se chiusi nello stato. I figli di una
    /// voce che corrisponde ma senza discendenti che corrispondono non compaiono. Voci in un ciclo di
    /// genitori non sono raggiungibili da nessuna radice e non compaiono.
    pub fn flatten(&mut self, items: &[TreeItemGeom], open: &[bool], filter: Option<&str>, out: &mut Vec<Row>) {
        out.clear();
        let n = items.len();
        if n == 0 {
            return;
        }
        self.first_child.clear();
        self.first_child.resize(n, NONE);
        self.next_sibling.clear();
        self.next_sibling.resize(n, NONE);
        let mut roots_head = NONE;
        // Dall'ultima alla prima: la lista dei figli esce nell'ordine di ingresso.
        for i in (0..n).rev() {
            match items[i].parent.filter(|&p| (p as usize) < n && p as usize != i) {
                Some(p) => {
                    self.next_sibling[i] = self.first_child[p as usize];
                    self.first_child[p as usize] = i as u32;
                }
                None => {
                    self.next_sibling[i] = roots_head;
                    roots_head = i as u32;
                }
            }
        }

        let filtering = match filter.map(str::trim) {
            Some(f) if !f.is_empty() => {
                self.needle.clear();
                self.needle.extend(f.chars().flat_map(char::to_lowercase));
                self.needle_ascii.clear();
                if f.is_ascii() {
                    self.needle_ascii.extend(f.bytes().map(|b| b.to_ascii_lowercase()));
                }
                true
            }
            _ => false,
        };
        if filtering {
            self.keep.clear();
            self.keep.resize(n, false);
            for i in 0..n {
                if self.keep[i] || !matches(items[i].label, &self.needle, &self.needle_ascii) {
                    continue;
                }
                // Si risale finché non si incontra un antenato già marcato: ogni voce è marcata una volta.
                let mut cur = i;
                loop {
                    if self.keep[cur] && cur != i {
                        break;
                    }
                    self.keep[cur] = true;
                    match items[cur].parent {
                        Some(p) if (p as usize) < n && p as usize != cur => cur = p as usize,
                        _ => break,
                    }
                }
            }
        }

        self.stack.clear();
        self.push_children(roots_head, 0, filtering);
        while let Some((i, depth, last)) = self.stack.pop() {
            let iu = i as usize;
            let has_kids = if filtering {
                self.visible_head(self.first_child[iu]) != NONE
            } else {
                self.first_child[iu] != NONE
            };
            let is_open = has_kids && (filtering || open.get(iu).copied().unwrap_or(false));
            out.push(Row { item: i, depth, open: is_open, last, branch: has_kids || items[iu].expandable });
            if is_open {
                self.push_children(self.first_child[iu], depth + 1, filtering);
            }
        }
    }

    fn visible_head(&self, mut c: u32) -> u32 {
        while c != NONE && !self.keep[c as usize] {
            c = self.next_sibling[c as usize];
        }
        c
    }

    /// Mette sulla pila i fratelli visibili in ordine inverso, perché escano in ordine; il primo
    /// messo (l'ultimo fratello) porta `last`.
    fn push_children(&mut self, head: u32, depth: u16, filtering: bool) {
        let start = self.stack.len();
        let mut c = if filtering { self.visible_head(head) } else { head };
        while c != NONE {
            self.stack.push((c, depth, false));
            c = self.next_sibling[c as usize];
            if filtering {
                c = self.visible_head(c);
            }
        }
        self.stack[start..].reverse();
        if let Some(l) = self.stack.get_mut(start) {
            l.2 = true;
        }
    }
}

/// Comodità che alloca: per i test e i chiamanti che non misurano.
pub fn flatten(items: &[TreeItemGeom], open: &[bool], filter: Option<&str>) -> Vec<Row> {
    let mut out = Vec::new();
    Flattener::new().flatten(items, open, filter, &mut out);
    out
}

/// Percorso veloce a byte se il filtro è ASCII (il caso comune), altrimenti per caratteri.
fn matches(hay: &str, needle: &[char], ascii: &[u8]) -> bool {
    if ascii.is_empty() {
        return contains_ci(hay, needle);
    }
    let h = hay.as_bytes();
    let first = ascii[0];
    h.len() >= ascii.len()
        && (0..=h.len() - ascii.len())
            .any(|at| h[at].to_ascii_lowercase() == first && h[at..at + ascii.len()].eq_ignore_ascii_case(ascii))
}

/// Sottostringa senza distinzione di maiuscole né allocazioni; `needle` è già in minuscolo.
fn contains_ci(hay: &str, needle: &[char]) -> bool {
    hay.char_indices().any(|(at, _)| {
        let mut h = hay[at..].chars().flat_map(char::to_lowercase);
        needle.iter().all(|&n| h.next() == Some(n))
    })
}
