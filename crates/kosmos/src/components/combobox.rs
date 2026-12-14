use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::IndexPath;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::select::{SearchableVec, Select, SelectEvent, SelectState};
use crate::inspect::{Inspect, Probe, Role};
use crate::{Kosmos, Labels};

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type State = SelectState<SearchableVec<SharedString>>;

struct Inner {
    state: Entity<State>,
    options: Rc<RefCell<Vec<SharedString>>>,
    on_change: Rc<RefCell<Option<OnChange>>>,
    _sub: Subscription,
}

/// Scelta di una voce da un elenco lungo, con ricerca per digitazione: tendina di gpui-component (frecce, Invio e Esc
/// compresi) vestita dai token. Senza entità: la voce scelta (indice) la passa la vista a ogni render e `on_change`
/// riceve l'indice nell'elenco originale, mai col filtro in mezzo, una volta per scelta.
#[derive(IntoElement)]
pub struct Combobox {
    id: SharedString,
    options: Vec<SharedString>,
    selected: Option<usize>,
    placeholder: Option<SharedString>,
    width: Option<Pixels>,
    disabled: bool,
    on_change: Option<OnChange>,
}

impl Combobox {
    pub fn new(id: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>, selected: Option<usize>) -> Self {
        Self { id: id.into(), options: options.into_iter().map(Into::into).collect(), selected, placeholder: None, width: None, disabled: false, on_change: None }
    }

    /// Testo con nessuna voce scelta (default: «Scegli…» dai testi dell'app).
    pub fn placeholder(mut self, p: impl Into<SharedString>) -> Self {
        self.placeholder = Some(p.into());
        self
    }

    pub fn width(mut self, w: Pixels) -> Self {
        self.width = Some(w);
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (options, selected) = (self.options.clone(), self.selected.filter(|i| *i < self.options.len()));
        let inner = window.use_keyed_state(ElementId::NamedChild(ElementId::from(self.id.clone()).into(), "combo".into()), cx, |window, cx| {
            let state = cx.new(|cx| State::new(SearchableVec::new(options.clone()), selected.map(|i| IndexPath::default().row(i)), window, cx).searchable(true));
            let (opts, slot) = (Rc::new(RefCell::new(options.clone())), Rc::new(RefCell::new(None::<OnChange>)));
            let (o, s) = (opts.clone(), slot.clone());
            let sub = window.subscribe(&state, cx, move |_, ev: &SelectEvent<SearchableVec<SharedString>>, window, cx| {
                let SelectEvent::Confirm(Some(label)) = ev else { return };
                let at = o.borrow().iter().position(|x| x == label);
                let f = s.borrow().clone();
                if let (Some(at), Some(f)) = (at, f) {
                    f(at, window, cx);
                }
            });
            Inner { state, options: opts, on_change: slot, _sub: sub }
        });
        let (state, opts, slot) = {
            let i = inner.read(cx);
            (i.state.clone(), i.options.clone(), i.on_change.clone())
        };
        *slot.borrow_mut() = self.on_change;
        if *opts.borrow() != self.options {
            *opts.borrow_mut() = self.options.clone();
            let items = SearchableVec::new(self.options.clone());
            state.update(cx, |s, cx| s.set_items(items, window, cx));
        }
        // L'app comanda: una scelta diversa da quella mostrata (azzeramento, altro controllo) si riflette.
        // `selected_index` è il cursore della lista, non la scelta fatta: si confronta il valore confermato.
        let shown = state.read(cx).selected_value().and_then(|v| self.options.iter().position(|o| o == v));
        if shown != selected {
            state.update(cx, |s, cx| s.set_selected_index(selected.map(|i| IndexPath::default().row(i)), window, cx));
        }
        let k = *Kosmos::get(cx);
        let (s, c) = (k.theme.shape, k.theme.controls);
        let placeholder = self.placeholder.unwrap_or_else(|| Labels::get(cx).input.choose_option.clone());
        let text = selected.map(|i| self.options[i].clone()).unwrap_or_else(|| placeholder.clone());
        let disabled = self.disabled;
        div()
            .w(self.width.unwrap_or(s.control_h * 6.))
            .flex_none()
            .probe(|| Probe::new(Role::Combobox).id(&ElementId::from(self.id.clone())).text(text).interactive(true).focusable(!disabled).disabled(disabled))
            .child(Select::new(&state).placeholder(placeholder).disabled(disabled).h(s.control_h).rounded(c.field_radius.px(&s)))
    }
}
