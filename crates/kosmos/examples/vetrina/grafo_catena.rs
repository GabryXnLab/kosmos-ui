//! Sezione «catena e collegamento» della pagina Grafo di rete: `PipelineFlow` (catena di fasi con il percorso di un
//! pacchetto, «Nuova prova» passa al caso successivo: accettato, scartato, non valutabile) e `LinkDiagram` (due estremi
//! con freccia e particelle da `LinkRate`: misurato, non misurato, giù).

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct Catena {
    run: u64,
}

const FASI: [(&str, u8, u8); 6] = [("Ingresso", 0, 1), ("Traduzione", 1, 1), ("Instradamento", 2, 1), ("Locale", 3, 0), ("Inoltro", 3, 1), ("Uscita", 4, 1)];
const SCHEMA: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (2, 4), (4, 5), (3, 5)];
/// Tre prove: (nome, fasi attraversate, fine).
const PROVE: [(&str, &[usize], PipelineEnd); 3] = [
    ("accettato e inoltrato", &[0, 1, 2, 4, 5], PipelineEnd::Completed),
    ("scartato in «Inoltro»", &[0, 1, 2, 4], PipelineEnd::Stopped(Tone::Err)),
    ("non valutabile in «Instradamento»", &[0, 1, 2], PipelineEnd::Unknown),
];

impl Catena {
    pub fn new() -> Self {
        Self { run: 0 }
    }
}

fn estremo(nome: &str, dettaglio: &str, icona: &str) -> LinkEnd {
    LinkEnd::new(nome, dettaglio, icona)
}

impl Render for Catena {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = cx.entity();
        let (nome, path, end) = PROVE[(self.run % 3) as usize];
        let next = Button::new("catena-prova", "Nuova prova").on_click(move |_, _, cx| {
            page.update(cx, |t, cx| {
                t.run += 1;
                cx.notify();
            })
        });
        let stages = FASI.iter().map(|(l, c, r)| PipelineStage::new(*l, *c, *r)).collect();
        let flow = SCHEMA.iter().fold(PipelineFlow::new("catena-flow", stages), |f, (a, b)| f.link(*a, *b)).path(path.iter().copied()).end(end).run(self.run);
        let a = || estremo("Portatile", "porta 51820", "laptop");
        let b = || estremo("Server", "api.esempio:443", "server");
        Card::new()
            .fill()
            .child(SectionHeader::new("PipelineFlow e LinkDiagram").action(next))
            .child(div().mt_3().child(flow))
            .child(div().mt_2().text_note(cx).child(format!("Prova: pacchetto {nome}. Con il movimento ridotto il punto sta già alla fine.")))
            .child(
                div()
                    .mt_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(LinkDiagram::new("lk-1", a(), b()).caption("inoltro locale").traffic(LinkRate::new(4_200_000., 310_000.)))
                    .child(LinkDiagram::new("lk-2", a(), b()).caption("non misurato").tone(Tone::Info))
                    .child(LinkDiagram::new("lk-3", b(), a()).forward(false).caption("verso il portatile").traffic(LinkRate::new(900., 0.)))
                    .child(LinkDiagram::new("lk-4", a(), b()).caption("giù").active(false).tone(Tone::Err)),
            )
            .child(div().mt_2().text_note(cx).child("LinkDiagram: particelle solo con traffico misurato (densità e velocità dai byte/s); senza misura o giù la freccia sta ferma, tratteggiata se il collegamento non è attivo."))
    }
}
