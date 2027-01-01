//! I tocchi messi a mano: gpui tiene hitbox e listener `pub(crate)`, quindi a finestra aperta l'ispettore non li vede e
//! si cercano nel sorgente. Il «blocco dell'elemento» è la sola catena di metodi che contiene la chiamata, risalendo fino
//! a `;`, `,`, `=`, una parentesi aperta o la fine di un blocco. È esente se la catena stessa (non i suoi argomenti) ha
//! `.probe(` o parte da un componente Kosmos, o se la riga della chiamata o quella sopra ha `// tocco: <motivo>`.
//!
//! Restano scoperti: un tocco aggiunto da una macro o da una funzione d'appoggio fuori dalle cartelle di viste; un
//! elemento interattivo di gpui-component (nessun `on_*` nel sorgente); un tipo dell'app omonimo di un componente; un
//! `.probe(` che dichiara il nodo senza `interactive`. Danno invece una segnalazione in più, da motivare: il tocco in una
//! closure (`.when(x, |d| d.on_click(f))`) e quello su un elemento tenuto in una variabile.

/// I componenti Kosmos con un `on_*` di tocco: il nodo dell'ispettore lo dichiarano loro (un test li tiene allineati).
pub const TOUCH_COMPONENTS: [&str; 23] = [
    "ActionTile", "ActivityPill", "AppIcon", "Breadcrumb", "Button", "Card", "Checkbox", "DialogAction", "DockItem", "IconButton", "LegendChip", "Link",
    "ListRow", "MenuItemSpec", "MessageAction", "NavItem", "Notification", "OutputRow", "PadKey", "Pill", "SwipeAction", "Switch", "ThemeToggle",
];

/// Marcatore dell'eccezione; `code_lines` tiene le righe di commento che lo portano.
pub(super) const EXCUSE: &str = "// tocco:";

/// Le righe (da 1) con un tocco a mano non esente, una voce per chiamata; il modulo di test in coda non conta.
pub fn touch_lines(text: &str) -> Vec<usize> {
    let code = mask(text);
    let b = code.as_bytes();
    let raw: Vec<&str> = text.lines().collect();
    let end = test_module_start(&raw);
    let mut out = Vec::new();
    for (dot, _) in code.match_indices('.') {
        let name: String = code[dot + 1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        let touch = name == "on_click" || ["on_mouse_", "on_any_mouse_", "on_touch", "on_scroll"].iter().any(|p| name.starts_with(p));
        let after = b.get(dot + 1 + name.len());
        if !touch || !matches!(after, Some(b'(' | b':')) {
            continue;
        }
        let line = code[..dot].matches('\n').count();
        if line >= end || excused(&raw, line) {
            continue;
        }
        let chain = &code[chain_start(b, dot)..chain_end(b, dot)];
        if !top_level(chain).contains(".probe(") && !from_component(chain) {
            out.push(line + 1);
        }
    }
    out
}

fn excused(raw: &[&str], line: usize) -> bool {
    [Some(line), line.checked_sub(1)].into_iter().flatten().any(|n| {
        raw.get(n).and_then(|l| l.split_once(EXCUSE)).is_some_and(|(_, why)| !why.trim().is_empty())
    })
}

fn test_module_start(raw: &[&str]) -> usize {
    (0..raw.len())
        .find(|&n| raw[n].trim().starts_with("#[cfg(test)]") && super::rules::opens_module(raw.get(n + 1).copied().unwrap_or_default()))
        .unwrap_or(raw.len())
}

/// `}` che chiude un blocco e non continua la catena.
fn ends_block(b: &[u8], close: usize) -> bool {
    b[close] == b'}' && !matches!(b[close + 1..].iter().find(|c| !c.is_ascii_whitespace()), Some(b'.' | b')' | b'?'))
}

fn chain_start(b: &[u8], from: usize) -> usize {
    let mut depth = 0usize;
    for i in (0..from).rev() {
        match b[i] {
            b'}' if depth == 0 && ends_block(b, i) => return i + 1,
            b')' | b']' | b'}' => depth += 1,
            b'(' | b'[' | b'{' if depth == 0 => return i + 1,
            b'(' | b'[' | b'{' => depth -= 1,
            b';' | b',' | b'=' if depth == 0 => return i + 1,
            _ => {}
        }
    }
    0
}

fn chain_end(b: &[u8], from: usize) -> usize {
    let mut depth = 0usize;
    for i in from..b.len() {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => return i,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 && ends_block(b, i) {
                    return i + 1;
                }
            }
            b';' | b',' if depth == 0 => return i,
            _ => {}
        }
    }
    b.len()
}

/// La catena senza il contenuto delle parentesi: i figli e le closure non esentano il padre.
fn top_level(chain: &str) -> String {
    let mut depth = 0usize;
    let mut out = String::new();
    for c in chain.chars() {
        if matches!(c, ')' | ']' | '}') {
            depth = depth.saturating_sub(1);
        }
        if depth == 0 {
            out.push(c);
        }
        if matches!(c, '(' | '[' | '{') {
            depth += 1;
        }
    }
    out
}

/// La catena parte da `Componente::…` (anche con il percorso davanti).
fn from_component(chain: &str) -> bool {
    let head = chain.trim_start_matches(|c: char| !(c.is_alphanumeric() || c == '_' || c == '|'));
    let head = head.strip_prefix('|').and_then(|h| h.split_once('|')).map_or(head, |(_, body)| body.trim_start());
    let head = ["return ", "else "].iter().find_map(|k| head.strip_prefix(k)).unwrap_or(head);
    let path: &str = head.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':')).next().unwrap_or_default();
    path.contains("::") && path.split("::").any(|s| TOUCH_COMPONENTS.contains(&s))
}

/// Il sorgente con commenti e contenuto di stringhe e caratteri sostituiti da spazi (le righe restano): così parentesi e
/// nomi si leggono solo nel codice.
fn mask(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    while i < c.len() {
        let skip_to = if c[i] == '/' && at(i + 1) == '/' {
            (i..c.len()).find(|&j| c[j] == '\n').unwrap_or(c.len())
        } else if c[i] == '/' && at(i + 1) == '*' {
            (i + 2..c.len()).find(|&j| c[j] == '*' && at(j + 1) == '/').map_or(c.len(), |j| j + 2)
        } else if c[i] == 'r' && matches!(at(i + 1), '"' | '#') {
            let hashes = (i + 1..c.len()).take_while(|&j| c[j] == '#').count();
            if at(i + 1 + hashes) == '"' {
                (i + 2 + hashes..c.len()).find(|&j| c[j] == '"' && (1..=hashes).all(|k| at(j + k) == '#')).map_or(c.len(), |j| j + 1 + hashes)
            } else {
                i
            }
        } else if c[i] == '"' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            (j + 1).min(c.len())
        } else if c[i] == '\'' && (at(i + 1) == '\\' || at(i + 2) == '\'') {
            (i + 3..c.len()).find(|&j| c[j - 1] == '\'').unwrap_or(c.len())
        } else {
            i
        };
        if skip_to > i {
            out.extend(c[i..skip_to].iter().map(|&x| if x == '\n' { '\n' } else { ' ' }));
            i = skip_to;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}
