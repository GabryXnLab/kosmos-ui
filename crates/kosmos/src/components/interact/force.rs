//! Stato forzato per il collaudo (CONTRATTI §C3): hover, pressione, focus o disabilitato disegnati senza mouse né
//! tastiera, per catturare e far rivedere gli stati che la regressione a riposo non vede. Solo sviluppo: da spento
//! costa un `load` atomico per controllo, come `inspect::set_active`.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use gpui_kit::ElementId;

/// Stato imposto a un controllo del nucleo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcedState {
    Hover,
    Press,
    Focus,
    Disabled,
    /// File del sistema trascinati sopra una `DropZone`.
    Drop,
}

impl ForcedState {
    const ALL: [ForcedState; 5] = [ForcedState::Hover, ForcedState::Press, ForcedState::Focus, ForcedState::Disabled, ForcedState::Drop];

    pub fn as_str(self) -> &'static str {
        match self {
            ForcedState::Hover => "hover",
            ForcedState::Press => "press",
            ForcedState::Focus => "focus",
            ForcedState::Disabled => "disabled",
            ForcedState::Drop => "drop",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.as_str() == s.trim())
    }

    /// `KOSMOS_FORCE_STATE=hover|press|focus|disabled|drop` (vetrina e galleria).
    pub fn from_env() -> Option<Self> {
        std::env::var("KOSMOS_FORCE_STATE").ok().and_then(|v| Self::parse(&v))
    }

    fn code(f: Option<Self>) -> u8 {
        f.map_or(0, |f| f as u8 + 1)
    }

    fn decode(c: u8) -> Option<Self> {
        Self::ALL.get(usize::from(c).checked_sub(1)?).copied()
    }
}

static GLOBAL: AtomicU8 = AtomicU8::new(0);
static SCOPED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static BY_ID: RefCell<Vec<(ElementId, ForcedState)>> = const { RefCell::new(Vec::new()) };
}

/// Stato imposto a tutti i controlli del nucleo (`None` = nessuno).
pub fn set_forced(state: Option<ForcedState>) {
    GLOBAL.store(ForcedState::code(state), Ordering::Relaxed);
}

/// Stato imposto al solo controllo `id` (la matrice della pagina «Stati»); `None` lo toglie. Vince sullo stato globale.
pub fn force_for(id: impl Into<ElementId>, state: Option<ForcedState>) {
    let key: ElementId = id.into();
    BY_ID.with_borrow_mut(|v| {
        v.retain(|(k, _)| *k != key);
        if let Some(s) = state {
            v.push((key, s));
        }
        SCOPED.store(!v.is_empty(), Ordering::Relaxed);
    });
}

/// Lo stato imposto a `id`, se c'è.
pub fn forced(id: &ElementId) -> Option<ForcedState> {
    if SCOPED.load(Ordering::Relaxed)
        && let Some(s) = BY_ID.with_borrow(|v| v.iter().find(|(k, _)| k == id).map(|(_, s)| *s))
    {
        return Some(s);
    }
    ForcedState::decode(GLOBAL.load(Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::ForcedState;

    #[test]
    fn parse_and_code_round_trip() {
        for f in ForcedState::ALL {
            assert_eq!(ForcedState::parse(f.as_str()), Some(f));
            assert_eq!(ForcedState::decode(ForcedState::code(Some(f))), Some(f));
        }
        assert_eq!(ForcedState::decode(ForcedState::code(None)), None);
        assert_eq!(ForcedState::parse("boh"), None);
    }
}
