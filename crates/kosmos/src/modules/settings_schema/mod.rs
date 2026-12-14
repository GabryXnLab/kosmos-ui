//! Impostazioni generate da uno schema (RQ-04 parte 3): ogni voce di catalogo diventa una riga di [`SettingsForm`] con
//! valore efficace e origine, ambiti, rischio e costo, gesto forte per alzare il rischio, cronologia e ripristino; in
//! cima il riepilogo delle impostazioni allentate. Sola vista ed eventi: valori, origini e cronologia li possiede l'app
//! (ogni riga è [`SettingRow::controlled`]), l'autenticazione del gesto la fa l'app.

mod labels;
mod view;

pub use labels::SchemaLabels;

use gpui_kit::prelude::*;
use gpui_kit::*;
use std::rc::Rc;

use super::settings_form::{SettingChanged, SettingControl, SettingRow, SettingValue, SettingsForm, SettingsSection};
use crate::Tone;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingScope {
    All,
    Host,
    Project,
    /// Vale per la sessione in corso, senza riavvio.
    Live,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueOrigin {
    Default,
    Scope(SettingScope),
    /// Fonte dell'app (testo suo).
    Other(SharedString),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskLevel {
    None,
    Low,
    Medium,
    High,
}

impl RiskLevel {
    pub fn tone(self) -> Tone {
        match self {
            Self::None => Tone::Ok,
            Self::Low => Tone::Info,
            Self::Medium => Tone::Warn,
            Self::High => Tone::Err,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Risk {
    pub level: RiskLevel,
    /// Spiegazione, testo dell'app.
    pub text: Option<SharedString>,
}

impl Risk {
    pub fn new(level: RiskLevel) -> Self {
        Self { level, text: None }
    }

    pub fn text(mut self, t: impl Into<SharedString>) -> Self {
        self.text = Some(t.into());
        self
    }
}

/// Rischio in funzione del valore (la regola `rischio(valore)` del catalogo).
type RiskFn = Rc<dyn Fn(&SettingValue) -> Risk>;

/// Gesto forte. L'app lo chiede prima di alzare il rischio; Kosmos ne mostra lo stato, non lo esegue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Confirm,
    Fingerprint,
    Passkey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: SharedString,
    pub when: SharedString,
    /// Valore e autore già come testo (dati dell'app).
    pub value: SharedString,
    pub by: Option<SharedString>,
}

impl HistoryEntry {
    pub fn new(id: impl Into<SharedString>, when: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self { id: id.into(), when: when.into(), value: value.into(), by: None }
    }

    pub fn by(mut self, b: impl Into<SharedString>) -> Self {
        self.by = Some(b.into());
        self
    }
}

/// Voce di catalogo. `control` dà il tipo e il valore efficace iniziale; `default` è il valore dello schema.
/// Rischio e gesto valgono per i controlli con valore leggibile (`Switch`, `Choice`, `Number`, `List`): testo e
/// cursore cambiano da soli nel loro stato, per loro il rischio si calcola sul default.
pub struct SettingSpec {
    key: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    control: SettingControl,
    default: SettingValue,
    scopes: Vec<SettingScope>,
    origin: ValueOrigin,
    risk: Option<RiskFn>,
    cost: Option<SharedString>,
    gesture: Option<Gesture>,
    history: Vec<HistoryEntry>,
}

impl SettingSpec {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>, control: SettingControl, default: SettingValue) -> Self {
        Self { key: key.into(), label: label.into(), description: None, control, default, scopes: Vec::new(), origin: ValueOrigin::Default, risk: None, cost: None, gesture: None, history: Vec::new() }
    }

    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    pub fn scopes(mut self, s: impl IntoIterator<Item = SettingScope>) -> Self {
        self.scopes = s.into_iter().collect();
        self
    }

    pub fn origin(mut self, o: ValueOrigin) -> Self {
        self.origin = o;
        self
    }

    pub fn risk(mut self, f: impl Fn(&SettingValue) -> Risk + 'static) -> Self {
        self.risk = Some(Rc::new(f));
        self
    }

    /// Costo del valore, testo dell'app («≈ 0,02 € l'ora»), accanto al rischio.
    pub fn cost(mut self, c: impl Into<SharedString>) -> Self {
        self.cost = Some(c.into());
        self
    }

    pub fn gesture(mut self, g: Gesture) -> Self {
        self.gesture = Some(g);
        self
    }

    pub fn history(mut self, h: Vec<HistoryEntry>) -> Self {
        self.history = h;
        self
    }
}

pub struct SchemaSection {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub specs: Vec<SettingSpec>,
}

impl SchemaSection {
    pub fn new(title: impl Into<SharedString>, specs: Vec<SettingSpec>) -> Self {
        Self { title: title.into(), description: None, specs }
    }

    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SchemaEvent {
    /// Valore chiesto: non alza il rischio, o il gesto è stato concesso con [`SettingsSchema::confirm`].
    Change { key: SharedString, value: SettingValue },
    /// Il valore alzerebbe il rischio: l'app chiede il gesto e chiude con [`SettingsSchema::confirm`].
    ConfirmRequested { key: SharedString, value: SettingValue, gesture: Gesture },
    /// «Ripristina» su una voce della cronologia.
    Rollback { key: SharedString, id: SharedString },
}

pub(super) struct Entry {
    pub(super) key: SharedString,
    pub(super) label: SharedString,
    pub(super) default: SettingValue,
    pub(super) value: Option<SettingValue>,
    pub(super) scopes: Vec<SettingScope>,
    pub(super) origin: ValueOrigin,
    pub(super) risk: Option<RiskFn>,
    pub(super) cost: Option<SharedString>,
    pub(super) gesture: Option<Gesture>,
    pub(super) history: Vec<HistoryEntry>,
    pub(super) history_open: bool,
    pub(super) pending: Option<SettingValue>,
}

impl Entry {
    /// Rischio del valore efficace (il default se il valore non è leggibile).
    pub(super) fn risk_now(&self) -> Option<Risk> {
        self.risk.as_ref().map(|f| f(self.value.as_ref().unwrap_or(&self.default)))
    }

    fn loosened(&self) -> bool {
        self.risk.as_ref().is_some_and(|f| f(self.value.as_ref().unwrap_or(&self.default)).level > f(&self.default).level)
    }

    fn raises(&self, to: &SettingValue) -> bool {
        self.risk.as_ref().is_some_and(|f| f(to).level > f(self.value.as_ref().unwrap_or(&self.default)).level)
    }
}

/// Da schema: [`SettingsForm`] con righe controllate e i dati del catalogo accanto al valore.
pub struct SettingsSchema {
    pub(super) form: Entity<SettingsForm>,
    pub(super) entries: Vec<Entry>,
    _sub: Subscription,
}

impl EventEmitter<SchemaEvent> for SettingsSchema {}

impl SettingsSchema {
    pub fn new(sections: Vec<SchemaSection>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this = cx.weak_entity();
        let mut entries = Vec::new();
        let mut form_sections = Vec::new();
        for sec in sections {
            let mut rows = Vec::new();
            for spec in sec.specs {
                let i = entries.len();
                let (w1, w2) = (this.clone(), this.clone());
                let mut row = SettingRow::new(spec.key.clone(), spec.label.clone(), spec.control)
                    .controlled()
                    .meta(move |w, cx| view::meta(&w1, i, w, cx))
                    .below(move |w, cx| view::below(&w2, i, w, cx));
                if let Some(d) = spec.description {
                    row = row.description(d);
                }
                rows.push(row);
                entries.push(Entry {
                    key: spec.key,
                    label: spec.label,
                    default: spec.default,
                    value: None,
                    scopes: spec.scopes,
                    origin: spec.origin,
                    risk: spec.risk,
                    cost: spec.cost,
                    gesture: spec.gesture,
                    history: spec.history,
                    history_open: false,
                    pending: None,
                });
            }
            let mut s = SettingsSection::new(sec.title, rows);
            s.description = sec.description;
            form_sections.push(s);
        }
        let form = cx.new(|cx| SettingsForm::new(form_sections, window, cx));
        for e in &mut entries {
            e.value = form.read(cx).value(&e.key);
        }
        let sub = cx.subscribe(&form, |t, _, ev: &SettingChanged, cx| t.requested(ev.id.clone(), ev.value.clone(), cx));
        Self { form, entries, _sub: sub }
    }

    fn entry(&mut self, key: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.key == key)
    }

    fn requested(&mut self, key: SharedString, value: SettingValue, cx: &mut Context<Self>) {
        let Some(e) = self.entry(&key) else { return };
        match e.gesture {
            Some(gesture) if e.raises(&value) => {
                e.pending = Some(value.clone());
                cx.emit(SchemaEvent::ConfirmRequested { key, value, gesture });
                self.refresh(cx);
            }
            _ => cx.emit(SchemaEvent::Change { key, value }),
        }
    }

    pub(super) fn refresh(&self, cx: &mut Context<Self>) {
        cx.notify();
        self.form.update(cx, |_, cx| cx.notify());
    }

    /// Esito del gesto chiesto con [`SchemaEvent::ConfirmRequested`]: concesso emette [`SchemaEvent::Change`] col
    /// valore in attesa, negato lo scarta. Senza attesa non fa nulla.
    pub fn confirm(&mut self, key: &str, granted: bool, cx: &mut Context<Self>) {
        let Some(e) = self.entry(key) else { return };
        let Some(value) = e.pending.take() else { return };
        if granted {
            cx.emit(SchemaEvent::Change { key: e.key.clone(), value });
        }
        self.refresh(cx);
    }

    /// L'app fissa il valore efficace e la sua origine (dopo un `Change`, un ripristino o un ricaricamento).
    pub fn set_value(&mut self, key: &str, value: SettingValue, origin: ValueOrigin, cx: &mut Context<Self>) {
        let Some(e) = self.entry(key) else { return };
        e.value = Some(value.clone());
        e.origin = origin;
        self.form.update(cx, |f, cx| f.set_value(key, value, cx));
        cx.notify();
    }

    pub fn set_history(&mut self, key: &str, history: Vec<HistoryEntry>, cx: &mut Context<Self>) {
        let Some(e) = self.entry(key) else { return };
        e.history = history;
        self.refresh(cx);
    }

    pub(super) fn toggle_history(&mut self, i: usize, cx: &mut Context<Self>) {
        self.entries[i].history_open = !self.entries[i].history_open;
        self.refresh(cx);
    }

    pub(super) fn rollback(&mut self, i: usize, id: SharedString, cx: &mut Context<Self>) {
        cx.emit(SchemaEvent::Rollback { key: self.entries[i].key.clone(), id });
    }

    /// Valore efficace noto (quello iniziale del controllo o l'ultimo di [`Self::set_value`]).
    pub fn value(&self, key: &str) -> Option<&SettingValue> {
        self.entries.iter().find(|e| e.key == key)?.value.as_ref()
    }

    /// Valore in attesa del gesto.
    pub fn pending(&self, key: &str) -> Option<&SettingValue> {
        self.entries.iter().find(|e| e.key == key)?.pending.as_ref()
    }

    /// Chiavi delle impostazioni allentate: rischio del valore efficace sopra quello del default.
    pub fn loosened(&self) -> Vec<SharedString> {
        self.entries.iter().filter(|e| e.loosened()).map(|e| e.key.clone()).collect()
    }

    pub fn form(&self) -> &Entity<SettingsForm> {
        &self.form
    }
}
