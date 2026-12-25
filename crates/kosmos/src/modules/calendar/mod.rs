//! Calendario (`Calendar`, `MiniMonth`): mese, settimana con trascinamento e agenda virtualizzata. Generico: gli
//! eventi, le tinte (`Palette::series`) e l'orologio (`set_today`) li dà l'app, che applica `CalendarEvent` e
//! rimanda `set_events`. Logica pura in `date` e `geom`, macchina del puntatore in `drag`.

mod agenda;
mod date;
mod drag;
mod event_view;
mod filters;
mod geom;
mod mini;
mod month;
mod select;
mod toolbar;
mod types;
mod week;

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub use date::{CalDate, CalMoment, CalRange};
use drag::{Drag, Snap};
use select::SelectionActions;
pub use geom::month_grid;
pub use mini::{MiniMonth, MiniMonthEvent};
pub use types::{CalCategory, CalLegendItem, CalEvent, CalLabels, CalView, CalendarEvent, EventKind, format_time};

use crate::Kosmos;

/// Misure scritte dal disegno e lette dai gesti del mouse (coordinate di finestra).
#[derive(Default)]
struct Probe {
    cols: Cell<Bounds<Pixels>>,
    body_h: Cell<f32>,
}

/// Entità calendario. Si crea con `cx.new(|cx| Calendar::new(window, cx))`, si riempie con i `set_*` e si ascolta con
/// `cx.subscribe` ([`CalendarEvent`]). Non legge mai l'ora: `set_today` la dà l'app.
pub struct Calendar {
    events: Vec<CalEvent>,
    /// Giorni massimi coperti da un evento (per cercarli per data senza scorrere tutto).
    max_span: i64,
    view: CalView,
    anchor: CalDate,
    today: Option<(CalDate, i32)>,
    hours: (i32, i32),
    snap: i32,
    labels: CalLabels,
    categories: Vec<CalCategory>,
    legend: Vec<CalLegendItem>,
    selected: Option<SharedString>,
    focus: FocusHandle,
    selection_actions: Option<SelectionActions>,
    drag: Option<Drag>,
    probe: Rc<Probe>,
    /// (indice evento, primo del suo giorno) per l'agenda, ricalcolato quando cambiano eventi o data.
    agenda: Vec<(usize, bool)>,
    agenda_scroll: UniformListScrollHandle,
}

impl EventEmitter<CalendarEvent> for Calendar {}

impl Calendar {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        Self {
            events: Vec::new(),
            max_span: 0,
            view: CalView::Week,
            anchor: CalDate::new(1970, 1, 1),
            today: None,
            hours: (8, 20),
            snap: 15,
            labels: crate::labels::Labels::get(cx).calendar.clone(),
            categories: Vec::new(),
            legend: Vec::new(),
            selected: None,
            focus,
            selection_actions: None,
            drag: None,
            probe: Rc::default(),
            agenda: Vec::new(),
            agenda_scroll: UniformListScrollHandle::new(),
        }
    }

    pub fn set_events(&mut self, mut events: Vec<CalEvent>, cx: &mut Context<Self>) {
        events.sort_by_key(|e| e.range.start.total());
        self.max_span = events.iter().map(|e| e.range.end.date.to_days() - e.range.start.date.to_days()).max().unwrap_or(0);
        if self.selected.as_ref().is_some_and(|id| !events.iter().any(|e| &e.id == id)) {
            self.selected = None;
        }
        self.events = events;
        self.drag = None;
        self.rebuild_agenda();
        cx.notify();
    }

    pub fn set_view(&mut self, view: CalView, cx: &mut Context<Self>) {
        self.view = view;
        self.drag = None;
        cx.notify();
    }

    /// Come `set_view`, ma se la vista cambia emette `CalendarEvent::ViewChanged`: è ciò che fa il selettore della
    /// barra, e serve alle scorciatoie dell'app che cambiano vista come farebbe l'utente.
    pub fn select_view(&mut self, view: CalView, cx: &mut Context<Self>) {
        let changed = self.view != view;
        self.set_view(view, cx);
        if changed {
            cx.emit(CalendarEvent::ViewChanged(view));
        }
    }

    /// Data mostrata: il mese, la settimana o il primo giorno dell'agenda la contengono.
    /// Cambiando settimana il trascinamento in corso si annulla: le colonne sotto il puntatore sono altri giorni.
    pub fn set_anchor(&mut self, anchor: CalDate, cx: &mut Context<Self>) {
        if anchor.week_start() != self.anchor.week_start() {
            self.drag = None;
        }
        self.anchor = anchor;
        self.rebuild_agenda();
        self.agenda_scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    /// Oggi e l'ora in minuti: evidenzia il giorno e disegna la linea dell'ora corrente.
    pub fn set_today(&mut self, today: CalDate, minute: i32, cx: &mut Context<Self>) {
        self.today = Some((today, minute));
        cx.notify();
    }

    /// Ore visibili nella settimana, `from < to`, entro 0..=24.
    pub fn set_hours(&mut self, from: i32, to: i32, cx: &mut Context<Self>) {
        let from = from.clamp(0, 23);
        self.hours = (from, to.clamp(from + 1, 24));
        cx.notify();
    }

    /// Passo di aggancio in minuti (predefinito 15).
    pub fn snap(mut self, minutes: i32) -> Self {
        self.snap = minutes.max(1);
        self
    }

    pub fn set_snap(&mut self, minutes: i32, cx: &mut Context<Self>) {
        self.snap = minutes.max(1);
        cx.notify();
    }

    pub fn set_labels(&mut self, labels: CalLabels, cx: &mut Context<Self>) {
        self.labels = labels;
        cx.notify();
    }

    /// Chip di filtro sotto la toolbar; le categorie spente nascondono gli eventi della loro tinta.
    pub fn set_categories(&mut self, categories: Vec<CalCategory>, cx: &mut Context<Self>) {
        self.categories = categories;
        self.rebuild_agenda();
        cx.notify();
    }

    pub fn categories(&self) -> &[CalCategory] {
        &self.categories
    }

    /// Legenda dei tipi di evento, a destra della riga dei filtri.
    pub fn set_legend(&mut self, legend: Vec<CalLegendItem>, cx: &mut Context<Self>) {
        self.legend = legend;
        cx.notify();
    }

    pub fn select(&mut self, id: Option<SharedString>, cx: &mut Context<Self>) {
        self.selected = id;
        cx.notify();
    }

    /// Azioni della barra di selezione (cambio categoria, elimina…): l'app costruisce i suoi pulsanti per l'evento scelto.
    /// La barra compare sopra la griglia quando c'è una selezione; Canc/Backspace emettono `CalendarEvent::Delete`, Esc deseleziona.
    pub fn set_selection_actions(&mut self, f: impl Fn(&CalEvent, &mut Window, &mut App) -> AnyElement + 'static, cx: &mut Context<Self>) {
        self.selection_actions = Some(Rc::new(f));
        cx.notify();
    }

    pub fn view(&self) -> CalView {
        self.view
    }

    pub fn anchor(&self) -> CalDate {
        self.anchor
    }

    pub fn selected(&self) -> Option<&SharedString> {
        self.selected.as_ref()
    }

    /// Rettangolo (finestra) delle colonne dei giorni della settimana all'ultimo fotogramma.
    pub fn grid_bounds(&self) -> Bounds<Pixels> {
        self.probe.cols.get()
    }

    /// Altezza di un'ora in pixel all'ultimo fotogramma.
    pub fn hour_height(&self) -> f32 {
        self.hour_h()
    }

    fn snap_cfg(&self) -> Snap {
        Snap { step: self.snap, default_len: self.snap.max(60) }
    }

    fn hour_h(&self) -> f32 {
        let (from, to) = self.hours;
        let h = self.probe.body_h.get();
        if h > 0. { (h / (to - from) as f32).max(week::MIN_HOUR_H) } else { week::MIN_HOUR_H * 1.4 }
    }

    fn rebuild_agenda(&mut self) {
        let from = self.anchor.week_start();
        let mut last = None;
        self.agenda = self
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.range.end.date >= from && self.tint_visible(e.tint))
            .map(|(i, e)| {
                let first = last != Some(e.range.start.date);
                last = Some(e.range.start.date);
                (i, first)
            })
            .collect();
    }

    /// Indici degli eventi che possono toccare i giorni `[from, to]` (ordinati per inizio).
    fn candidates(&self, from: CalDate, to: CalDate) -> std::ops::Range<usize> {
        let lo = from.add_days(-self.max_span);
        let a = self.events.partition_point(|e| e.range.start.date < lo);
        let b = self.events.partition_point(|e| e.range.start.date <= to);
        a..b.max(a)
    }

    fn events_on(&self, day: CalDate) -> impl Iterator<Item = (usize, &CalEvent)> {
        self.candidates(day, day).filter_map(move |i| {
            let e = &self.events[i];
            (e.range.touches_day(day, e.all_day) && self.tint_visible(e.tint)).then_some((i, e))
        })
    }

    fn go(&mut self, to: CalDate, cx: &mut Context<Self>) {
        self.set_anchor(to, cx);
        cx.emit(CalendarEvent::Navigate(to));
    }

    fn step(&mut self, dir: i32, cx: &mut Context<Self>) {
        let to = match self.view {
            CalView::Month => self.anchor.add_months(dir),
            CalView::Week | CalView::Agenda => self.anchor.add_days(7 * i64::from(dir)),
        };
        self.go(to, cx);
    }
}

impl Render for Calendar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let bar = self.selection_bar(window, cx);
        let body = match self.view {
            CalView::Week => self.render_week(window, cx).into_any_element(),
            CalView::Month => self.render_month(window, cx).into_any_element(),
            CalView::Agenda => self.render_agenda(window, cx).into_any_element(),
        };
        div()
            .id("kosmos-calendar")
            .track_focus(&self.focus)
            .capture_any_mouse_down(cx.listener(|this, _, window, cx| window.focus(&this.focus, cx)))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.selection_keys(ev.keystroke.key.as_str(), cx)))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .bg(p.surface)
            .child(self.render_toolbar(cx))
            .children(self.render_filters(window, cx))
            .children(bar)
            .child(body)
    }
}
