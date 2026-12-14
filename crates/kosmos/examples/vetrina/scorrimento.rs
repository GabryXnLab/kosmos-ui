//! Pagina «Scorrimento» (P-09): `ScrollArea` con scrollbar dai token, velo di bordo dal lato dove c'è altro
//! contenuto e intestazione ferma; la prima area è già a metà corsa (velo sopra e sotto), la seconda non eccede
//! (né barra né velo).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct ScorrimentoPage {
    meta: ScrollHandle,
}

impl ScorrimentoPage {
    pub fn new() -> Self {
        let meta = ScrollHandle::new();
        meta.set_offset(point(px(0.), px(-150.)));
        Self { meta }
    }
}

fn righe(n: usize) -> impl Iterator<Item = ListRow> {
    (0..n).map(|i| ListRow::new(("sc-riga", i), format!("Riga {}", i + 1)).detail(format!("voce {}", i * 7 % 13)))
}

fn area(title: &'static str, note: &'static str, h: Pixels, body: impl IntoElement) -> Card {
    Card::new().child(SectionHeader::new(title)).child(Text::caption(note).ink(Ink::Fg3)).child(div().h(h).pt_3().child(body))
}

impl Render for ScorrimentoPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let lunga = ScrollArea::new("sc-lunga")
            .handle(&self.meta)
            .over(VeilLevel::Surface)
            .sticky_header(Text::caption("Intestazione ferma: resta sopra lo scorrimento").ink(Ink::Fg3))
            .gap_1()
            .children(righe(24));
        let corta = ScrollArea::new("sc-corta").over(VeilLevel::Surface).gap_1().children(righe(3));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                Grid::new("sc-grid")
                    .cell(Col::new(area("Contenuto che eccede", "barra dai token, velo sopra e sotto a metà corsa", px(280.), lunga)).span(12).xl(6))
                    .cell(Col::new(area("Contenuto che entra", "nessuna barra, nessun velo", px(280.), corta)).span(12).xl(6)),
            )
    }
}
