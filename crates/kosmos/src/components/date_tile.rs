use crate::tokens::mix;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::icon_tile::TileColor;
use super::TileSize;
use crate::{Kosmos, Space, Tone, TypeStyled};

/// Tessera data tinta: mese breve in maiuscolo sopra e giorno grande sotto, su tinta tenue di un colore di serie o
/// di un tono, con bordo di 1 px al 20% (la sorella data di [`IconTile`](super::IconTile): stessi raggi e stesse taglie).
/// Le stringhe arrivano dal chiamante: non calcola date. Nello slot iniziale di `ListRow`: `.leading(DateTile::new("dic", "9"))`.
#[derive(IntoElement)]
pub struct DateTile {
    month: SharedString,
    day: SharedString,
    color: TileColor,
    size: TileSize,
}

impl DateTile {
    pub fn new(month: impl Into<SharedString>, day: impl Into<SharedString>) -> Self {
        Self { month: month.into(), day: day.into(), color: TileColor::Tone(Tone::Accent), size: TileSize::Md }
    }

    /// Colore `p.series(i)` (il colore della materia o della serie dell'elenco).
    pub fn series(mut self, i: usize) -> Self {
        self.color = TileColor::Series(i);
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.color = TileColor::Tone(t);
        self
    }

    /// Taglia del riquadro; default `Md` (46 × 50 px).
    pub fn size(mut self, s: TileSize) -> Self {
        self.size = s;
        self
    }

    /// Larghezza e altezza: il lato di `IconTile` più `s1_5` e più `s2_5` (Md = 46 × 50).
    pub fn dims(size: TileSize, sp: &Space) -> (Pixels, Pixels) {
        (size.side() + sp.s1_5, size.side() + sp.s2_5)
    }
}

impl RenderOnce for DateTile {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let c = self.color.resolve(&p);
        let (w, h) = Self::dims(self.size, &sp);
        let t = k.theme.type_scale;
        let (month, day) = match self.size {
            TileSize::Xs | TileSize::Sm => (t.eyebrow, t.small),
            TileSize::Md => (t.eyebrow, t.title),
            TileSize::Lg => (t.small, t.heading),
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(sp.s0_5)
            .w(w)
            .h(h)
            .rounded(k.theme.shape.tile_radius[self.size as usize])
            .bg(p.soft(c))
            .border_1()
            .border_color(mix(p.surface, c, 0.20))
            .text_color(c)
            .child(div().type_style(month, None).line_height(relative(1.)).child(self.month.to_uppercase()))
            .child(div().type_style(day, None).line_height(relative(1.)).font_weight(FontWeight::SEMIBOLD).tabular().child(self.day))
    }
}

#[cfg(test)]
mod tests {
    use super::DateTile;
    use crate::{Space, TileSize};
    use gpui_kit::px;

    #[test]
    fn md_is_46_by_50_and_grows_with_the_size() {
        assert_eq!(DateTile::dims(TileSize::Md, &Space::comfortable()), (px(46.), px(50.)));
        let w = TileSize::ALL.map(|s| DateTile::dims(s, &Space::comfortable()).0);
        assert!(w.windows(2).all(|p| p[0] < p[1]));
    }
}
