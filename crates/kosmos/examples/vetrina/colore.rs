//! Pagina «Colore»: le 8 tinte di serie, i livelli di superficie, `IconTile` nelle 4 taglie, `Pill` per tinta,
//! `Card` con aura e alone.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;
use kosmos::Text;

pub struct ColorePage;

const ICONE: [IconName; 8] = [
    IconName::Atom,
    IconName::Beaker,
    IconName::Calculator,
    IconName::BookOpen,
    IconName::Brain,
    IconName::ChartLine,
    IconName::Globe,
    IconName::Layers,
];

fn campione(nome: &'static str, bg: Hsla, line: Hsla, ombra: Vec<BoxShadow>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().w(px(110.)).h(px(56.)).rounded_md().border_1().border_color(line).bg(bg).shadow(ombra))
        .child(Text::caption(nome))
}

impl Render for ColorePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        let tinte = div().flex().gap_3().children((0..8).map(|i| {
            div().flex().flex_col().gap_1().child(div().size(px(56.)).rounded_md().bg(p.series(i))).child(Text::caption(format!("series {i}")))
        }));
        // Su `desk` (non su una card bianca) i cinque livelli si distinguono anche in chiaro; surface e float portano la loro ombra.
        let (l, flat, card, float) = (p.line_strong, Vec::new(), p.shadow(Elevation::Card, true), p.shadow(Elevation::Float, true));
        let livelli = div()
            .flex()
            .gap_3()
            .p_4()
            .rounded_md()
            .bg(p.desk)
            .border_1()
            .border_color(l)
            .child(campione("desk", p.desk, l, flat.clone()))
            .child(campione("bg", p.bg, l, flat.clone()))
            .child(campione("surface", p.surface, l, card))
            .child(campione("raised", p.raised, l, flat))
            .child(campione("float", p.float, l, float));
        let tile = div().flex().items_end().gap_4().children(TileSize::ALL.map(|t| IconTile::new(ICONE[0]).size(t).series(1)));
        let tile_tinte = div().flex().gap_3().children((0..8).map(|i| IconTile::new(ICONE[i]).series(i)));
        let tile_lettera = div().flex().items_end().gap_3().children(["Gnome", "Iris", "Kosmos", "Dockge"].iter().enumerate().map(|(i, n)| IconTile::letter(*n).series(i))).children(TileSize::ALL.map(|t| IconTile::letter("Ok").tone(Tone::Ok).size(t)));
        let pill = div().flex().flex_wrap().gap_2().children((0..8).map(|i| Pill::new(format!("Materia {i}")).series(i)));
        let carte = div()
            .flex()
            .gap_4()
            .child(Card::new().fill().min_h(px(136.)).level(Level::Raised).aura(CardAura::Accent).child(Text::h2("Hero con aura")).child(Text::caption("CardAura::Accent")))
            .child(Card::new().fill().min_h(px(136.)).level(Level::Raised).aura(CardAura::Series(2)).child(Text::h2("Materia")).child(Text::caption("CardAura::Series(2)")))
            .child(Card::new().fill().min_h(px(136.)).level(Level::Raised).elevation(Elevation::AccentGlow).child(Text::h2("Alone")).child(Text::caption("Elevation::AccentGlow")));
        let sez = |t: &'static str, b: Div| Card::new().child(SectionHeader::new(t)).child(div().pt_3().child(b));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(sez("Tinte di serie", tinte))
            .child(sez("Livelli di superficie", livelli))
            .child(sez("IconTile: Xs, Sm, Md, Lg", tile))
            .child(sez("IconTile per tinta", tile_tinte))
            .child(sez("IconTile con iniziale", tile_lettera))
            .child(sez("Pill per tinta", pill))
            .child(sez("Aura e alone", carte))
    }
}
