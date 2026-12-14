//! Pagina «Calendario»: il modulo `Calendar` (mese, settimana, agenda) con lezioni, esami e ripassi finti, più il
//! `MiniMonth`. L'app (qui la pagina) possiede gli eventi: applica Move/Resize/Create e rimanda `set_events`.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

pub struct CalendarioPage {
    cal: Entity<Calendar>,
    mini: Entity<MiniMonth>,
    events: Vec<CalEvent>,
    next_id: usize,
    last: String,
    _subs: Vec<Subscription>,
}

const OGGI: CalDate = CalDate::new(2026, 11, 12);
const ORA: i32 = 10 * 60 + 42;

/// (giorno della settimana, inizio, fine, titolo, sottotitolo, tinta)
const LEZIONI: [(i64, i32, i32, &str, &str, usize); 8] = [
    (0, 9 * 60, 11 * 60, "Analisi 1", "Aula B2 · limiti e continuità", 0),
    (0, 10 * 60 + 30, 12 * 60, "Fisica 1", "Aula A1 · cinematica", 1),
    (1, 8 * 60 + 30, 10 * 60, "Algebra lineare", "Aula C3", 2),
    (2, 14 * 60, 16 * 60, "Fisica 1", "Laboratorio", 1),
    (3, 9 * 60, 11 * 60, "Analisi 1", "Aula B2 · derivate", 0),
    (3, 11 * 60, 13 * 60, "Algebra lineare", "Aula C3 · autovalori", 2),
    (4, 9 * 60, 10 * 60 + 30, "Chimica", "Aula D1", 3),
    (4, 15 * 60, 17 * 60, "Analisi 1", "Esercitazione", 0),
];

fn seed() -> Vec<CalEvent> {
    let mut v = Vec::new();
    for week in -2..=5i64 {
        let mon = OGGI.week_start().add_days(week * 7);
        for (n, &(dow, a, b, titolo, sotto, tinta)) in LEZIONI.iter().enumerate() {
            let day = mon.add_days(dow);
            v.push(CalEvent::new(format!("l{week}-{n}"), titolo, CalRange::on_day(day, a, b)).subtitle(sotto).tint(tinta).movable(false).icon(IconName::BookOpen));
        }
        // Ripassi pianificati da Athena: tratteggiati, spostabili.
        v.push(CalEvent::new(format!("r{week}-a"), "Ripasso: limiti", CalRange::on_day(mon.add_days(1), 15 * 60, 16 * 60 + 30)).subtitle("45 min di esercizi").tint(0).kind(EventKind::Outline).icon(IconName::Brain));
        v.push(CalEvent::new(format!("r{week}-b"), "Ripasso: cinematica", CalRange::on_day(mon.add_days(3), 16 * 60, 17 * 60)).tint(1).kind(EventKind::Outline).icon(IconName::Brain));
        v.push(CalEvent::new(format!("r{week}-c"), "Ripasso: matrici", CalRange::on_day(mon.add_days(2), 10 * 60, 11 * 60)).tint(2).kind(EventKind::Outline).icon(IconName::Brain));
        // Più eventi nello stesso orario per vedere le colonne affiancate.
        v.push(CalEvent::new(format!("r{week}-d"), "Gruppo di studio", CalRange::on_day(mon.add_days(3), 9 * 60 + 30, 10 * 60 + 30)).tint(3).kind(EventKind::Outline));
        v.push(CalEvent::new(format!("n{week}"), "Consegna esercizi", CalRange::on_day(mon.add_days(4), 0, 0)).tint(3).all_day(true));
    }
    let esame = |id: &str, titolo: &str, day: CalDate, tinta: usize| CalEvent::new(id, titolo, CalRange::on_day(day, 9 * 60, 11 * 60)).subtitle("Esame scritto").tint(tinta).kind(EventKind::Emphasis).movable(false).icon(IconName::Flag);
    v.push(esame("e1", "Esame di Analisi 1", OGGI.add_days(9), 0));
    v.push(esame("e2", "Esame di Fisica 1", OGGI.add_days(16), 1));
    v.push(esame("e3", "Esame di Algebra lineare", OGGI.add_days(23), 2));
    v
}

impl CalendarioPage {
    /// Testo per l'utente della notifica ricevuta.
    fn describe(&self, ev: &CalendarEvent) -> String {
        let l = CalLabels::italian();
        let title = |id: &SharedString| self.events.iter().find(|e| &e.id == id).map_or_else(|| id.to_string(), |e| e.title.to_string());
        match ev {
            CalendarEvent::Move { id, range } => format!("Spostato «{}» a {}", title(id), l.range_text(*range)),
            CalendarEvent::Resize { id, range } => format!("Durata di «{}» cambiata: {}", title(id), l.range_text(*range)),
            CalendarEvent::Create(range) => format!("Nuovo blocco: {}", l.range_text(*range)),
            CalendarEvent::Select(id) => format!("Selezionato «{}»", title(id)),
            CalendarEvent::Delete(id) => format!("Eliminato «{}»", title(id)),
            CalendarEvent::Open(id) => format!("Aperto «{}»", title(id)),
            CalendarEvent::Deselect => "Selezione tolta".into(),
            CalendarEvent::Navigate(d) => format!("Vai a {} {} {}", d.d, l.months[usize::from(d.m) - 1], d.y),
            CalendarEvent::ViewChanged(v) => format!("Vista: {v:?}"),
        }
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let events = seed();
        let cal = cx.new(|cx| Calendar::new(window, cx));
        let mini = cx.new(|cx| MiniMonth::new(OGGI, cx));
        cal.update(cx, |c, cx| {
            c.set_anchor(OGGI, cx);
            c.set_today(OGGI, ORA, cx);
            c.set_events(events.clone(), cx);
            c.set_selection_actions(|e, _, _| Button::new("cal-del", format!("Elimina «{}»", e.title)).danger().into_any_element(), cx);
            c.set_categories(vec![CalCategory::new("Analisi 1", 0).count(8), CalCategory::new("Fisica 1", 1).count(5), CalCategory::new("Algebra lineare", 2).count(3), CalCategory::new("Chimica", 3), CalCategory::new("Geometria", 4).count(2)], cx);
            c.set_legend(vec![CalLegendItem::new("Lezione", EventKind::Block), CalLegendItem::new("Studio", EventKind::Outline), CalLegendItem::new("Esame", EventKind::Emphasis)], cx);
        });
        let marks = events.iter().filter(|e| e.kind == EventKind::Emphasis).map(|e| (e.range.start.date, e.tint)).collect();
        mini.update(cx, |m, cx| {
            m.set_today(OGGI, cx);
            m.set_selected(Some(OGGI), cx);
            m.set_marks(marks, cx);
        });
        let s1 = cx.subscribe(&cal, |this, cal, ev: &CalendarEvent, cx| {
            this.last = this.describe(ev);
            match ev.clone() {
                CalendarEvent::Move { id, range } | CalendarEvent::Resize { id, range } => {
                    if let Some(e) = this.events.iter_mut().find(|e| e.id == id) {
                        e.range = range;
                    }
                    let ev = this.events.clone();
                    cal.update(cx, |c, cx| c.set_events(ev, cx));
                }
                CalendarEvent::Create(range) => {
                    this.next_id += 1;
                    let e = CalEvent::new(format!("n-{}", this.next_id), "Nuovo blocco", range).tint(3).kind(EventKind::Outline);
                    this.events.push(e);
                    let ev = this.events.clone();
                    cal.update(cx, |c, cx| c.set_events(ev, cx));
                }
                CalendarEvent::Navigate(d) => this.mini.update(cx, |m, cx| m.set_selected(Some(d), cx)),
                CalendarEvent::Delete(id) => {
                    this.events.retain(|e| e.id != id);
                    let ev = this.events.clone();
                    cal.update(cx, |c, cx| c.set_events(ev, cx));
                }
                CalendarEvent::Select(_) | CalendarEvent::Open(_) | CalendarEvent::Deselect | CalendarEvent::ViewChanged(_) => {}
            }
            cx.notify();
        });
        let s2 = cx.subscribe(&mini, |this, _, ev: &MiniMonthEvent, cx| {
            if let MiniMonthEvent::Select(d) = *ev {
                this.cal.update(cx, |c, cx| c.set_anchor(d, cx));
            }
        });
        Self { cal, mini, events, next_id: 0, last: "nessuna azione ancora".into(), _subs: vec![s1, s2] }
    }
}

impl Render for CalendarioPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        Page::new("Calendario")
            .eyebrow("Modulo")
            .subtitle(format!("Mese, settimana, agenda · trascina per spostare i ripassi, clic sul vuoto per creare · {}", self.last))
            .fill()
            .child(
                div()
                    .flex()
                    .gap_4()
                    .size_full()
                    .min_h(px(520.))
                    .child(Card::new().padding(px(0.)).fill().child(div().size_full().rounded(s.r_lg).overflow_hidden().child(self.cal.clone())))
                    .child(div().w(px(272.)).flex_none().child(Card::new().padding(px(0.)).child(div().text_color(p.fg).child(self.mini.clone())))),
            )
    }
}
