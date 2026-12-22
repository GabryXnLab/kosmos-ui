//! Albero di [`MasterDetail`](super::MasterDetail): logica pura (appiattimento, filtro, bersaglio di rilascio, tasti)
//! senza GPUI. Il cablaggio (drag, indicatore, tastiera) sta in `master_detail_dnd`.

use std::collections::{HashMap, HashSet};

use gpui_kit::SharedString;

use super::master_detail::{ListItem, filter_items, item_hit};

// Come `TreeEvent::Move`: `into` e `before` esclusivi, entrambi `None` = coda della radice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasterDetailMove {
    pub ids: Vec<SharedString>,
    pub into: Option<SharedString>,
    pub before: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MasterDetailToggle {
    pub id: SharedString,
    pub open: bool,
}

/// Riga visibile: indice della voce, profondità, `open` (`Some` per le cartelle) e voci contenute (cartelle escluse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TreeRow {
    pub item: usize,
    pub depth: u16,
    pub open: Option<bool>,
    pub count: usize,
}

/// Dove cade un rilascio; gli indici sono di voce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropAt {
    Before(usize),
    Into(usize),
    After(usize),
    Root,
}

pub(crate) fn has_tree(items: &[ListItem]) -> bool {
    items.iter().any(|it| it.folder || it.parent.is_some())
}

/// Indice della cartella genitore di `i` (non per le intestazioni di gruppo).
pub(crate) fn parent_ix(items: &[ListItem], i: usize) -> Option<usize> {
    let it = items.get(i)?;
    let p = it.parent.as_ref().filter(|_| !it.group)?;
    items.iter().position(|c| c.folder && !c.group && c.id == *p).filter(|&c| c != i)
}

fn leaves(kids: &[Vec<usize>], items: &[ListItem], i: usize) -> usize {
    kids[i].iter().map(|&c| if items[c].folder { leaves(kids, items, c) } else { 1 }).sum()
}

struct Walk<'a> {
    items: &'a [ListItem],
    kids: Vec<Vec<usize>>,
    collapsed: &'a HashSet<SharedString>,
    q: String,
}

impl Walk<'_> {
    /// Emette la riga di `i` e il suo ramo; `false` (nulla emesso) se con la ricerca non resta niente.
    fn visit(&self, i: usize, depth: u16, inherit: bool, out: &mut Vec<TreeRow>) -> bool {
        let it = &self.items[i];
        let filtering = !self.q.is_empty();
        let start = out.len();
        out.push(TreeRow { item: i, depth, open: None, count: 0 });
        let inherit_kids = inherit || (filtering && it.folder && it.title.to_lowercase().contains(&self.q));
        let unfolded = it.folder && (filtering || !self.collapsed.contains(&it.id));
        let mut any = false;
        if unfolded {
            for &c in &self.kids[i] {
                any |= self.visit(c, depth + 1, inherit_kids, out);
            }
        }
        if filtering && !(inherit || item_hit(it, &self.q) || any) {
            out.truncate(start);
            return false;
        }
        let open = if filtering { any } else { unfolded };
        out[start] = TreeRow { item: i, depth, open: it.folder.then_some(open), count: if it.folder { leaves(&self.kids, self.items, i) } else { 0 } };
        true
    }
}

/// Righe visibili. Senza cartelle né genitori è `filter_items` (profondità 0). Con l'albero: ordine fra fratelli = ordine
/// del vettore; le cartelle in `collapsed` nascondono il ramo; con una ricerca resta una voce se corrisponde o se lo fa una
/// cartella antenata (per titolo), restano gli antenati delle voci mostrate e le cartelle si mostrano aperte. Le
/// intestazioni `group` sono radici piatte (ignorano `parent`).
pub(crate) fn visible_rows(items: &[ListItem], collapsed: &HashSet<SharedString>, query: &str) -> Vec<TreeRow> {
    if !has_tree(items) {
        return filter_items(items, query).into_iter().map(|item| TreeRow { item, depth: 0, open: None, count: 0 }).collect();
    }
    let mut kids = vec![Vec::new(); items.len()];
    let mut roots = Vec::new();
    // Come `parent_ix` per ogni voce, con una passata sola: con id doppi vale la prima cartella.
    let mut folders: HashMap<&str, usize> = HashMap::new();
    for (i, it) in items.iter().enumerate().filter(|(_, it)| it.folder && !it.group) {
        folders.entry(&it.id).or_insert(i);
    }
    for (i, it) in items.iter().enumerate() {
        let parent = it.parent.as_ref().filter(|_| !it.group).and_then(|p| folders.get(p.as_ref()).copied());
        match parent.filter(|&p| p != i) {
            Some(p) => kids[p].push(i),
            None => roots.push(i),
        }
    }
    let w = Walk { items, kids, collapsed, q: query.trim().to_lowercase() };
    let mut out = Vec::new();
    let mut group = None;
    for r in roots {
        if items[r].group {
            if w.q.is_empty() {
                out.push(TreeRow { item: r, depth: 0, open: None, count: 0 });
            } else {
                group = Some(r);
            }
            continue;
        }
        let at = out.len();
        if w.visit(r, 0, false, &mut out)
            && let Some(g) = group.take()
        {
            out.insert(at, TreeRow { item: g, depth: 0, open: None, count: 0 });
        }
    }
    out
}

/// Bersaglio per la riga `at` e la frazione verticale `frac` (0 = bordo alto) dentro di essa. Cartella: quarto alto =
/// prima, metà centrale = dentro, quarto basso = dopo; voce: metà e metà. `None` sulle intestazioni di gruppo, sulle voci
/// trascinate e sul loro ramo.
pub(crate) fn drop_target(rows: &[TreeRow], items: &[ListItem], dragged: &[usize], at: usize, frac: f32) -> Option<DropAt> {
    let row = rows.get(at)?;
    let it = &items[row.item];
    if it.group || on_dragged_branch(rows, at, dragged) {
        return None;
    }
    Some(if it.folder {
        if frac < 0.25 {
            DropAt::Before(row.item)
        } else if frac >= 0.75 {
            // Aperta con figli: la linea sul bordo basso sta fra la cartella e il primo figlio.
            match rows.get(at + 1).filter(|n| row.open == Some(true) && n.depth > row.depth) {
                Some(first) => DropAt::Before(first.item),
                None => DropAt::After(row.item),
            }
        } else {
            DropAt::Into(row.item)
        }
    } else if frac < 0.5 {
        DropAt::Before(row.item)
    } else {
        DropAt::After(row.item)
    })
}

/// La riga o uno dei suoi antenati visibili è fra i trascinati.
fn on_dragged_branch(rows: &[TreeRow], at: usize, dragged: &[usize]) -> bool {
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

/// Traduce un rilascio in spostamento. «Dopo» una voce = prima del fratello successivo (stesso genitore, ordine del
/// vettore, escluse le voci mosse), o in coda al genitore (alla radice se non ne ha) se non ce n'è.
pub(crate) fn move_for(items: &[ListItem], ids: Vec<SharedString>, to: DropAt) -> MasterDetailMove {
    let (into, before) = match to {
        DropAt::Root => (None, None),
        DropAt::Into(i) => (Some(items[i].id.clone()), None),
        DropAt::Before(i) => (None, Some(items[i].id.clone())),
        DropAt::After(i) => {
            let it = &items[i];
            match items[i + 1..].iter().find(|n| n.parent == it.parent && !n.group && !ids.contains(&n.id)) {
                Some(n) => (None, Some(n.id.clone())),
                None => (it.parent.clone().filter(|p| items.iter().any(|t| &t.id == p)), None),
            }
        }
    };
    MasterDetailMove { ids, into, before }
}

impl MasterDetailMove {
    // Nulla se il bersaglio sta nelle voci mosse o nel loro ramo.
    /// Applica lo spostamento al vettore delle voci.
    pub fn apply(&self, items: &mut Vec<ListItem>) {
        let mv = self;
        let pos = |items: &[ListItem], id: &SharedString| items.iter().position(|it| it.id == *id);
        let moved: Vec<usize> = mv.ids.iter().filter_map(|id| pos(items, id)).filter(|&i| !items[i].group).collect();
        for target in [&mv.into, &mv.before].into_iter().flatten() {
            let mut cur = pos(items, target);
            for _ in 0..=items.len() {
                let Some(c) = cur else { break };
                if moved.contains(&c) {
                    return;
                }
                cur = parent_ix(items, c);
            }
        }
        let parent = match (&mv.into, &mv.before) {
            (Some(p), _) => Some(p.clone()),
            (None, Some(b)) => pos(items, b).and_then(|i| items[i].parent.clone()),
            _ => None,
        };
        let mut taken: Vec<ListItem> = Vec::new();
        for id in &mv.ids {
            if let Some(i) = items.iter().position(|it| it.id == *id && !it.group) {
                taken.push(items.remove(i));
            }
        }
        for it in &mut taken {
            it.parent = parent.clone();
        }
        let at = mv.before.as_ref().and_then(|b| pos(items, b)).unwrap_or(items.len());
        items.splice(at..at, taken);
    }
}

/// Riga (indice in `rows`) della cartella chiusa in cui lo spostamento `mv` mette le voci: va aperta, o le voci spariscono.
pub(crate) fn closed_target(rows: &[TreeRow], items: &[ListItem], mv: &MasterDetailMove) -> Option<usize> {
    let id = mv.into.as_ref()?;
    rows.iter().position(|r| &items[r.item].id == id && r.open == Some(false))
}

/// Esito di un tasto di navigazione sull'albero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NavKey {
    Cursor(usize),
    Toggle(usize, bool),
}

/// ← e → con il cursore su `cur` (indice di voce). ← su cartella aperta la chiude, altrimenti va al genitore; → su
/// cartella chiusa la apre, su aperta va al primo figlio.
pub(crate) fn horizontal(rows: &[TreeRow], items: &[ListItem], cur: usize, right: bool) -> Option<NavKey> {
    let at = rows.iter().position(|r| r.item == cur)?;
    let open = rows[at].open;
    if right {
        return match open? {
            false => Some(NavKey::Toggle(cur, true)),
            true => rows.get(at + 1).filter(|n| n.depth > rows[at].depth).map(|n| NavKey::Cursor(n.item)),
        };
    }
    if open == Some(true) {
        return Some(NavKey::Toggle(cur, false));
    }
    parent_ix(items, cur).map(NavKey::Cursor)
}

/// Direzione di Alt+freccia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shift {
    Up,
    Down,
    Out,
    In,
}

/// Alt+freccia sulle voci `moved` (indici di voce): spostamento relativo ai fratelli visibili. `None` ai bordi.
pub(crate) fn key_move(rows: &[TreeRow], items: &[ListItem], moved: &[usize], dir: Shift) -> Option<MasterDetailMove> {
    let pos: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| moved.contains(&r.item)).map(|(p, _)| p).collect();
    let (&first, &last) = (pos.first()?, pos.last()?);
    let ids: Vec<SharedString> = pos.iter().map(|&p| items[rows[p].item].id.clone()).collect();
    let anchor = &items[rows[first].item];
    let sibling = |r: &&TreeRow| !items[r.item].group && items[r.item].parent == anchor.parent && !moved.contains(&r.item);
    let prev = || rows[..first].iter().rev().find(sibling).map(|r| r.item);
    match dir {
        Shift::Up => Some(move_for(items, ids, DropAt::Before(prev()?))),
        Shift::Down => Some(move_for(items, ids, DropAt::After(rows[last + 1..].iter().find(sibling)?.item))),
        Shift::Out => Some(move_for(items, ids, DropAt::After(parent_ix(items, rows[first].item)?))),
        Shift::In => prev().filter(|&s| items[s].folder).map(|s| move_for(items, ids, DropAt::Into(s))),
    }
}
