//! Descrizione dei parametri di uno strumento: numerici (cursore), testo, scelta e bool, con valore uniforme.

use gpui_kit::*;

use super::param::Param;
use crate::FieldInfo;

/// Valore di un parametro, uguale per ogni tipo di riga.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Number(f64),
    Text(SharedString),
    /// L'opzione scelta (vuota se nessuna).
    Choice(SharedString),
    Bool(bool),
}

impl ParamValue {
    pub fn as_f64(&self) -> Option<f64> {
        if let Self::Number(v) = self { Some(*v) } else { None }
    }

    /// Testo di una riga di testo o di scelta.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(s) | Self::Choice(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(b) = self { Some(*b) } else { None }
    }
}

impl From<f64> for ParamValue {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}

impl From<bool> for ParamValue {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<&str> for ParamValue {
    fn from(v: &str) -> Self {
        Self::Text(v.to_string().into())
    }
}

impl From<String> for ParamValue {
    fn from(v: String) -> Self {
        Self::Text(v.into())
    }
}

impl From<SharedString> for ParamValue {
    fn from(v: SharedString) -> Self {
        Self::Text(v)
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Kind {
    Number(Param),
    Text { default: SharedString, placeholder: Option<SharedString>, mono: bool },
    Choice { options: Vec<SharedString>, default: Option<usize>, groups: Vec<(SharedString, Vec<SharedString>)> },
    Bool { default: bool },
    /// Testo che è una formula, modificata con un `MathField`; il valore resta `ParamValue::Text`.
    Math { default: SharedString },
}

/// Un parametro di qualunque tipo. I numerici si creano con [`Param`] (che converte da solo); gli altri con
/// [`ParamSpec::text`], [`ParamSpec::choice`], [`ParamSpec::bool`].
#[derive(Clone, Debug)]
pub struct ParamSpec {
    pub(crate) id: SharedString,
    pub(crate) label: SharedString,
    pub(crate) description: Option<SharedString>,
    pub(crate) required: bool,
    pub(crate) info: Option<FieldInfo>,
    pub(crate) example: Option<SharedString>,
    pub(crate) unit: Option<SharedString>,
    pub(crate) optional: bool,
    pub(crate) error: Option<SharedString>,
    pub(crate) kind: Kind,
}

impl ParamSpec {
    fn with(id: impl Into<SharedString>, label: impl Into<SharedString>, kind: Kind) -> Self {
        Self { id: id.into(), label: label.into(), description: None, required: false, info: None, example: None, unit: None, optional: false, error: None, kind }
    }

    /// Campo di testo a una riga (default vuoto).
    pub fn text(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::with(id, label, Kind::Text { default: "".into(), placeholder: None, mono: false })
    }

    /// Scelta fra `options`: sono segmenti fino a 3 opzioni, un menu a tendina oltre. Senza `.default(..)` nessuna è scelta.
    pub fn choice(id: impl Into<SharedString>, label: impl Into<SharedString>, options: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self::with(id, label, Kind::Choice { options: options.into_iter().map(Into::into).collect(), default: None, groups: Vec::new() })
    }

    /// Scelta a menu a tendina con le opzioni raggruppate sotto un titolo (nell'ordine dato, gruppi vuoti scartati): il valore
    /// resta l'etichetta dell'opzione, che deve essere unica fra i gruppi. Sempre menu, anche con poche opzioni.
    pub fn choice_grouped<G, O>(id: impl Into<SharedString>, label: impl Into<SharedString>, groups: impl IntoIterator<Item = (G, O)>) -> Self
    where
        G: Into<SharedString>,
        O: IntoIterator,
        O::Item: Into<SharedString>,
    {
        let groups: Vec<(SharedString, Vec<SharedString>)> =
            groups.into_iter().map(|(g, o)| (g.into(), o.into_iter().map(Into::into).collect::<Vec<_>>())).filter(|(_, o)| !o.is_empty()).collect();
        let options = groups.iter().flat_map(|(_, o)| o.iter().cloned()).collect();
        Self::with(id, label, Kind::Choice { options, default: None, groups })
    }

    /// Formula modificata con un campo strutturato (`MathField`); il valore è il testo della sintassi dell'ispettore
    /// (`ParamInspector::math_syntax`), come `ParamValue::Text`.
    pub fn math(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self::with(id, label, Kind::Math { default: "".into() })
    }

    /// Interruttore (a una sola opzione, con l'etichetta accanto).
    pub fn bool(id: impl Into<SharedString>, label: impl Into<SharedString>, default: bool) -> Self {
        Self::with(id, label, Kind::Bool { default })
    }

    /// Descrizione sotto la riga; va a capo dentro la colonna.
    pub fn description(mut self, d: impl Into<SharedString>) -> Self {
        self.description = Some(d.into());
        self
    }

    /// Obbligatorio: testo vuoto o scelta mancante sono segnalati da [`ParamSpec::is_missing`] e dal bordo d'errore.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Valore iniziale: testo per le righe di testo, l'opzione (per testo) per le scelte, `bool` per gli interruttori,
    /// numero per i cursori. Un tipo che non combacia con la riga è ignorato; un'opzione sconosciuta pure.
    pub fn default(mut self, v: impl Into<ParamValue>) -> Self {
        match (&mut self.kind, v.into()) {
            (Kind::Number(p), ParamValue::Number(n)) => p.value = n,
            (Kind::Text { default, .. } | Kind::Math { default }, ParamValue::Text(t)) => *default = t,
            (Kind::Choice { options, default, .. }, ParamValue::Text(t) | ParamValue::Choice(t)) => *default = options.iter().position(|o| *o == t),
            (Kind::Bool { default }, ParamValue::Bool(b)) => *default = b,
            _ => {}
        }
        self
    }

    /// Segnaposto di una riga di testo.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        if let Kind::Text { placeholder, .. } = &mut self.kind {
            *placeholder = Some(text.into());
        }
        self
    }

    /// Font monospazio (espressioni, formule) per una riga di testo.
    pub fn mono(mut self) -> Self {
        if let Kind::Text { mono, .. } = &mut self.kind {
            *mono = true;
        }
        self
    }

    /// Icona ⓘ accanto all'etichetta con la scheda (descrizione, unità, dominio, esempio); vale per le righe di testo.
    pub fn info(mut self, info: FieldInfo) -> Self {
        self.info = Some(info);
        self
    }

    /// Esempio: finché il campo non lo contiene compare «Usa l'esempio» dentro il campo, che lo scrive con un clic
    /// (e emette `ParamEvent::Value`). Righe di testo.
    pub fn example(mut self, example: impl Into<SharedString>) -> Self {
        self.example = Some(example.into());
        self
    }

    /// Unità di misura a destra, dentro il campo (righe di testo).
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Chip «facoltativo» accanto all'etichetta (righe di testo).
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    /// Errore iniziale sotto il campo, con il bordo rosso; poi lo gestisce `ParamInspector::set_error`.
    pub fn invalid(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    /// `true` se la riga di testo ha almeno una delle dotazioni v2 (ⓘ, esempio, unità, facoltativo, errore): si disegna come campo con etichetta.
    pub(crate) fn rich(&self) -> bool {
        self.info.is_some() || self.example.is_some() || self.unit.is_some() || self.optional || self.error.is_some()
    }

    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Valore iniziale della riga (per i numerici, già agganciato a passo e intervallo).
    pub fn default_value(&self) -> ParamValue {
        match &self.kind {
            Kind::Number(p) => ParamValue::Number(super::numeric::snap(p.value, p.min, p.max, p.step)),
            Kind::Text { default, .. } | Kind::Math { default } => ParamValue::Text(default.clone()),
            Kind::Choice { options, default, .. } => ParamValue::Choice(default.and_then(|i| options.get(i)).cloned().unwrap_or_default()),
            Kind::Bool { default } => ParamValue::Bool(*default),
        }
    }

    /// `true` se la riga è obbligatoria e `value` è vuoto (testo di soli spazi, scelta mancante). I numeri e i bool hanno sempre un valore.
    pub fn is_missing(&self, value: &ParamValue) -> bool {
        self.required && matches!(value, ParamValue::Text(s) | ParamValue::Choice(s) if s.trim().is_empty())
    }
}

impl From<Param> for ParamSpec {
    fn from(p: Param) -> Self {
        Self { id: p.id.clone(), label: p.label.clone(), description: p.description.clone(), required: false, info: None, example: None, unit: None, optional: false, error: None, kind: Kind::Number(p) }
    }
}

#[cfg(test)]
mod tests {
    use super::{Param, ParamSpec, ParamValue};

    #[test]
    fn defaults_per_kind() {
        assert_eq!(ParamSpec::text("f", "f(x)").default_value(), ParamValue::from(""));
        assert_eq!(ParamSpec::text("f", "f(x)").default("x^2").default_value(), ParamValue::Text("x^2".into()));
        let c = ParamSpec::choice("m", "Metodo", ["a", "b", "c"]);
        assert_eq!(c.default_value(), ParamValue::Choice("".into()));
        assert_eq!(c.clone().default("b").default_value(), ParamValue::Choice("b".into()));
        assert_eq!(c.default("zzz").default_value(), ParamValue::Choice("".into()));
        assert_eq!(ParamSpec::bool("v", "Verifica", true).default_value(), ParamValue::Bool(true));
        assert_eq!(ParamSpec::from(Param::new("k", "k", 0., 10., 50.)).default_value(), ParamValue::Number(10.));
        assert_eq!(ParamSpec::from(Param::new("k", "k", 0., 10., 5.)).default(3.).default_value(), ParamValue::Number(3.));
    }

    #[test]
    fn grouped_choice_flattens_in_order_and_drops_empty_groups() {
        let g = ParamSpec::choice_grouped("m", "Modello", [("Meccanica", vec!["a", "b"]), ("Vuoto", vec![]), ("Onde", vec!["c"])]);
        let super::Kind::Choice { options, groups, .. } = &g.kind else { panic!("not a choice") };
        assert_eq!(options.iter().map(|o| o.as_ref()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(groups.iter().map(|(t, o)| (t.as_ref(), o.len())).collect::<Vec<_>>(), [("Meccanica", 2), ("Onde", 1)]);
        assert_eq!(g.default("c").default_value(), ParamValue::Choice("c".into()));
    }

    #[test]
    fn mismatched_default_is_ignored() {
        assert_eq!(ParamSpec::bool("v", "V", false).default("x").default_value(), ParamValue::Bool(false));
        assert_eq!(ParamSpec::text("t", "T").default(1.).default_value(), ParamValue::from(""));
    }

    #[test]
    fn required_flags_empty_values_only() {
        let t = ParamSpec::text("f", "f").required();
        assert!(t.is_missing(&ParamValue::from("  ")));
        assert!(!t.is_missing(&ParamValue::from("x")));
        assert!(!ParamSpec::text("f", "f").is_missing(&ParamValue::from("")));
        let c = ParamSpec::choice("m", "m", ["a"]).required();
        assert!(c.is_missing(&c.default_value()));
        assert!(!c.is_missing(&ParamValue::Choice("a".into())));
        assert!(!ParamSpec::bool("b", "b", false).required().is_missing(&ParamValue::Bool(false)));
    }

    #[test]
    fn rich_only_with_v2_extras() {
        use crate::FieldInfo;
        assert!(!ParamSpec::text("f", "f").rich());
        assert!(ParamSpec::text("f", "f").optional().rich());
        assert!(ParamSpec::text("f", "f").info(FieldInfo::new("d")).rich());
        assert_eq!(ParamSpec::text("f", "f").invalid("no").error.as_deref(), Some("no"));
    }

    #[test]
    fn value_accessors() {
        assert_eq!(ParamValue::Number(2.).as_f64(), Some(2.));
        assert_eq!(ParamValue::Choice("a".into()).as_str(), Some("a"));
        assert_eq!(ParamValue::Bool(true).as_bool(), Some(true));
        assert_eq!(ParamValue::Bool(true).as_f64(), None);
    }
}
