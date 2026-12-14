//! Logica pura del launcher: ricerca, filtri, conteggi, sezioni e navigazione da tastiera sulla griglia.

use gpui_kit::{Hsla, SharedString};

use crate::overlays::{fuzzy_score, substring_score};
use crate::{IconTile, Palette, Tone};

/// Tinta di una categoria: un colore di serie o un tono semantico.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Series(usize),
    Tone(Tone),
}

impl Tint {
    pub fn color(self, p: &Palette) -> Hsla {
        match self {
            Tint::Series(i) => p.series(i),
            Tint::Tone(t) => t.color(p),
        }
    }

    pub fn tile(self, icon: crate::IconSource) -> IconTile {
        match self {
            Tint::Series(i) => IconTile::new(icon).series(i),
            Tint::Tone(t) => IconTile::new(icon).tone(t),
        }
    }
}

/// Categoria di strumenti: sezione, chip di filtro e tinta delle sue card (di default `series(posizione)`; con
/// [`ToolCategory::tint`] o [`ToolCategory::tone`] la sceglie l'app). L'ordine delle categorie è quello dato.
#[derive(Clone, Debug)]
pub struct ToolCategory {
    pub id: SharedString,
    pub name: SharedString,
    /// Una riga accanto al titolo della sezione.
    pub description: SharedString,
    pub icon: crate::IconSource,
    pub tint: Option<Tint>,
}

impl ToolCategory {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>, icon: impl Into<crate::IconSource>) -> Self {
        Self { id: id.into(), name: name.into(), description: SharedString::default(), icon: icon.into(), tint: None }
    }

    /// Una riga accanto al titolo della sezione, prima del filetto.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = d.into();
        self
    }

    /// Tinta dal colore di serie `i` invece che dalla posizione.
    pub fn tint(mut self, i: usize) -> Self {
        self.tint = Some(Tint::Series(i));
        self
    }

    /// Tinta da un tono semantico.
    pub fn tone(mut self, t: Tone) -> Self {
        self.tint = Some(Tint::Tone(t));
        self
    }
}

/// Uno strumento del launcher. `category` è l'`id` di una [`ToolCategory`].
#[derive(Clone, Debug)]
pub struct ToolEntry {
    pub id: SharedString,
    pub name: SharedString,
    pub summary: SharedString,
    /// Esempio d'uso in monospazio.
    pub example: SharedString,
    pub category: SharedString,
    pub icon: crate::IconSource,
}

impl ToolEntry {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        category: impl Into<SharedString>,
        icon: impl Into<crate::IconSource>,
    ) -> Self {
        Self { id: id.into(), name: name.into(), summary: SharedString::default(), example: SharedString::default(), category: category.into(), icon: icon.into() }
    }

    pub fn summary(mut self, s: impl Into<SharedString>) -> Self {
        self.summary = s.into();
        self
    }

    pub fn example(mut self, e: impl Into<SharedString>) -> Self {
        self.example = e.into();
        self
    }
}

/// Punteggio di uno strumento per `query`: sul nome vale la sottosequenza sfocata (pesa il doppio); su descrizione,
/// categoria ed esempio serve la sottostringa contigua, perché su frasi lunghe una sottosequenza corrisponde a quasi
/// tutto («der» in «Urti»). `None` = non corrisponde; query vuota = `Some(0)`.
pub fn tool_score(t: &ToolEntry, category_name: &str, query: &str) -> Option<u32> {
    let name = fuzzy_score(query, &t.name).map(|s| s * 2);
    let others = [t.summary.as_ref(), category_name, t.example.as_ref()].into_iter().filter_map(|f| substring_score(query, f)).max();
    name.max(others)
}

fn category_name<'a>(cats: &'a [ToolCategory], id: &str) -> &'a str {
    cats.iter().find(|c| c.id == id).map_or("", |c| c.name.as_ref())
}

/// Indici degli strumenti che passano ricerca e categoria. Con una ricerca: dal punteggio più alto, a pari punteggio
/// nell'ordine dato; senza: nell'ordine dato.
pub fn filter_tools(tools: &[ToolEntry], cats: &[ToolCategory], query: &str, category: Option<&str>) -> Vec<usize> {
    let mut hits: Vec<(usize, u32)> = tools
        .iter()
        .enumerate()
        .filter(|(_, t)| category.is_none_or(|c| t.category == c))
        .filter_map(|(i, t)| tool_score(t, category_name(cats, &t.category), query).map(|s| (i, s)))
        .collect();
    if !query.trim().is_empty() {
        hits.sort_by_key(|&(_, score)| std::cmp::Reverse(score));
    }
    hits.into_iter().map(|(i, _)| i).collect()
}

/// Il filtro di categoria dopo un cambio di catalogo: stessa categoria (per id) nella nuova lista, `None` se non c'è più.
pub fn remap_category(old: &[ToolCategory], new: &[ToolCategory], selected: Option<usize>) -> Option<usize> {
    let id = &old.get(selected?)?.id;
    new.iter().position(|c| &c.id == id)
}

/// Conteggi dei chip: totale e uno per categoria (nell'ordine di `cats`), calcolati sulla sola ricerca.
pub fn chip_counts(tools: &[ToolEntry], cats: &[ToolCategory], query: &str) -> (usize, Vec<usize>) {
    let hits = filter_tools(tools, cats, query, None);
    let per = cats.iter().map(|c| hits.iter().filter(|&&i| tools[i].category == c.id).count()).collect();
    (hits.len(), per)
}

/// Che cosa contiene una sezione della pagina.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridSectionKind {
    Recent,
    Favorites,
    /// Posizione della categoria in `cats`.
    Category(usize),
    /// Risultati di una ricerca, in ordine di pertinenza.
    Results,
}

/// Sezione da disegnare: `items` sono indici in `tools`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridSection {
    pub kind: GridSectionKind,
    pub items: Vec<usize>,
}

fn position_of(tools: &[ToolEntry], ids: &[SharedString]) -> Vec<usize> {
    ids.iter().filter_map(|id| tools.iter().position(|t| t.id == *id)).collect()
}

/// Sezioni della pagina. Senza ricerca né filtro: Recenti e Preferiti (come Recenti, mancano se vuoti) e una sezione per
/// categoria non vuota. Con un filtro di categoria: la sola categoria. Con una ricerca: i soli risultati.
/// Con `empty_favorites` la sezione Preferiti c'è anche vuota (lo slot «aggiungi»).
pub fn build_sections(
    tools: &[ToolEntry],
    cats: &[ToolCategory],
    query: &str,
    category: Option<&str>,
    recents: &[SharedString],
    favorites: &[SharedString],
    empty_favorites: bool,
) -> Vec<GridSection> {
    if !query.trim().is_empty() {
        let items = filter_tools(tools, cats, query, category);
        return if items.is_empty() { Vec::new() } else { vec![GridSection { kind: GridSectionKind::Results, items }] };
    }
    let mut out = Vec::new();
    if category.is_none() {
        let rec = position_of(tools, recents);
        if !rec.is_empty() {
            out.push(GridSection { kind: GridSectionKind::Recent, items: rec });
        }
        let fav = position_of(tools, favorites);
        if !fav.is_empty() || empty_favorites {
            out.push(GridSection { kind: GridSectionKind::Favorites, items: fav });
        }
    }
    for (ci, c) in cats.iter().enumerate().filter(|(_, c)| category.is_none_or(|f| c.id == f)) {
        let items: Vec<usize> = tools.iter().enumerate().filter(|(_, t)| t.category == c.id).map(|(i, _)| i).collect();
        if !items.is_empty() {
            out.push(GridSection { kind: GridSectionKind::Category(ci), items });
        }
    }
    out
}

/// Colonne di una sezione: le card piene seguono `card_min_w`, quelle compatte di Recenti e Preferiti sono 4 da `wide`
/// in su, 2 da `narrow`, una sotto.
pub fn section_cols(kind: GridSectionKind, full_cols: usize, width: f32, narrow: f32, wide: f32) -> usize {
    match kind {
        GridSectionKind::Recent | GridSectionKind::Favorites => {
            if width >= wide {
                4
            } else if width >= narrow {
                2
            } else {
                1
            }
        }
        _ => full_cols,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Left,
    Right,
    Up,
    Down,
}

/// Posizione nella pagina: (sezione, indice nella sezione).
pub type Pos = (usize, usize);

/// Sposta la posizione di un passo. `shape` = (numero di card, colonne) per sezione. Destra e sinistra scorrono le card
/// e passano alla sezione vicina; su e giù restano nella stessa colonna (nell'ultima riga incompleta, sull'ultima card).
/// Agli estremi della pagina la posizione non cambia; le sezioni vuote si saltano.
pub fn navigate(shape: &[(usize, usize)], from: Pos, key: Nav) -> Pos {
    let ok = |s: usize| shape.get(s).is_some_and(|&(n, _)| n > 0);
    let (s, i) = from;
    let Some(&(n, cols)) = shape.get(s).filter(|&&(n, _)| i < n) else {
        return (0..shape.len()).find(|&s| ok(s)).map_or(from, |s| (s, 0));
    };
    let cols = cols.max(1);
    match key {
        Nav::Right if i + 1 < n => (s, i + 1),
        Nav::Right => (s + 1..shape.len()).find(|&t| ok(t)).map_or(from, |t| (t, 0)),
        Nav::Left if i > 0 => (s, i - 1),
        Nav::Left => (0..s).rev().find(|&t| ok(t)).map_or(from, |t| (t, shape[t].0 - 1)),
        Nav::Down if i + cols < n => (s, i + cols),
        Nav::Down => {
            let col = i % cols;
            (s + 1..shape.len()).find(|&t| ok(t)).map_or(from, |t| (t, col.min(shape[t].0 - 1)))
        }
        Nav::Up if i >= cols => (s, i - cols),
        Nav::Up => {
            let col = i % cols;
            (0..s).rev().find(|&t| ok(t)).map_or(from, |t| {
                let (m, c) = (shape[t].0, shape[t].1.max(1));
                let last_row = (m - 1) / c * c;
                (t, (last_row + col).min(m - 1))
            })
        }
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;

#[cfg(test)]
mod tint_tests {
    use super::*;

    #[test]
    fn category_tint_is_optional_and_explicit() {
        let c = ToolCategory::new("a", "A", crate::IconName::Star);
        assert_eq!(c.tint, None);
        assert_eq!(c.clone().tint(3).tint, Some(Tint::Series(3)));
        assert_eq!(c.tone(Tone::Highlight).tint, Some(Tint::Tone(Tone::Highlight)));
    }
}
