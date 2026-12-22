//! Testi di `SettingsSchema` (in un file proprio perché `labels.rs` è già lungo; `tests/it/labels_guard.rs` lo conta fra
//! i file dei testi). `Labels::settings_schema` li contiene: l'app li sostituisce come gli altri.

use gpui_kit::gpui::SharedString;

#[derive(Clone, Debug, PartialEq)]
pub struct SchemaLabels {
    pub scope_all: SharedString,
    pub scope_host: SharedString,
    pub scope_project: SharedString,
    pub scope_live: SharedString,
    /// Origine di un valore mai cambiato.
    pub origin_default: SharedString,
    /// Contiene `{from}`: «Da: progetto».
    pub origin: SharedString,
    /// Contiene `{list}`: «Ambiti: globale · progetto».
    pub scopes: SharedString,
    pub risk_none: SharedString,
    pub risk_low: SharedString,
    pub risk_medium: SharedString,
    pub risk_high: SharedString,
    pub gesture_confirm: SharedString,
    pub gesture_fingerprint: SharedString,
    pub gesture_passkey: SharedString,
    /// Contiene `{risk}`: il livello che il valore chiesto porterebbe.
    pub pending: SharedString,
    /// Contiene `{n}`.
    pub history: SharedString,
    pub rollback: SharedString,
    pub loosened_one: SharedString,
    /// Contiene `{n}`.
    pub loosened: SharedString,
}

impl SchemaLabels {
    pub fn italian() -> Self {
        Self {
            scope_all: "Globale".into(),
            scope_host: "Host".into(),
            scope_project: "Progetto".into(),
            scope_live: "A caldo".into(),
            origin_default: "Predefinito".into(),
            origin: "Da: {from}".into(),
            scopes: "Ambiti: {list}".into(),
            risk_none: "Nessun rischio".into(),
            risk_low: "Rischio basso".into(),
            risk_medium: "Rischio medio".into(),
            risk_high: "Rischio alto".into(),
            gesture_confirm: "Richiede conferma".into(),
            gesture_fingerprint: "Richiede impronta".into(),
            gesture_passkey: "Richiede passkey".into(),
            pending: "In attesa del gesto per passare a: {risk}".into(),
            history: "Cronologia ({n})".into(),
            rollback: "Ripristina".into(),
            loosened_one: "1 impostazione allentata".into(),
            loosened: "{n} impostazioni allentate".into(),
        }
    }

    pub fn english() -> Self {
        Self {
            scope_all: "Global".into(),
            scope_host: "Host".into(),
            scope_project: "Project".into(),
            scope_live: "Live".into(),
            origin_default: "Default".into(),
            origin: "From: {from}".into(),
            scopes: "Scopes: {list}".into(),
            risk_none: "No risk".into(),
            risk_low: "Low risk".into(),
            risk_medium: "Medium risk".into(),
            risk_high: "High risk".into(),
            gesture_confirm: "Needs confirmation".into(),
            gesture_fingerprint: "Needs fingerprint".into(),
            gesture_passkey: "Needs passkey".into(),
            pending: "Waiting for the gesture to move to: {risk}".into(),
            history: "History ({n})".into(),
            rollback: "Restore".into(),
            loosened_one: "1 loosened setting".into(),
            loosened: "{n} loosened settings".into(),
        }
    }
}

impl Default for SchemaLabels {
    fn default() -> Self {
        Self::italian()
    }
}
