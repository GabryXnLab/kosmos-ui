//! Pagina «Agenda»: `Timeline` (briefing di 3 giorni con lezioni, esame e ripassi) e `Tour` di 4 passi sugli elementi
//! della pagina. Il tour non salva niente: la pagina mostra l'ultimo evento ricevuto, come farebbe un'app prima di
//! ricordare il completamento.

use gpui_kit::prelude::*;
use gpui_kit::base::Placement;
use gpui_kit::*;
use kosmos::*;

pub struct AgendaPage {
    tour: Entity<Tour>,
    last: String,
    _sub: Subscription,
}

const ORA: i32 = 10 * 60 + 42;

fn avviso(titolo: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
    move |w, cx| overlays::toast(overlays::Toast::new(titolo), w, cx)
}

fn giorni() -> Vec<TimelineDay> {
    let lezione = |id: &'static str, titolo: &'static str, ora: &'static str, minuto: i32, aula: &'static str, tinta: usize| {
        TimelineItem::new(id, titolo).time(ora).minute(minuto).subtitle(aula).label("Lezione").tint(tinta).icon(IconName::Presentation).action("Apri appunti", avviso("Appunti aperti"))
    };
    let ripasso = |id: &'static str, titolo: &'static str, ora: &'static str, minuto: i32, schede: &'static str, tinta: usize| {
        TimelineItem::new(id, titolo).time(ora).minute(minuto).subtitle(schede).label("Ripasso").tint(tinta).kind(EventKind::Outline).icon(IconName::Brain).action("Ripassa", avviso("Ripasso avviato"))
    };
    vec![
        TimelineDay::new("Oggi", "gio 12 nov").today(true).items([
            lezione("a1", "Analisi 1", "09:00–10:30", 9 * 60, "Aula B2 · limiti notevoli", 0),
            lezione("f1", "Fisica 1", "10:30–12:00", 10 * 60 + 30, "Aula A1 · cinematica del punto", 1),
            ripasso("r1", "Ripasso: derivate", "14:30", 14 * 60 + 30, "14 schede · 20 min", 0),
            lezione("c1", "Chimica", "16:00–17:30", 16 * 60, "Aula 4 · stechiometria", 3),
        ]),
        TimelineDay::new("Domani", "ven 13 nov").items([
            lezione("a2", "Analisi 1", "09:00–10:30", 9 * 60, "Aula B2 · serie numeriche", 0),
            ripasso("r2", "Ripasso: matrici", "15:00", 15 * 60, "25 schede · 35 min", 2),
            TimelineItem::new("e0", "Simulazione parziale").time("17:00–18:00").minute(17 * 60).subtitle("Analisi 1 · primo modulo").label("Prova").tint(0).kind(EventKind::Emphasis).icon(IconName::Flag).action("Prepara", avviso("Preparazione aperta")),
        ]),
        TimelineDay::new("Sabato", "sab 14 nov").items([
            TimelineItem::new("e1", "Simulazione d'esame").time("10:00–11:30").minute(10 * 60).subtitle("Analisi 1 · 90 min").label("Prova").tint(0).kind(EventKind::Emphasis).icon(IconName::Flag).action("Prepara", avviso("Preparazione aperta")),
            ripasso("r3", "Ripasso: integrali", "16:00", 16 * 60, "30 schede · 40 min", 0),
        ]),
        TimelineDay::new("Domenica", "dom 15 nov").items([ripasso("r4", "Ripasso settimanale", "18:00", 18 * 60, "25 schede", 1)]),
    ]
}

/// I tre tipi di voce con gli stessi stili della timeline, così la chiave non può divergere dalla pagina.
fn chiave() -> Vec<TimelineDay> {
    let voce = |id: &'static str, titolo: &'static str, ora: &'static str, tipo: &'static str, kind: EventKind, tinta: usize| TimelineItem::new(id, titolo).time(ora).label(tipo).tint(tinta).kind(kind);
    vec![TimelineDay::new("Esempi", "tre tipi").items([
        voce("k1", "Tinta piena", "09:00", "Lezione", EventKind::Block, 0),
        voce("k2", "Tratteggio", "14:30", "Ripasso", EventKind::Outline, 1),
        voce("k3", "Anello", "17:00", "Prova", EventKind::Emphasis, 3),
    ])]
}

fn lane_demo() -> Timeline {
    let on = |d: DayLane| d.window(0.30, 0.42).window(0.70, 0.83).mark(0.30, true).mark(0.42, false).mark(0.70, true).mark(0.83, false);
    Timeline::new(Vec::new()).id("agenda-corsie").now_line(ORA, "10:42").hour_lanes(vec![
        on(DayLane::new("Lun 14").today(true)),
        DayLane::new("Mar 15").window(0.25, 0.50).mark(0.25, true).mark(0.50, false),
        DayLane::new("Mer 16"),
        on(DayLane::new("Gio 17")),
    ])
}

impl AgendaPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let steps = vec![
            TourStep::new("agenda-avvia", "Il tour si avvia dall'app", "Il pulsante marca il bersaglio con `tour_anchor`; il tour non salva niente, avvisa l'app.").placement(Placement::Bottom),
            TourStep::new("agenda-timeline", "Il briefing dei giorni", "Le voci sono raggruppate per giorno sulla linea; la prossima di oggi è evidenziata.").placement(Placement::Right),
            TourStep::new("agenda-info", "Voci di tre tipi", "Tinta piena per le lezioni, tratteggio per i ripassi proposti, anello per le prove.").placement(Placement::Left),
            TourStep::new("agenda-vuoto", "Lo stato vuoto", "Senza voci la timeline mostra un invito con un'azione. Questo è l'ultimo passo.").placement(Placement::Top),
        ];
        let tour = cx.new(|cx| Tour::new(steps, window, cx));
        let sub = cx.subscribe(&tour, |this, _, ev: &TourEvent, cx| {
            this.last = format!("{ev:?}");
            cx.notify();
        });
        Self { tour, last: "nessun evento ancora".into(), _sub: sub }
    }
}

impl Render for AgendaPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tour = self.tour.clone();
        let avvia = tour_anchor("agenda-avvia", Button::new("agenda-avvia-btn", "Avvia tour").primary().icon(IconName::Compass).on_click(move |_, w, cx| tour.update(cx, |t, cx| t.start(w, cx))));
        let timeline = Timeline::new(giorni()).id("agenda").upcoming(ORA).max_days(3);
        let vuota = Timeline::new(Vec::new()).id("agenda-vuota").empty_action("Niente in programma", Button::new("agenda-nuovo", "Pianifica un ripasso").icon(IconName::Plus));
        Page::new("Agenda")
            .eyebrow("Modulo")
            .subtitle(format!("Timeline e tour · ultimo evento del tour: {}", self.last))
            .action(avvia)
            .child(
                div()
                    .flex()
                    .gap_4()
                    .items_start()
                    .child(div().flex_1().min_w_0().child(Card::new().child(tour_anchor("agenda-timeline", timeline))))
                    .child(
                        div()
                            .w(px(320.))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(tour_anchor(
                                "agenda-info",
                                Card::new()
                                    .child(SectionHeader::new("Tre tipi di voce"))
                                    .child(div().pt_3().child(Timeline::new(chiave()).id("agenda-chiave"))),
                            ))
                            .child(tour_anchor("agenda-vuoto", Card::new().child(SectionHeader::new("Stato vuoto")).child(div().pt_3().child(vuota)))),
                    ),
            )
            .child(Card::new().child(SectionHeader::new("Corsie orarie")).child(div().pt_3().child(lane_demo())))
            .child(self.tour.clone())
    }
}
