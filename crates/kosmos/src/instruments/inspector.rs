//! Ispettore di parametri: gruppi di [`ParamRow`] per una colonna laterale stretta (280-340 px).

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use std::rc::Rc;

use super::param::{ParamEvent, ParamRow};
use super::spec::{Kind, ParamSpec, ParamValue};
use super::value_row::ValueRow;
use crate::math_edit::MathSyntax;
use crate::{IconButton, IconName, Kosmos, Labels, SectionHeader};

/// Larghezza minima dell'ispettore: sotto, i campi dei parametri non stanno più.
const INSPECTOR_MIN_W: Pixels = px(280.);

#[derive(Clone)]
enum Row {
    Num(Entity<ParamRow>),
    Other(Entity<ValueRow>),
}

impl Row {
    fn id(&self, cx: &App) -> SharedString {
        match self {
            Self::Num(r) => r.read(cx).id().clone(),
            Self::Other(r) => r.read(cx).id().clone(),
        }
    }

    fn value(&self, cx: &App) -> ParamValue {
        match self {
            Self::Num(r) => ParamValue::Number(r.read(cx).value()),
            Self::Other(r) => r.read(cx).value().clone(),
        }
    }

    fn label(&self, cx: &App) -> SharedString {
        match self {
            Self::Num(r) => r.read(cx).label().clone(),
            Self::Other(r) => r.read(cx).label().clone(),
        }
    }

    fn has_error(&self, cx: &App) -> bool {
        matches!(self, Self::Other(r) if r.read(cx).has_error())
    }

    fn is_missing(&self, cx: &App) -> bool {
        matches!(self, Self::Other(r) if r.read(cx).is_missing())
    }

    fn set_error(&self, error: Option<SharedString>, cx: &mut App) {
        if let Self::Other(r) = self {
            r.update(cx, |r, cx| r.set_error(error, cx));
        }
    }

    fn set_keyboard(&self, on: bool, cx: &mut App) {
        match self {
            Self::Num(r) => r.update(cx, |r, cx| {
                r.set_keyboard(on);
                cx.notify();
            }),
            Self::Other(r) => r.update(cx, |r, cx| {
                r.set_keyboard(on);
                cx.notify();
            }),
        }
    }

    fn into_any(self) -> AnyElement {
        match self {
            Self::Num(r) => r.into_any_element(),
            Self::Other(r) => r.into_any_element(),
        }
    }
}

struct Group {
    title: SharedString,
    rows: Vec<Row>,
    _subs: Vec<Subscription>,
}

pub struct ParamInspector {
    groups: Vec<Group>,
    keyboard: bool,
    syntax: Option<Rc<dyn MathSyntax>>,
}

impl EventEmitter<ParamEvent> for ParamInspector {}

impl ParamInspector {
    pub fn new() -> Self {
        Self { groups: Vec::new(), keyboard: false, syntax: None }
    }

    /// Opt-in alla tastiera a schermo (`KeyboardDock`) dei campi di testo dei parametri, numerici e di testo: con il focus il
    /// campo diventa il bersaglio dei tasti. Vale per le righe già presenti e per quelle aggiunte dopo.
    pub fn math_keyboard(&mut self, on: bool, cx: &mut Context<Self>) {
        self.keyboard = on;
        for row in self.rows().cloned().collect::<Vec<_>>() {
            row.set_keyboard(on, cx);
        }
        cx.notify();
    }

    /// Sintassi dei parametri `ParamSpec::math`, da impostare prima di aggiungere i gruppi: senza, il campo scrive testo semplice.
    pub fn math_syntax(&mut self, syntax: Rc<dyn MathSyntax>) {
        self.syntax = Some(syntax);
    }

    /// `true` se non c'è nemmeno un parametro: il `Workbench` allora non riserva la colonna dell'ispettore.
    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|g| g.rows.is_empty())
    }

    /// Le righe di tutti i gruppi in ordine, come elementi autonomi: il `Workbench` con i campi in alto le dispone in griglia
    /// (le intestazioni dei gruppi non compaiono).
    pub(crate) fn field_elements(&self) -> Vec<AnyElement> {
        self.rows().cloned().map(Row::into_any).collect()
    }

    /// Aggiunge un gruppo con titolo (titolo vuoto = senza intestazione né ripristino: la colonna è una card di soli campi); i cambi delle sue righe escono dall'ispettore (`Changed` per i numeri, `Value` per il resto).
    /// Accetta `Param` (cursori) e `ParamSpec` (testo, scelta, bool): per mescolarli in un gruppo converti i numerici con `.into()`.
    pub fn add_group<P: Into<ParamSpec>>(&mut self, title: impl Into<SharedString>, params: Vec<P>, window: &mut Window, cx: &mut Context<Self>) {
        let group = self.build_group(title.into(), params, window, cx);
        self.groups.push(group);
        cx.notify();
    }

    /// Sostituisce le righe del gruppo con quel titolo (gli altri gruppi e l'ordine restano); se non esiste lo aggiunge in fondo.
    /// Serve quando i parametri dipendono da una scelta (es. il modello di una simulazione): `values`, `get` e `missing`
    /// vedono subito le righe nuove, con i loro valori iniziali.
    pub fn replace_group<P: Into<ParamSpec>>(&mut self, title: impl Into<SharedString>, params: Vec<P>, window: &mut Window, cx: &mut Context<Self>) {
        let title = title.into();
        let group = self.build_group(title.clone(), params, window, cx);
        match self.groups.iter().position(|g| g.title == title) {
            Some(ix) => self.groups[ix] = group,
            None => self.groups.push(group),
        }
        cx.notify();
    }

    /// Toglie il gruppo con quel titolo; `false` se non esiste.
    pub fn remove_group(&mut self, title: &str, cx: &mut Context<Self>) -> bool {
        let Some(ix) = self.groups.iter().position(|g| g.title.as_ref() == title) else { return false };
        self.groups.remove(ix);
        cx.notify();
        true
    }

    fn build_group<P: Into<ParamSpec>>(&self, title: SharedString, params: Vec<P>, window: &mut Window, cx: &mut Context<Self>) -> Group {
        let mut rows = Vec::with_capacity(params.len());
        let mut subs = Vec::with_capacity(params.len());
        for spec in params.into_iter().map(Into::into) {
            let row = if let Kind::Number(param) = spec.kind {
                let row = cx.new(|cx| ParamRow::new(param, window, cx));
                subs.push(cx.subscribe(&row, |_, _, ev: &ParamEvent, cx| cx.emit(ev.clone())));
                Row::Num(row)
            } else {
                let row = cx.new(|cx| ValueRow::new(spec, self.syntax.clone(), window, cx));
                subs.push(cx.subscribe(&row, |_, _, ev: &ParamEvent, cx| cx.emit(ev.clone())));
                Row::Other(row)
            };
            row.set_keyboard(self.keyboard, cx);
            rows.push(row);
        }
        Group { title, rows, _subs: subs }
    }

    fn rows(&self) -> impl Iterator<Item = &Row> {
        self.groups.iter().flat_map(|g| &g.rows)
    }

    /// Imposta un parametro numerico da codice per `id` (senza eventi); `false` se non esiste o non è numerico.
    pub fn set_value(&mut self, id: &str, value: f64, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.set(id, ParamValue::Number(value), window, cx)
    }

    /// Imposta un parametro di qualunque tipo da codice (senza eventi) e ridisegna la riga: cursore, campo, scelta o
    /// interruttore seguono il valore. `false` se `id` non esiste o il tipo del valore non combacia con la riga.
    pub fn set(&mut self, id: &str, value: ParamValue, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(row) = self.rows().find(|r| r.id(cx).as_ref() == id).cloned() else { return false };
        let ok = match (row, value) {
            (Row::Num(r), ParamValue::Number(v)) => {
                r.update(cx, |r, cx| r.set_value(v, window, cx));
                true
            }
            (Row::Other(r), v) => r.update(cx, |r, cx| r.set(v, window, cx)),
            _ => false,
        };
        if ok {
            cx.notify();
        }
        ok
    }

    /// Valore numerico di `id` (`None` se non esiste o non è un cursore).
    pub fn value(&self, id: &str, cx: &App) -> Option<f64> {
        self.get(id, cx)?.as_f64()
    }

    /// Valore di `id` di qualunque tipo.
    pub fn get(&self, id: &str, cx: &App) -> Option<ParamValue> {
        self.rows().find(|r| r.id(cx).as_ref() == id).map(|r| r.value(cx))
    }

    /// Tutti i valori, nell'ordine in cui le righe sono state aggiunte.
    pub fn values(&self, cx: &App) -> Vec<(SharedString, ParamValue)> {
        self.rows().map(|r| (r.id(cx), r.value(cx))).collect()
    }

    /// Mostra (o toglie, con `None`) il messaggio d'errore sotto il campo `id` e il suo bordo rosso; si toglie anche alla prima
    /// modifica dell'utente. `false` se `id` non esiste o è un cursore.
    pub fn set_error(&mut self, id: &str, error: Option<SharedString>, cx: &mut Context<Self>) -> bool {
        match self.rows().find(|r| r.id(cx).as_ref() == id).cloned() {
            Some(row @ Row::Other(_)) => {
                row.set_error(error, cx);
                true
            }
            _ => false,
        }
    }

    /// Etichetta e valore di ogni campo compilato, nell'ordine delle righe: testi e scelte vuoti e interruttori spenti si
    /// omettono, un interruttore acceso dà solo l'etichetta (valore vuoto). Serve alla striscia dei campi ridotti del `Workbench`.
    pub fn summary(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        let decimal = Labels::get(cx).decimal;
        self.rows()
            .filter_map(|r| {
                let value: SharedString = match r.value(cx) {
                    ParamValue::Number(v) => crate::plot::metric_text(Some(v), decimal).into(),
                    ParamValue::Text(t) | ParamValue::Choice(t) if t.trim().is_empty() => return None,
                    ParamValue::Text(t) | ParamValue::Choice(t) => t,
                    ParamValue::Bool(false) => return None,
                    ParamValue::Bool(true) => "".into(),
                };
                Some((r.label(cx), value))
            })
            .collect()
    }

    /// `true` se almeno un campo mostra un errore (`set_error`).
    pub fn has_errors(&self, cx: &App) -> bool {
        self.rows().any(|r| r.has_error(cx))
    }

    /// Id dei parametri obbligatori ancora vuoti.
    pub fn missing(&self, cx: &App) -> Vec<SharedString> {
        self.rows().filter(|r| r.is_missing(cx)).map(|r| r.id(cx)).collect()
    }

    fn reset_group(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        for row in self.groups[ix].rows.clone() {
            match row {
                Row::Num(r) => r.update(cx, |r, cx| r.reset(window, cx)),
                Row::Other(r) => r.update(cx, |r, cx| r.reset(window, cx)),
            }
        }
    }
}

impl Default for ParamInspector {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for ParamInspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let sp = k.theme.space;
        div().flex().flex_col().gap(sp.s4).w_full().min_w(INSPECTOR_MIN_W).children(self.groups.iter().enumerate().map(|(ix, g)| {
            div()
                .flex()
                .flex_col()
                .gap(sp.s1)
                .when(!g.title.is_empty(), |d| {
                    d.child(
                        SectionHeader::new(g.title.clone()).action(
                            IconButton::new(("reset", ix), IconName::RotateCcw, Labels::get(cx).common.reset.clone()).on_click(cx.listener( // componente: IconButton
                                move |this, _, window, cx| this.reset_group(ix, window, cx),
                            )),
                        ),
                    )
                    .child(div().h(k.theme.shape.hairline).bg(p.line))
                })
                .child(div().flex().flex_col().gap(sp.s0_5).type_style(k.theme.type_scale.body, None).children(g.rows.iter().cloned().map(Row::into_any)))
        }))
    }
}
