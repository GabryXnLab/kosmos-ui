//! Tipi pubblici del calendario: eventi dell'app, viste, notifiche e testi.

use gpui_kit::*;

use super::date::{CalDate, CalRange};
use crate::IconSource;

/// Come si disegna un evento: blocco pieno a tinta, bordo tratteggiato (da fare, bozza) o pieno con anello (scadenza).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EventKind {
    #[default]
    Block,
    Outline,
    Emphasis,
}

/// Un evento dell'app. `tint` è l'indice di `Palette::series` (la categoria); `movable(false)` lo blocca a trascinamento
/// e ridimensionamento, ma resta selezionabile.
#[derive(Clone, Debug)]
pub struct CalEvent {
    pub id: SharedString,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    pub range: CalRange,
    pub tint: usize,
    pub all_day: bool,
    pub kind: EventKind,
    pub movable: bool,
    pub icon: Option<IconSource>,
}

impl CalEvent {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, range: CalRange) -> Self {
        Self { id: id.into(), title: title.into(), subtitle: None, range, tint: 0, all_day: false, kind: EventKind::Block, movable: true, icon: None }
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    pub fn tint(mut self, series: usize) -> Self {
        self.tint = series;
        self
    }

    pub fn all_day(mut self, a: bool) -> Self {
        self.all_day = a;
        self
    }

    pub fn kind(mut self, k: EventKind) -> Self {
        self.kind = k;
        self
    }

    pub fn movable(mut self, m: bool) -> Self {
        self.movable = m;
        self
    }

    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }
}

/// Una categoria filtrabile (materia, corso): chip con il pallino della tinta `Palette::series(tint)`. Spegnerla nasconde
/// gli eventi con quella tinta in tutte le viste.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalCategory {
    pub label: SharedString,
    pub tint: usize,
    pub active: bool,
    /// Contatore opzionale (eventi della categoria) mostrato dopo l'etichetta.
    pub count: Option<u32>,
}

impl CalCategory {
    pub fn new(label: impl Into<SharedString>, tint: usize) -> Self {
        Self { label: label.into(), tint, active: true, count: None }
    }

    /// Mostra un contatore sul chip (es. gli eventi del periodo); lo aggiorna l'app con `set_categories`.
    pub fn count(mut self, n: u32) -> Self {
        self.count = Some(n);
        self
    }
}

/// Una voce della legenda dei tipi di evento: campione con l'aspetto di `kind` e la sua etichetta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalLegendItem {
    pub label: SharedString,
    pub kind: EventKind,
}

impl CalLegendItem {
    pub fn new(label: impl Into<SharedString>, kind: EventKind) -> Self {
        Self { label: label.into(), kind }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalView {
    Month,
    #[default]
    Week,
    Agenda,
}

impl CalView {
    pub const ALL: [CalView; 3] = [CalView::Month, CalView::Week, CalView::Agenda];
}

/// Notifiche all'app (`cx.subscribe`). Il calendario non modifica i suoi eventi: l'app applica e rimanda `set_events`.
#[derive(Clone, Debug, PartialEq)]
pub enum CalendarEvent {
    /// Trascinamento sul vuoto della griglia, o doppio clic sul vuoto (intervallo di durata di serie). Un clic semplice non crea.
    Create(CalRange),
    /// Doppio clic su un evento modificabile: l'app apre la sua scheda di modifica.
    Open(SharedString),
    /// Evento trascinato (anche su un altro giorno), già agganciato allo snap.
    Move { id: SharedString, range: CalRange },
    /// Maniglia in basso.
    Resize { id: SharedString, range: CalRange },
    Select(SharedString),
    /// Canc o Backspace con un evento selezionato: l'app lo elimina e rimanda `set_events`.
    Delete(SharedString),
    /// Esc con un evento selezionato: la selezione è già tolta.
    Deselect,
    /// ◀ ▶ Oggi o un clic su un giorno del mese: la nuova data di riferimento.
    Navigate(CalDate),
    /// La vista è cambiata (Mese/Settimana/Agenda), dalla barra o da `set_view`; non per una chiamata che la lascia uguale.
    ViewChanged(CalView),
}

/// Testi visibili. `Calendar` e `MiniMonth` partono da `Labels::calendar` (italiano se l'app non imposta altro) e `set_labels` li sostituisce per istanza.
#[derive(Clone, Debug, PartialEq)]
pub struct CalLabels {
    pub months: [SharedString; 12],
    /// Lunedì … domenica, forma breve.
    pub weekdays: [SharedString; 7],
    /// Iniziali per il mini-mese.
    pub weekday_initials: [SharedString; 7],
    pub today: SharedString,
    pub previous: SharedString,
    pub next: SharedString,
    /// Mese, Settimana, Agenda.
    pub views: [SharedString; 3],
    pub all_day: SharedString,
    /// Contiene `{n}`.
    pub more: SharedString,
    /// Contiene `{n}`.
    pub week_number: SharedString,
    pub empty_agenda: SharedString,
    /// Titolo dell'agenda; contiene `{d}`, `{m}` e `{y}`.
    pub agenda_from: SharedString,
    /// Nome del tasto che deseleziona l'evento (barra di selezione).
    pub key_escape: SharedString,
    /// Nome del tasto che elimina l'evento selezionato.
    pub key_delete: SharedString,
}

impl CalLabels {
    pub fn italian() -> Self {
        let a = |s: [&str; 12]| s.map(SharedString::from);
        let w = |s: [&str; 7]| s.map(SharedString::from);
        Self {
            months: a(["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"]),
            weekdays: w(["lun", "mar", "mer", "gio", "ven", "sab", "dom"]),
            weekday_initials: w(["L", "M", "M", "G", "V", "S", "D"]),
            today: "Oggi".into(),
            previous: "Precedente".into(),
            next: "Successivo".into(),
            views: ["Mese", "Settimana", "Agenda"].map(SharedString::from),
            all_day: "Giorno".into(),
            more: "+{n} altri".into(),
            week_number: "Settimana {n}".into(),
            empty_agenda: "Nessun evento in programma".into(),
            agenda_from: "Dal {d} {m} {y}".into(),
            key_escape: "Esc".into(),
            key_delete: "Canc".into(),
        }
    }

    pub fn english() -> Self {
        let a = |s: [&str; 12]| s.map(SharedString::from);
        let w = |s: [&str; 7]| s.map(SharedString::from);
        Self {
            months: a(["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]),
            weekdays: w(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]),
            weekday_initials: w(["M", "T", "W", "T", "F", "S", "S"]),
            today: "Today".into(),
            previous: "Previous".into(),
            next: "Next".into(),
            views: ["Month", "Week", "Agenda"].map(SharedString::from),
            all_day: "All day".into(),
            more: "+{n} more".into(),
            week_number: "Week {n}".into(),
            empty_agenda: "No upcoming events".into(),
            agenda_from: "From {m} {d}, {y}".into(),
            key_escape: "Esc".into(),
            key_delete: "Del".into(),
        }
    }

    pub fn month_title(&self, d: CalDate) -> String {
        format!("{} {}", capitalize(&self.months[usize::from(d.m) - 1]), d.y)
    }

    /// «9 – 15 novembre 2026», «26 ott – 1 nov 2026» se la settimana attraversa un mese.
    pub fn week_title(&self, monday: CalDate) -> String {
        let sunday = monday.add_days(6);
        let mon = |d: CalDate| self.months[usize::from(d.m) - 1].as_ref();
        if monday.m == sunday.m {
            format!("{} – {} {} {}", monday.d, sunday.d, mon(sunday), sunday.y)
        } else {
            let short = |d: CalDate| mon(d).chars().take(3).collect::<String>();
            format!("{} {} – {} {} {}", monday.d, short(monday), sunday.d, short(sunday), sunday.y)
        }
    }

    /// «ven 13 nov, 10:00 – 11:00»; con due date se l'intervallo attraversa la mezzanotte.
    pub fn range_text(&self, r: CalRange) -> String {
        let day = |d: CalDate| format!("{} {} {}", self.weekdays[usize::from(d.weekday())], d.d, self.months[usize::from(d.m) - 1].chars().take(3).collect::<String>());
        let (a, b) = (r.start, r.end);
        if a.date == b.date {
            format!("{}, {} – {}", day(a.date), format_time(a.minute), format_time(b.minute))
        } else {
            format!("{}, {} – {}, {}", day(a.date), format_time(a.minute), day(b.date), format_time(b.minute))
        }
    }

    pub fn agenda_title(&self, monday: CalDate) -> String {
        self.agenda_from.replace("{d}", &monday.d.to_string()).replace("{m}", &self.months[usize::from(monday.m) - 1]).replace("{y}", &monday.y.to_string())
    }
}

impl Default for CalLabels {
    fn default() -> Self {
        Self::italian()
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// «09:30».
pub fn format_time(minute: i32) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}
