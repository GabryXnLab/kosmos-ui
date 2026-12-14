use crate::tokens::mix;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{IconSource, TypeStyled, icon};
use crate::{Kosmos, Palette, Tone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TileColor {
    Series(usize),
    Tone(Tone),
}

impl TileColor {
    pub(super) fn resolve(self, p: &Palette) -> Hsla {
        match self {
            TileColor::Series(i) => p.series(i),
            TileColor::Tone(t) => t.color(p),
        }
    }
}

/// Taglia di un [`IconTile`]: lato, raggio (dal tema) e icona fissati dal linguaggio visivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TileSize {
    /// 24 px: inline in breadcrumb, chip di citazione, intestazioni di blocchi secondari, righe compatte.
    Xs,
    /// 32 px: accanto all'etichetta di una `MetricTile`, voci della palette dei comandi.
    Sm,
    /// 40 px (predefinita): righe di `ListRow`, card degli strumenti, intestazione di un banco di lavoro.
    #[default]
    Md,
    /// 52 px: card di categoria, stati vuoto ed errore.
    Lg,
}

impl TileSize {
    pub const ALL: [TileSize; 4] = [TileSize::Xs, TileSize::Sm, TileSize::Md, TileSize::Lg];

    /// Lato del riquadro.
    pub fn side(self) -> Pixels {
        px([24., 32., 40., 52.][self.index()])
    }

    /// Lato dell'icona.
    pub fn icon(self) -> Pixels {
        px([14., 16., 20., 26.][self.index()])
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Riquadro arrotondato con un'icona su tinta tenue di un colore di serie o di un tono (materie, fonti, categorie),
/// con bordo di 1 px al 20% del colore.
#[derive(IntoElement)]
pub struct IconTile {
    name: Option<IconSource>,
    letter: Option<SharedString>,
    color: TileColor,
    size: TileSize,
}

impl IconTile {
    pub fn new(name: impl Into<IconSource>) -> Self {
        Self { name: Some(name.into()), letter: None, color: TileColor::Tone(Tone::Accent), size: TileSize::default() }
    }

    /// Riquadro con l'iniziale (maiuscola, la prima lettera del testo) al posto dell'icona, negli stessi colori e taglie;
    /// `.series(i)` o `.tone(t)` come per l'icona. Per card di sorgenti o app senza un'icona propria.
    pub fn letter(text: impl Into<SharedString>) -> Self {
        let t: SharedString = text.into();
        let initial: String = t.chars().next().into_iter().flat_map(char::to_uppercase).collect();
        Self { name: None, letter: Some(initial.into()), color: TileColor::Tone(Tone::Accent), size: TileSize::default() }
    }

    /// Colore `p.series(i)`: indici diversi danno colori diversi (si riavvolge oltre l'ultima serie).
    pub fn series(mut self, i: usize) -> Self {
        self.color = TileColor::Series(i);
        self
    }

    pub fn tone(mut self, t: Tone) -> Self {
        self.color = TileColor::Tone(t);
        self
    }

    /// Taglia del riquadro; default `Md`.
    pub fn size(mut self, s: TileSize) -> Self {
        self.size = s;
        self
    }
}

impl RenderOnce for IconTile {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let c = self.color.resolve(&p);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(self.size.side())
            .rounded(k.theme.shape.tile_radius[self.size as usize])
            .bg(p.soft(c))
            .border_1()
            .border_color(if k.high_contrast { c } else { mix(p.surface, c, 0.20) })
            .when_some(self.name, |d, n| d.child(icon(n).size(self.size.icon()).color(c)))
            .when_some(self.letter, |d, l| d.text_fit(self.size.icon()).line_height(self.size.icon()).font_weight(k.theme.controls.strong_weight).text_color(c).child(l))
    }
}

#[cfg(test)]
mod tests {
    use super::{TileColor, TileSize};
    use crate::{Tone, presets};
    use gpui_kit::px;

    #[test]
    fn series_and_tone_resolve_from_palette() {
        let p = *presets::athena().palette(true);
        assert_eq!(TileColor::Series(1).resolve(&p), p.series(1));
        assert_ne!(TileColor::Series(0).resolve(&p), TileColor::Series(1).resolve(&p));
        assert_eq!(TileColor::Tone(Tone::Ok).resolve(&p), p.ok);
    }

    #[test]
    fn letter_keeps_the_uppercase_initial_only() {
        for (t, want) in [("gnome", "G"), ("Iris", "I"), ("élan", "É"), ("", "")] {
            assert_eq!(super::IconTile::letter(t).letter.as_deref(), Some(want), "{t:?}");
        }
        assert!(super::IconTile::letter("k").name.is_none());
    }

    #[test]
    fn sizes_follow_the_language() {
        assert_eq!(TileSize::ALL.map(|s| s.side()), [px(24.), px(32.), px(40.), px(52.)]);
        assert_eq!(TileSize::ALL.map(|s| s.icon()), [px(14.), px(16.), px(20.), px(26.)]);
        assert_eq!(presets::athena().shape.tile_radius, [px(7.), px(10.), px(12.), px(16.)]);
        assert_eq!(presets::riftgate_mono().shape.tile_radius, [px(4.), px(5.), px(6.), px(8.)]);
    }
}
