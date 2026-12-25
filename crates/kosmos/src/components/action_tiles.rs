use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::Control;
use super::{IconSource, IconTile, OnClick, TileSize, mix};
use crate::inspect::Role;
use crate::{Kosmos, Tone};

/// Tessera generatrice: tessera-icona, titolo e, se serve, un sottotitolo breve; un clic la attiva.
#[derive(IntoElement)]
pub struct ActionTile {
    id: ElementId,
    icon: IconSource,
    title: SharedString,
    subtitle: Option<SharedString>,
    series: Option<usize>,
    tone: Option<Tone>,
    on_click: Option<OnClick>,
}

impl ActionTile {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), icon: icon.into(), title: title.into(), subtitle: None, series: None, tone: None, on_click: None }
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Colore `series(i)` dell'icona.
    pub fn series(mut self, i: usize) -> Self {
        self.series = Some(i);
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.tone = Some(t);
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ActionTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let mut tile = IconTile::new(self.icon).size(TileSize::Sm);
        if let Some(i) = self.series {
            tile = tile.series(i);
        }
        if let Some(t) = self.tone {
            tile = tile.tone(t);
        }
        let title = self.title.clone();
        Control::new(self.id, self.title, Role::Button).activate(self.on_click).build(s.r_md, window, cx, move |lv, d| {
        let level = lv.hover;
        d
            .flex()
            .items_center()
            .justify_start()
            .gap(sp.s2_5)
            .min_h(s.row_h + sp.s2)
            .px(sp.s2_5)
            .min_w_0()
            .rounded(s.r_md)
            .border_1()
            .border_color(mix(p.line, p.line_strong, level))
            .bg(mix(p.raised, p.hover, level))
            .child(tile)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(div().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::MEDIUM).text_color(p.fg).text_ellipsis().line_clamp(2).child(crate::inspect::text(title)))
                    .children(self.subtitle.map(|t| div().type_style(k.theme.type_scale.small, None).text_color(p.fg3).truncate().child(crate::inspect::text(t)))),
            )
        })
    }
}

/// Colonne di una `ActionTileGrid` (default 2, mai meno di 1).
fn columns(n: usize) -> u16 {
    n.clamp(1, u16::MAX as usize) as u16
}

/// Griglia di `ActionTile` (Quiz, Ripasso…): per tessere strette dentro un pannello; per card
/// larghe e responsive c'è `CardGrid`.
#[derive(IntoElement)]
pub struct ActionTileGrid {
    cols: usize,
    tiles: Vec<ActionTile>,
}

impl ActionTileGrid {
    pub fn new() -> Self {
        Self { cols: 2, tiles: Vec::new() }
    }

    pub fn columns(mut self, n: usize) -> Self {
        self.cols = n;
        self
    }

    pub fn tile(mut self, t: ActionTile) -> Self {
        self.tiles.push(t);
        self
    }

    pub fn tiles(mut self, ts: impl IntoIterator<Item = ActionTile>) -> Self {
        self.tiles.extend(ts);
        self
    }
}

impl Default for ActionTileGrid {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for ActionTileGrid {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        div().w_full().grid().grid_cols(columns(self.cols)).gap(sp.s2).children(self.tiles)
    }
}

#[cfg(test)]
mod tests {
    use super::{ActionTile, ActionTileGrid, columns};
    use crate::IconName;

    #[test]
    fn columns_never_below_one() {
        assert_eq!(columns(0), 1);
        assert_eq!(columns(2), 2);
    }

    #[test]
    fn grid_collects_tiles_in_order() {
        let g = ActionTileGrid::new().tile(ActionTile::new("a", IconName::Copy, "A")).tiles([ActionTile::new("b", IconName::Copy, "B").subtitle("x")]);
        assert_eq!(g.tiles.len(), 2);
        assert_eq!(g.cols, 2);
    }
}
