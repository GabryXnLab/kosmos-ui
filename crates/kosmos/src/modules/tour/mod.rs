//! `Tour`: coachmark del primo avvio. Un velo lascia in luce il bersaglio, la scheda sta accanto con freccia,
//! «n di N», Indietro / Avanti / Salta. Non salva niente: emette [`TourEvent`] e l'app decide se ricordare il
//! completamento. Esc salta, Invio avanza. Con il movimento ridotto la scheda compare senza dissolvenza.
//!
//! L'app marca i bersagli con [`tour_anchor`] (o [`tour_anchor_probe`]) e mette l'entità come ultimo figlio di un
//! contenitore a finestra intera (il velo si disegna sopra tutto): `cx.new(|cx| Tour::new(steps, window, cx))`.

mod anchor;
mod flow;
mod place;
mod view;

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::Placement;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub use anchor::{anchor_bounds as tour_anchor_bounds, tour_anchor, tour_anchor_probe};
pub use flow::TourEvent;
pub use place::{Coach, center_coach, place_coach, scrim_rects};

use flow::Flow;

/// Un passo: `anchor` è la chiave data a `tour_anchor`.
#[derive(Clone)]
pub struct TourStep {
    pub(crate) anchor: SharedString,
    pub(crate) title: SharedString,
    pub(crate) text: SharedString,
    pub(crate) placement: Placement,
}

impl TourStep {
    /// Di partenza la scheda sta sotto il bersaglio (`Placement::Bottom`).
    pub fn new(anchor: impl Into<SharedString>, title: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self { anchor: anchor.into(), title: title.into(), text: text.into(), placement: Placement::Bottom }
    }

    /// Lato preferito; se non c'è spazio la scheda si ribalta sul lato opposto.
    pub fn placement(mut self, p: Placement) -> Self {
        self.placement = p;
        self
    }
}

/// Testi dei pulsanti e del contatore. `Tour` e `TourCard` senza testi propri leggono `Labels::tour`.
#[derive(Clone, Debug, PartialEq)]
pub struct TourLabels {
    pub next: SharedString,
    pub back: SharedString,
    pub skip: SharedString,
    pub done: SharedString,
    /// Tra i due numeri: «1 di 4».
    pub of: SharedString,
    pub close: SharedString,
    /// Intestazione di `TourCard`; contiene `{guide}`, `{n}` e `{total}`.
    pub step_of: SharedString,
    /// Etichetta del bersaglio in `TourCard`.
    pub on_screen: SharedString,
}

impl TourLabels {
    pub fn italian() -> Self {
        Self {
            next: "Avanti".into(),
            back: "Indietro".into(),
            skip: "Salta".into(),
            done: "Fine".into(),
            of: "di".into(),
            close: "Chiudi".into(),
            step_of: "{guide} · passo {n} di {total}".into(),
            on_screen: "Nella schermata".into(),
        }
    }

    pub fn english() -> Self {
        Self {
            next: "Next".into(),
            back: "Back".into(),
            skip: "Skip".into(),
            done: "Done".into(),
            of: "of".into(),
            close: "Close".into(),
            step_of: "{guide} · step {n} of {total}".into(),
            on_screen: "On screen".into(),
        }
    }
}

impl Default for TourLabels {
    fn default() -> Self {
        Self::italian()
    }
}

pub struct Tour {
    steps: Vec<TourStep>,
    flow: Flow,
    labels: TourLabels,
    focus: FocusHandle,
    restore_focus: Option<WeakFocusHandle>,
    /// Misura della scheda scritta dal disegno e riletta al fotogramma dopo (la scheda è alta quanto il suo testo).
    card: Rc<Cell<Size<Pixels>>>,
}

impl EventEmitter<TourEvent> for Tour {}

impl Tour {
    pub fn new(steps: Vec<TourStep>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let flow = Flow::new(steps.len());
        Self { steps, flow, labels: crate::labels::Labels::get(cx).tour.clone(), focus: cx.focus_handle(), restore_focus: None, card: Rc::default() }
    }

    pub fn labels(mut self, labels: TourLabels) -> Self {
        self.labels = labels;
        self
    }

    pub fn is_active(&self) -> bool {
        self.flow.is_active()
    }

    /// Passo mostrato (da 0).
    pub fn step(&self) -> usize {
        self.flow.at()
    }

    /// Parte dal primo passo, prende il fuoco (lo restituisce a `stop`/fine) ed emette `StepChanged(0)`.
    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Riavviato mentre è aperto, il fuoco da restituire resta quello di prima: ora ce l'ha il tour.
        let restarted = self.flow.is_active();
        if let Some(ev) = self.flow.start() {
            if !restarted {
                self.restore_focus = window.focused(cx).map(|h| h.downgrade());
            }
            window.focus(&self.focus, cx);
            cx.emit(ev);
            cx.notify();
        }
    }

    /// Chiude senza eventi (l'app ha già deciso).
    pub fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.flow.is_active() {
            self.flow.stop();
            self.release_focus(window, cx);
            cx.notify();
        }
    }

    pub fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ev = self.flow.next();
        self.settle(ev, window, cx);
    }

    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ev = self.flow.prev();
        self.settle(ev, window, cx);
    }

    pub fn skip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ev = self.flow.skip();
        self.settle(ev, window, cx);
    }

    fn settle(&mut self, ev: Option<TourEvent>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ev) = ev else { return };
        if !self.flow.is_active() {
            self.release_focus(window, cx);
        } else {
            // Il bottone premuto è del passo di prima e si smonta: i tasti tornano al tour.
            window.focus(&self.focus, cx);
        }
        cx.emit(ev);
        cx.notify();
    }

    fn release_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(h) = self.restore_focus.take().and_then(|h| h.upgrade()) {
            window.focus(&h, cx);
        }
    }
}
