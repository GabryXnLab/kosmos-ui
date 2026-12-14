//! Pagina «Novità 1.1.2»: i casi delle API aggiunte nella 1.1.2. La pagina stessa è una `Page::headless()` (parte
//! dal contenuto, senza intestazione): i titoli stanno nelle sue card, come nella dashboard «Oggi» di Athena.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct NovitaPage;

const ORA: i32 = 14 * 60 + 12;

fn piano() -> Vec<TimelineDay> {
    let voce = |id: &'static str, titolo: &'static str, ora: &'static str, minuto: i32, dettaglio: &'static str, tinta: usize| {
        TimelineItem::new(id, titolo).time(ora).minute(minuto).subtitle(dettaglio).tint(tinta)
    };
    vec![TimelineDay::new("Oggi", "gio 12 nov").today(true).items([
        voce("p0", "Ripasso del mattino", "08:45", 8 * 60 + 45, "Analisi 1 · 12 min · 9 schede", 0).done(true),
        voce("p1", "Lezione di Geometria", "10:30", 10 * 60 + 30, "Geometria · 90 min · Aula 3", 2).done(true),
        voce("p2", "Limiti notevoli: 3 esercizi", "14:30", 14 * 60 + 30, "Analisi 1 · 35 min", 0).action("Inizia ora", |_, _| {}),
        voce("p3", "Lezione di Chimica", "16:00", 16 * 60, "Chimica · 90 min · Aula 4", 3),
        voce("p4", "Cinematica del punto", "17:30", 17 * 60 + 30, "Fisica 1 · 40 min · cap. 2", 1),
    ])]
}

fn lavoro(cx: &App, i: usize, icona: &'static str, titolo: &'static str, frazione: Option<f32>, stato: &'static str) -> impl IntoElement {
    ListRow::new(("lavoro", i), titolo)
        .leading(IconTile::new(IconSource::lucide(icona)).series(i).size(TileSize::Sm))
        .below(ProgressBar::new(frazione).color(Kosmos::get(cx).palette().series(i)))
        .value(stato)
        .read_only()
}

impl Render for NovitaPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let titolo = |t: &'static str| SectionHeader::new(t);
        Page::new("Novità 1.1.2")
            .headless()
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_start()
                    .child(
                        div().flex_1().min_w_0().child(
                            Card::new()
                                .child(titolo("Page::headless() — nessuna intestazione"))
                                .child(div().pt_3().child(kosmos::Text::body("La pagina parte direttamente dal contenuto: titolo, eyebrow e azioni di Page non si disegnano; stati, larghezza e margini restano.").ink(Ink::Fg2))),
                        ),
                    )
                    .child(
                        div()
                            .w(px(380.))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(
                                Card::new()
                                    .child(titolo("Piano di oggi"))
                                    .child(div().pt_3().child(Timeline::new(piano()).id("piano").now_line(ORA, "14:12").no_day_headers().plain().upcoming(ORA))),
                            )
                            .child(
                                Card::new().child(titolo("Lavori in corso")).child(
                                    div()
                                        .pt_3()
                                        .flex()
                                        .flex_col()
                                        .child(lavoro(cx, 0, "scan-text", "Lettura OCR · Dispense Fisica 1", Some(0.64), "pagina 23 di 36"))
                                        .child(lavoro(cx, 1, "globe", "Verifica sul web · de l’Hôpital", Some(0.66), "fonte 2 di 3"))
                                        .child(lavoro(cx, 2, "layers", "38 schede da Appunti Geometria", None, "in coda")),
                                ),
                            ),
                    ),
            )
    }
}
