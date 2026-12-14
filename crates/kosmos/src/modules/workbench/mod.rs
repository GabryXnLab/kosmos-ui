//! Banco strumenti: barra superiore, ispettore dei parametri, pannelli dei risultati (griglia o schede), guida «Come si usa»
//! e console richiudibile in basso. Senza i dati v2 (`back`, `icon`, `category`, `guide`, `settings`, `set_panels`) resta il banco classico.

mod bar;
mod fold;
mod guide;
mod panels;
mod plan;
mod render;
mod steps;
mod types;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::PageState;
use super::layout::available_width;
use super::measure::container_width;
use crate::{Console, ConsoleEvent, Crumb, IconSource, ParamEvent, ParamInspector};

pub use guide::{Guide, GuideExample, GuideSection};
pub use panels::Panel;
pub use plan::{GuideMode, InspectorPlacement, PanelMode, WorkbenchPlan, field_span, inspector_shown, workbench_plan, workbench_plan_for};
pub use types::{Readout, ResultTab, ResultView, Step};

#[derive(Clone, Debug, PartialEq)]
pub enum WorkbenchEvent {
    /// Azione principale (o «Riprova» dallo stato d'errore).
    Run,
    /// Azione secondaria, con l'id dato a [`Workbench::command`].
    Command(SharedString),
    /// «Prova con questo» della guida: il testo dell'esempio, da scrivere nel parametro principale.
    UseExample(SharedString),
    Param(ParamEvent),
    Console(ConsoleEvent),
}

type Back = Rc<dyn Fn(&mut Window, &mut App)>;
type CrumbClick = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

pub struct Workbench {
    title: SharedString,
    description: Option<SharedString>,
    run_label: Option<SharedString>,
    actions: Vec<(SharedString, SharedString)>,
    explanation: Option<SharedString>,
    explain_on: bool,
    back: Option<Back>,
    icon: Option<IconSource>,
    category: Option<SharedString>,
    crumbs: Option<(Vec<Crumb>, CrumbClick)>,
    settings: Option<bar::SettingsContent>,
    fields: Option<bar::SettingsContent>,
    guide: Option<Guide>,
    guide_open: bool,
    /// Scelta dell'utente; `None` = secondo la larghezza.
    inspector_user: Option<bool>,
    placement: InspectorPlacement,
    /// Campi in alto ridotti a una striscia (dopo un lancio), per lasciare l'altezza all'esito.
    fields_folded: bool,
    inspector: Entity<ParamInspector>,
    console: Entity<Console>,
    console_open: bool,
    console_shown: bool,
    results: Vec<ResultTab>,
    panels: Vec<Panel>,
    selected: usize,
    readouts: Vec<Readout>,
    state: PageState,
    _subs: Vec<Subscription>,
}

impl EventEmitter<WorkbenchEvent> for Workbench {}

impl Workbench {
    pub fn new(title: impl Into<SharedString>, inspector: Entity<ParamInspector>, console: Entity<Console>, cx: &mut Context<Self>) -> Self {
        let subs = vec![
            cx.subscribe(&inspector, |_, _, ev: &ParamEvent, cx| cx.emit(WorkbenchEvent::Param(ev.clone()))),
            cx.subscribe(&console, |_, _, ev: &ConsoleEvent, cx| cx.emit(WorkbenchEvent::Console(ev.clone()))),
        ];
        Self {
            title: title.into(),
            description: None,
            run_label: None,
            actions: Vec::new(),
            explanation: None,
            explain_on: false,
            back: None,
            icon: None,
            category: None,
            crumbs: None,
            settings: None,
            fields: None,
            guide: None,
            guide_open: false,
            inspector_user: None,
            placement: InspectorPlacement::Side,
            fields_folded: false,
            inspector,
            console,
            console_open: true,
            console_shown: true,
            results: Vec::new(),
            panels: Vec::new(),
            selected: 0,
            readouts: Vec::new(),
            state: PageState::Ready,
            _subs: subs,
        }
    }

    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Testo dell'azione principale; senza, `WorkbenchLabels::run`.
    pub fn run_label(mut self, l: impl Into<SharedString>) -> Self {
        self.run_label = Some(l.into());
        self
    }

    /// Azione secondaria (es. «Esporta»); emette `WorkbenchEvent::Command(id)`. Nella barra compatta sta nel menu ⋯.
    pub fn command(mut self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.actions.push((id.into(), label.into()));
        self
    }

    /// Console aperta (predefinito) o chiusa all'avvio; l'utente la apre e chiude dal pulsante in barra. Chiusa lascia ai risultati
    /// tutta l'altezza: per le scene (simulazioni 2D/3D) che non devono essere tagliate.
    pub fn console_open(mut self, open: bool) -> Self {
        self.console_open = open;
        self
    }

    /// `false` = banco senza console: niente pannello né pulsante, ai risultati tutta l'altezza (di partenza `true`).
    pub fn console(mut self, shown: bool) -> Self {
        self.console_shown = shown;
        self
    }

    /// Testo del pannello «Spiega»; senza, l'interruttore non compare.
    pub fn explanation(mut self, text: impl Into<SharedString>) -> Self {
        self.explanation = Some(text.into());
        self
    }

    pub fn set_explanation(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.explanation = Some(text.into());
        cx.notify();
    }

    /// Barra compatta: freccia indietro (tooltip con `Alt ←`) davanti al titolo; di solito chiama `NavHistory::back`.
    pub fn back(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.back = Some(Rc::new(f));
        self
    }

    /// Barra compatta: riquadro con l'icona dello strumento accanto al titolo.
    pub fn icon(mut self, i: impl Into<IconSource>) -> Self {
        self.icon = Some(i.into());
        self
    }

    /// Barra compatta: categoria a pillola accanto al titolo («Algebra»).
    pub fn category(mut self, c: impl Into<SharedString>) -> Self {
        self.category = Some(c.into());
        self
    }

    /// Percorso sopra la barra («Strumenti › Algebra › Disequazioni»); l'ultima voce è la pagina corrente.
    pub fn breadcrumb(mut self, crumbs: impl IntoIterator<Item = Crumb>, on_click: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.crumbs = Some((crumbs.into_iter().collect(), Rc::new(on_click)));
        self
    }

    /// Barra compatta: l'ingranaggio apre questo contenuto in un `Popover` (campi, interruttori delle impostazioni dello strumento).
    pub fn settings(mut self, content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.settings = Some(Rc::new(content));
        self
    }

    /// Colonna dei campi di un form proprio al posto dell'ispettore: stessa card a sinistra, senza intestazione. I valori
    /// restano dell'app; `ParamInspector` serve ancora per i parametri messi nel suo gruppo senza titolo.
    pub fn fields(mut self, content: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.fields = Some(Rc::new(content));
        self
    }

    /// Dove stanno i campi: `Side` (predefinito) colonna a sinistra, `Top` card in alto con i campi dell'ispettore (o di `fields`) in
    /// griglia a 1-3 colonne e i risultati a tutta larghezza sotto.
    pub fn inspector_placement(mut self, p: InspectorPlacement) -> Self {
        self.placement = p;
        self
    }

    /// Guida «Come si usa»: il «?» della barra la apre accanto ai risultati (o sopra, se non c'è spazio).
    pub fn guide(mut self, g: Guide) -> Self {
        self.guide = Some(g);
        self
    }

    /// Guida aperta all'avvio.
    pub fn guide_open(mut self, open: bool) -> Self {
        self.guide_open = open;
        self
    }

    pub fn set_results<T: Into<ResultTab>>(&mut self, results: impl IntoIterator<Item = T>, cx: &mut Context<Self>) {
        self.results = results.into_iter().map(Into::into).collect();
        self.selected = clamp_tab(self.selected, self.results.len());
        cx.notify();
    }

    /// Pannelli dei risultati (hanno la precedenza sulle schede di `set_results`): griglia a 12 colonne, schede sotto `compact_below`.
    pub fn set_panels(&mut self, panels: impl IntoIterator<Item = Panel>, cx: &mut Context<Self>) {
        self.panels = panels.into_iter().collect();
        self.selected = clamp_tab(self.selected, self.panels.len());
        cx.notify();
    }

    pub fn set_readouts(&mut self, readouts: Vec<Readout>, cx: &mut Context<Self>) {
        self.readouts = readouts;
        cx.notify();
    }

    /// `Loading` disegna lo scheletro, `Error` lo stato d'errore con «Riprova» (emette `Run`);
    /// l'azione del `PageState` non si usa: un banco ha un solo modo di riprovare.
    ///
    /// Con i campi in alto (`InspectorPlacement::Top`) `Loading` li riduce a una striscia col riepilogo dei valori, così
    /// l'esito ha tutta l'altezza; `Error` li riapre. L'utente li riapre o li riduce dalla striscia o dalla card.
    pub fn set_state(&mut self, state: PageState, cx: &mut Context<Self>) {
        match &state {
            PageState::Loading => self.fields_folded = true,
            PageState::Error { .. } => self.fields_folded = false,
            _ => {}
        }
        self.state = state;
        cx.notify();
    }

    /// Riduce (`true`) o riapre i campi in alto da codice; senza effetto con i campi a lato.
    pub fn set_fields_folded(&mut self, folded: bool, cx: &mut Context<Self>) {
        self.fields_folded = folded;
        cx.notify();
    }

    pub fn fields_folded(&self) -> bool {
        self.fields_folded
    }

    fn tab_count(&self) -> usize {
        if self.panels.is_empty() { self.results.len() } else { self.panels.len() }
    }
}

/// Indice di scheda valido per `len` schede (0 se non ce ne sono).
fn clamp_tab(selected: usize, len: usize) -> usize {
    selected.min(len.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::steps::{step_badge, step_number, verification};
    use crate::labels::WorkbenchLabels;
    use super::{Readout, ResultTab, ResultView, Step, clamp_tab};
    use crate::Tone;

    #[test]
    fn clamp_tab_keeps_index_in_range() {
        assert_eq!(clamp_tab(0, 0), 0);
        assert_eq!(clamp_tab(5, 2), 1);
        assert_eq!(clamp_tab(1, 3), 1);
    }

    #[test]
    fn verification_pill_says_unverified() {
        let l = WorkbenchLabels::italian();
        assert_eq!(verification(Some(true), &l), Some(("verificato".into(), Tone::Ok)));
        assert_eq!(verification(Some(false), &l), Some(("non verificato".into(), Tone::Warn)));
        assert_eq!(verification(None, &l), None);
        let en = WorkbenchLabels::english();
        assert_eq!(verification(Some(false), &en).map(|v| v.0), Some("unverified".into()));
    }

    #[test]
    fn explicit_badge_wins_over_verified() {
        let l = WorkbenchLabels::italian();
        let st = Step::new("t", "d").verified(true).badge("esatto", Tone::Info);
        assert_eq!(step_badge(&st, &l), Some(("esatto".into(), Tone::Info)));
        assert_eq!(step_badge(&Step::new("t", "d").verified(true), &l), Some(("verificato".into(), Tone::Ok)));
        assert_eq!(step_badge(&Step::new("t", "d"), &l), None);
    }

    #[test]
    fn steps_are_numbered_from_one() {
        assert_eq!([0, 1, 9].map(step_number), ["1", "2", "10"]);
    }

    #[test]
    fn default_titles_by_kind() {
        let l = WorkbenchLabels::italian();
        let view = ResultView::Steps(vec![Step::new("a", "b").verified(false)]);
        assert_eq!(view.default_title(&l).as_ref(), "Passaggi");
        let tab: ResultTab = view.into();
        assert!(tab.title.is_none());
        assert_eq!(ResultView::Steps(vec![]).titled("Derivata").title.as_deref(), Some("Derivata"));
    }

    #[test]
    fn step_builder_sets_verification() {
        assert_eq!(Step::new("t", "d").verified, None);
        assert_eq!(Step::new("t", "d").verified(true).verified, Some(true));
    }

    #[test]
    fn readout_numeric_and_text_constructors() {
        let n = Readout::new("T", Some(0.5), "s");
        assert_eq!((n.value, n.text.clone(), n.unit.as_ref()), (Some(0.5), None, "s"));
        let t = Readout::text("Esito", "verificato", "");
        assert_eq!((t.value, t.text.as_deref()), (None, Some("verificato")));
    }

    #[gpui_kit::test]
    fn console_open_is_a_builder_open_by_default(cx: &mut gpui_kit::TestAppContext) {
        use crate::{Console, ParamInspector};
        use gpui_kit::AppContext as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::install(crate::presets::athena(), true, cx);
        });
        let window = cx.add_window(|_, _| ParamInspector::new());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window.into(), cx);
        let (open, closed) = vcx.update(|w, cx| {
            let (i, c) = (cx.new(|_| ParamInspector::new()), cx.new(|cx| Console::new(w, cx)));
            let open = cx.new(|cx| super::Workbench::new("a", i.clone(), c.clone(), cx));
            let closed = cx.new(|cx| super::Workbench::new("b", i, c, cx).console_open(false));
            (open.read(cx).console_open, closed.read(cx).console_open)
        });
        assert!(open && !closed);
    }

    #[gpui_kit::test]
    fn console_is_shown_by_default_and_can_be_removed(cx: &mut gpui_kit::TestAppContext) {
        use crate::{Console, ParamInspector};
        use gpui_kit::AppContext as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::install(crate::presets::athena(), true, cx);
        });
        let window = cx.add_window(|_, _| ParamInspector::new());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window.into(), cx);
        let (with, without) = vcx.update(|w, cx| {
            let (i, c) = (cx.new(|_| ParamInspector::new()), cx.new(|cx| Console::new(w, cx)));
            let with = cx.new(|cx| super::Workbench::new("a", i.clone(), c.clone(), cx));
            let without = cx.new(|cx| super::Workbench::new("b", i, c, cx).console(false));
            (with.read(cx).console_shown, without.read(cx).console_shown)
        });
        assert!(with && !without);
    }

    #[gpui_kit::test]
    fn inspector_column_only_with_parameters(cx: &mut gpui_kit::TestAppContext) {
        use crate::{Param, ParamInspector};
        use gpui_kit::AppContext as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::install(crate::presets::athena(), true, cx);
        });
        let window = cx.add_window(|_, _| ParamInspector::new());
        let mut vcx = gpui_kit::VisualTestContext::from_window(window.into(), cx);
        let (empty, filled, emptied) = vcx.update(|w, cx| {
            let i = cx.new(|_| ParamInspector::new());
            let empty = i.read(cx).is_empty();
            i.update(cx, |i, cx| i.add_group("g", vec![Param::new("a", "A", 0.0, 1.0, 0.5)], w, cx));
            let filled = !i.read(cx).is_empty();
            i.update(cx, |i, cx| i.remove_group("g", cx));
            (empty, filled, i.read(cx).is_empty())
        });
        assert!(empty && filled && emptied);
    }
}
