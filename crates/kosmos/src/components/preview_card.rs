use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Button, ButtonSize, IconSource, IconTile, TileSize};
use crate::{Kosmos, TypeStyled};

/// Larghezza della scheda d'anteprima.
pub const PREVIEW_W: f32 = 348.;
/// Altezza dell'anteprima grafica dentro la scheda.
const THUMB_H: Pixels = px(84.);

/// Estratto di al più `max` caratteri: taglia sull'ultimo spazio e aggiunge «…»; il testo corto resta com'è.
/// Gli a capo e gli spazi multipli diventano uno spazio solo.
pub fn excerpt(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let cut: String = flat.chars().take(max).collect();
    // taglia sull'ultimo spazio, salvo che la prima parola sia lunga quanto tutto l'estratto
    let head = match cut.rfind(' ') {
        Some(i) if i > 0 => &cut[..i],
        _ => &cut,
    };
    format!("{}…", head.trim_end_matches([' ', ',', ';', ':', '.']))
}

/// Contenuto della scheda d'anteprima al passaggio (un oggetto del vault, una voce del grafo): intestazione con
/// tessera del tipo, titolo e sottotitolo (percorso, tipo), poi una miniatura data dall'app (grafico, formula,
/// disegnata dal motore), un estratto di testo e le azioni. Va dentro una [`crate::HoverCard`], che la mette
/// sulla `OverlayCard` e gestisce ritardo e chiusura.
#[derive(IntoElement)]
pub struct PreviewCard {
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<IconSource>,
    series: usize,
    trailing: Option<AnyElement>,
    thumb: Option<AnyElement>,
    excerpt: Option<SharedString>,
    actions: Vec<Button>,
}

impl PreviewCard {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), subtitle: None, icon: None, series: 0, trailing: None, thumb: None, excerpt: None, actions: Vec::new() }
    }

    /// Tipo e percorso sotto il titolo.
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Icona del tipo, nella tessera a sinistra del titolo; `series` ne sceglie il colore.
    pub fn icon(mut self, i: impl Into<IconSource>, series: usize) -> Self {
        self.icon = Some(i.into());
        self.series = series;
        self
    }

    /// Elemento a destra dell'intestazione (un anello di padronanza, un `Pill`).
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }

    /// Miniatura (84 px d'altezza) disegnata dall'app: grafico, formula, scena.
    pub fn thumb(mut self, el: impl IntoElement) -> Self {
        self.thumb = Some(el.into_any_element());
        self
    }

    /// Estratto di testo, al più tre righe (taglialo prima con [`excerpt`]).
    pub fn excerpt(mut self, t: impl Into<SharedString>) -> Self {
        self.excerpt = Some(t.into());
        self
    }

    /// Azione in fondo alla scheda (bottoni piccoli, in fila).
    pub fn action(mut self, b: Button) -> Self {
        self.actions.push(b);
        self
    }
}

impl RenderOnce for PreviewCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, scale) = (*k.palette(), k.theme.shape, k.theme.type_scale);
        let head = div()
            .flex()
            .items_center()
            .gap(sp.s2_5)
            .children(self.icon.map(|i| IconTile::new(i).series(self.series).size(TileSize::Sm)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().type_style(scale.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(crate::inspect::text(self.title)))
                    .children(self.subtitle.map(|t| div().truncate().type_style(scale.small, None).text_color(p.fg3).child(crate::inspect::text(t)))),
            )
            .children(self.trailing);
        let thumb = self.thumb.map(|t| {
            div().h(THUMB_H).flex().flex_col().justify_center().overflow_hidden().px(sp.s2_5).py(sp.s1_5).bg(p.bg).border_1().border_color(p.line).rounded(s.r_sm).child(t)
        });
        div()
            .w(px(PREVIEW_W) - sp.s6)
            .flex()
            .flex_col()
            .gap(sp.s2_5)
            .child(head)
            .children(thumb)
            .children(self.excerpt.map(|t| div().text_ellipsis().line_clamp(3).type_style(scale.small, None).text_color(p.fg2).child(crate::inspect::text(t))))
            .when(!self.actions.is_empty(), |d| d.child(div().flex().gap(sp.s1_5).children(self.actions.into_iter().map(|b| b.size(ButtonSize::Sm)))))
    }
}

#[cfg(test)]
mod tests {
    use super::excerpt;

    #[test]
    fn short_text_is_only_flattened() {
        assert_eq!(excerpt("Un  proiettile\nlanciato", 50), "Un proiettile lanciato");
    }

    #[test]
    fn long_text_is_cut_on_a_word_with_ellipsis() {
        assert_eq!(excerpt("Un proiettile lanciato con velocità v0 si muove", 24), "Un proiettile lanciato…");
    }

    #[test]
    fn trailing_punctuation_is_dropped_before_the_ellipsis() {
        assert_eq!(excerpt("Alfa, beta, gamma delta", 12), "Alfa, beta…");
    }

    #[test]
    fn a_single_long_word_is_cut_hard() {
        assert_eq!(excerpt("Pneumonoultramicroscopic", 8), "Pneumono…");
    }

    #[test]
    fn counts_characters_not_bytes() {
        assert_eq!(excerpt("àèìòù àèìòù", 5), "àèìòù…");
    }
}
