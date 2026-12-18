//! `Timeline`: voci raggruppate per giorno su una linea verticale (briefing dei prossimi giorni, piano di oggi).
//! Generica: l'app dà giorni, voci, tinte (`Palette::series`) e azioni; la voce «adesso/prossima» la indica con
//! [`Timeline::now`] o la fa scegliere da [`Timeline::upcoming`] (minuto del giorno). Logica pura in `logic`.

mod lanes;
mod logic;
mod view;
mod week;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub use lanes::DayLane;
pub use logic::{next_item, now_line_index, visible_days};

use crate::{EventKind, IconSource};

pub(crate) type ItemAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// Una voce. `time` è il testo dell'ora («10:00–12:00»), `minute` l'inizio per ordinare e scegliere la prossima.
#[derive(Clone)]
pub struct TimelineItem {
    pub(crate) id: SharedString,
    pub(crate) title: SharedString,
    pub(crate) time: Option<SharedString>,
    pub(crate) minute: Option<i32>,
    pub(crate) subtitle: Option<SharedString>,
    pub(crate) label: Option<SharedString>,
    pub(crate) tint: usize,
    pub(crate) icon: Option<IconSource>,
    pub(crate) kind: EventKind,
    pub(crate) done: bool,
    pub(crate) action: Option<(SharedString, ItemAction)>,
}

impl TimelineItem {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { id: id.into(), title: title.into(), time: None, minute: None, subtitle: None, label: None, tint: 0, icon: None, kind: EventKind::Block, done: false, action: None }
    }

    pub fn time(mut self, t: impl Into<SharedString>) -> Self {
        self.time = Some(t.into());
        self
    }

    /// Minuto d'inizio nel giorno (0..1440): ordina le voci e fa scegliere la «prossima».
    pub fn minute(mut self, m: i32) -> Self {
        self.minute = Some(m);
        self
    }

    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }

    /// Etichetta del tipo in maiuscoletto accanto all'icona («Riunione», «Scadenza»).
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// Indice di `Palette::series`.
    pub fn tint(mut self, series: usize) -> Self {
        self.tint = series;
        self
    }

    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }

    /// `Block` = a tinta, `Outline` = tratteggiata (da fare, proposta), `Emphasis` = piena con anello (scadenza).
    pub fn kind(mut self, k: EventKind) -> Self {
        self.kind = k;
        self
    }

    /// Voce già passata o completata: pallino pieno con spunta (tono `ok`), titolo attenuato, linea piena fino a qui.
    pub fn done(mut self, d: bool) -> Self {
        self.done = d;
        self
    }

    /// Azione in fondo alla voce («Apri»).
    pub fn action(mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }
}

/// Un giorno: intestazione (`label` «Oggi», `sub` «gio 12 nov») e voci, ordinate per `minute` quando c'è.
#[derive(Clone)]
pub struct TimelineDay {
    pub(crate) label: SharedString,
    pub(crate) sub: SharedString,
    pub(crate) today: bool,
    pub(crate) items: Vec<TimelineItem>,
}

impl TimelineDay {
    pub fn new(label: impl Into<SharedString>, sub: impl Into<SharedString>) -> Self {
        Self { label: label.into(), sub: sub.into(), today: false, items: Vec::new() }
    }

    /// Il giorno corrente: intestazione in accento e sede della voce «prossima».
    pub fn today(mut self, t: bool) -> Self {
        self.today = t;
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        self.items = items.into_iter().collect();
        logic::sort_items(&mut self.items);
        self
    }
}

/// La timeline. Senza stato dell'app: «mostra altro» vive in uno stato chiavato da `id`.
#[derive(IntoElement)]
pub struct Timeline {
    pub(crate) id: ElementId,
    pub(crate) days: Vec<TimelineDay>,
    pub(crate) now: Option<SharedString>,
    pub(crate) upcoming: Option<i32>,
    pub(crate) max_days: Option<usize>,
    pub(crate) empty: Option<(SharedString, Option<AnyElement>)>,
    pub(crate) now_line: Option<(i32, SharedString)>,
    pub(crate) day_headers: bool,
    pub(crate) plain: bool,
    pub(crate) week: bool,
    pub(crate) lanes: Option<Vec<DayLane>>,
}

impl Timeline {
    pub fn new(days: Vec<TimelineDay>) -> Self {
        Self { id: "timeline".into(), days, now: None, upcoming: None, max_days: None, empty: None, now_line: None, day_headers: true, plain: false, week: false, lanes: None }
    }

    /// Serve solo con più timeline nella stessa vista (stato di «mostra altro»).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Evidenzia la voce con questo `id` («adesso»).
    pub fn now(mut self, id: impl Into<SharedString>) -> Self {
        self.now = Some(id.into());
        self
    }

    /// Evidenzia la prima voce di oggi che comincia da `minute` in poi (vedi [`next_item`]); `now` ha la precedenza.
    pub fn upcoming(mut self, minute: i32) -> Self {
        self.upcoming = Some(minute);
        self
    }

    /// Mostra i primi `n` giorni e «Mostra altro» per il resto.
    pub fn max_days(mut self, n: usize) -> Self {
        self.max_days = Some(n);
        self
    }

    /// Riga dell'ora corrente nel giorno `today`: `label` (di solito «14:12») e un filo in accento fra la voce che finisce
    /// prima di `minute` e la prima che comincia da `minute` in poi (vedi [`now_line_index`]). Il minuto lo dà l'app.
    pub fn now_line(mut self, minute: i32, label: impl Into<SharedString>) -> Self {
        self.now_line = Some((minute, label.into()));
        self
    }

    /// Nasconde l'intestazione dei giorni: per una timeline di un solo giorno già titolato dalla card che la contiene.
    pub fn no_day_headers(mut self) -> Self {
        self.day_headers = false;
        self
    }

    /// Voci in forma piana, da lista: niente riquadro per voce, un quadratino di tinta davanti al dettaglio, la voce corrente
    /// su fondo d'accento con il bottone primario e senza pillola «adesso». Per un piano del giorno in una colonna stretta.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// Briefing a colonne: un giorno per colonna, affiancate (di solito 7), con l'intestazione (numero grande in `label`,
    /// eyebrow del giorno in `sub`, oggi con bordo accent) e le voci come tessere tinte di `Palette::series(tint)`: ora e tipo
    /// in alto, titolo, `subtitle` come riga di dettaglio e l'azione in fondo. Un giorno senza voci mostra il testo di `empty`
    /// (di base quello delle etichette). Sotto circa 900 px di contenitore le colonne non si stringono: scorre in orizzontale.
    /// Ignora `max_days`, `now`, `now_line`, `plain`, `no_day_headers`.
    pub fn week_grid(mut self) -> Self {
        self.week = true;
        self
    }

    /// Corsie orarie per giorno; `now_line` è la linea del momento. Ignora giorni e voci.
    pub fn hour_lanes(mut self, lanes: Vec<DayLane>) -> Self {
        self.lanes = Some(lanes);
        self
    }

    /// Stato vuoto (nessun giorno o nessuna voce) senza azione.
    pub fn empty(mut self, title: impl Into<SharedString>) -> Self {
        self.empty = Some((title.into(), None));
        self
    }

    /// Stato vuoto con un'azione (un `Button`).
    pub fn empty_action(mut self, title: impl Into<SharedString>, action: impl IntoElement) -> Self {
        self.empty = Some((title.into(), Some(action.into_any_element())));
        self
    }
}
