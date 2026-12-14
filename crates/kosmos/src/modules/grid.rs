use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layout::{available_width, grid_columns};
use super::measure::container_width;
use crate::{Card, EmptyState, Kosmos, Level, Stagger};

/// Griglia di card uniformi: le colonne vengono dalla larghezza (`Shape::card_min_w`), le righe hanno altezza
/// comune. Senza elementi mostra lo stato vuoto.
#[derive(IntoElement)]
pub struct CardGrid {
    id: SharedString,
    items: Vec<(AnyElement, bool)>,
    empty: Option<EmptyState>,
    level: Level,
}

impl CardGrid {
    pub fn new() -> Self {
        Self { id: "card-grid".into(), items: Vec::new(), empty: None, level: Level::Surface }
    }

    /// Identità della griglia per l'ingresso a cascata e la misura: unica quando una pagina ne ha più d'una.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = id.into();
        self
    }

    /// Contenuto di una card; la card (superficie, raggio, ombra, margini) la mette la griglia.
    pub fn item(mut self, content: impl IntoElement) -> Self {
        self.items.push((content.into_any_element(), false));
        self
    }

    /// Cella grezza: l'elemento occupa la cella così com'è, senza la card della griglia (ha già la sua superficie).
    pub fn raw(mut self, content: impl IntoElement) -> Self {
        self.items.push((content.into_any_element(), true));
        self
    }

    pub fn items<E: IntoElement>(mut self, contents: impl IntoIterator<Item = E>) -> Self {
        self.items.extend(contents.into_iter().map(|c| (c.into_any_element(), false)));
        self
    }

    /// Livello delle card: `Level::Raised` quando la griglia sta dentro un'altra card (altrimenti, in chiaro, bianco su bianco).
    pub fn level(mut self, l: Level) -> Self {
        self.level = l;
        self
    }

    /// Stato vuoto personalizzato; senza, «Niente da mostrare».
    pub fn empty(mut self, e: EmptyState) -> Self {
        self.empty = Some(e);
        self
    }
}

impl Default for CardGrid {
    fn default() -> Self {
        Self::new()
    }
}

/// Riga di tile (di norma `MetricTile`, o card di statistica) che dividono in parti uguali tutta la larghezza
/// disponibile: nessun vuoto a destra con 2-5 tile.
#[derive(IntoElement, Default)]
pub struct MetricRow {
    tiles: Vec<AnyElement>,
}

impl MetricRow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tile(mut self, tile: impl IntoElement) -> Self {
        self.tiles.push(tile.into_any_element());
        self
    }

    pub fn tiles<E: IntoElement>(mut self, tiles: impl IntoIterator<Item = E>) -> Self {
        self.tiles.extend(tiles.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for MetricRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        div().flex().gap(sp.s4).items_stretch().w_full().children(
            self.tiles.into_iter().map(|t| div().flex().flex_col().flex_1().min_w_0().child(t)),
        )
    }
}

impl RenderOnce for CardGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (s, sp) = (Kosmos::get(cx).theme.shape, Kosmos::get(cx).theme.space);
        if self.items.is_empty() {
            return div().flex().flex_col().child(self.empty.unwrap_or_else(|| EmptyState::new(crate::labels::Labels::get(cx).common.nothing_to_show.clone()))).into_any_element();
        }
        // Gap di riga e colonna uguali.
        let gap = sp.s4;
        let level = self.level;
        let fallback = available_width(window, cx);
        let (width, sonda) = container_width(&ElementId::Name(self.id.clone()), window, cx, fallback);
        let cols = grid_columns(width, s.card_min_w, gap);
        // Colonne `minmax(0, 1fr)`: larghezze uguali per costruzione, anche nell'ultima riga incompleta.
        div()
            .relative()
            .w_full()
            .grid()
            .grid_cols(cols.min(u16::MAX as usize) as u16)
            .gap(sp.s4)
            .child(sonda)
            .children(self.items.into_iter().enumerate().map(|(i, (c, raw))| {
                let cell = if raw { div().flex().flex_col().flex_1().min_w_0().child(c).into_any_element() } else { Card::new().level(level).flex_1().child(c).into_any_element() };
                Stagger::new(self.id.clone(), i).child(cell)
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::div;

    use super::{CardGrid, MetricRow};

    #[test]
    fn card_grid_marks_raw_cells() {
        let g = CardGrid::new().item(div()).raw(div()).items([div()]);
        assert_eq!(g.items.iter().map(|i| i.1).collect::<Vec<_>>(), [false, true, false]);
    }

    #[test]
    fn metric_row_collects_tiles_in_order() {
        let r = MetricRow::new().tile(div()).tiles([div(), div()]);
        assert_eq!(r.tiles.len(), 3);
    }
}
