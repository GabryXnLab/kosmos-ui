//! Misure della scheda di notifica in vetro della proposta «respiro» (`.notif-card` del mockup approvato).

use gpui_kit::{FontWeight, Pixels, px};

use super::{TypeStyle, WidthClass};

/// Distanza fra distintivo e corpo.
pub(crate) const GAP: Pixels = px(14.);
/// Diametro del distintivo e lato del suo glifo.
pub(crate) const BADGE: Pixels = px(42.);
pub(crate) const BADGE_GLYPH: Pixels = px(20.);
/// Fra le righe del corpo.
pub(crate) const BODY_GAP: Pixels = px(3.);
/// Fra le azioni, e margine sopra la loro riga.
pub(crate) const ACTION_GAP: Pixels = px(8.);
pub(crate) const ACTION_TOP: Pixels = px(4.);
/// Margine laterale del bersaglio attorno alla pillola e imbottitura della pillola.
pub(crate) const ACTION_SIDE: Pixels = px(2.);
pub(crate) const PILL_PAD: (Pixels, Pixels) = (px(6.), px(13.));
/// Altezza della barra di avanzamento dentro la scheda e stacco dal testo.
pub(crate) const PROGRESS_H: Pixels = px(5.);
pub(crate) const PROGRESS_TOP: Pixels = px(8.);
/// Sporgenza visibile della scheda sottostante nel gruppo compresso.
pub(crate) const STACK_PEEK: Pixels = px(7.);

pub(crate) struct NotifMetrics {
    /// Imbottitura verticale e orizzontale (uguale per blocco e tendina).
    pub pad: (Pixels, Pixels),
    /// Nome dell'app e ora.
    pub cap: TypeStyle,
    /// Titolo e testo.
    pub text: TypeStyle,
    /// Etichetta di un'azione.
    pub action: TypeStyle,
    /// Conto alla rovescia in alto a destra.
    pub countdown: TypeStyle,
}

pub(crate) fn notif_metrics(width: WidthClass) -> NotifMetrics {
    let (pad, cap, text, action, countdown) = match width {
        WidthClass::Narrow => ((13., 16.), 12., 14.5, 13.5, 18.),
        WidthClass::Medium => ((14., 18.), 13., 15.5, 14., 20.),
        WidthClass::Wide => ((14., 18.), 13., 15.5, 14., 20.),
    };
    let s = |size: f32, ratio: f32, weight: FontWeight| TypeStyle { size: px(size), line_height: px(size * ratio), weight, tracking: 0. };
    NotifMetrics {
        pad: (px(pad.0), px(pad.1)),
        cap: s(cap, 1.36, FontWeight::NORMAL),
        text: s(text, 1.34, FontWeight::NORMAL),
        action: s(action, 1.34, FontWeight::MEDIUM),
        countdown: s(countdown, 1.15, FontWeight::SEMIBOLD),
    }
}
