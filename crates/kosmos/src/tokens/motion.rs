//! Movimento e font.

use std::time::Duration;

use gpui_kit::{Animation, Pixels};

/// Curve di movimento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    /// Parte svelta e si posa (cubica).
    EaseOut,
    /// Simmetrica: per ciò che si sposta restando visibile.
    EaseInOut,
    /// Leggero rimbalzo d'arrivo: per ciò che compare (palette, toast, finestre, carte).
    Spring,
}

impl Easing {
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0., 1.);
        match self {
            Easing::EaseOut => 1. - (1. - t).powi(3),
            Easing::EaseInOut if t < 0.5 => 4. * t * t * t,
            Easing::EaseInOut => 1. - (-2. * t + 2.).powi(3) / 2.,
            Easing::Spring => {
                // «back out» con sovraelongazione del ~6%: si legge come molla senza oscillare.
                let c = 1.2;
                let u = t - 1.;
                1. + (c + 1.) * u * u * u + c * u * u
            }
        }
    }
}

/// Durate del movimento: poche e uguali in tutta l'app. Con il movimento ridotto del sistema le animazioni
/// di GPUI sono già istantanee; quelle disegnate a mano chiedono `!cx.reduce_motion()` prima di un fotogramma.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Hover, pressione, cambio di colore.
    pub fast: Duration,
    /// Menu, popover, cambio di selezione, un numero che cambia.
    pub base: Duration,
    /// Pannelli, ingresso di schermate, dialog, finestre.
    pub slow: Duration,
    /// Quanto resta un toast prima di sparire da solo.
    pub toast: Duration,
    /// Attesa del puntatore sull'innesco prima che una `HoverCard` si apra.
    pub hover_open: Duration,
    /// Attesa dopo che il puntatore esce (da innesco e carta) prima che si chiuda.
    pub hover_close: Duration,
    /// Un giro completo dello `Spinner` (lineare, continuo).
    pub spin: Duration,
    /// Periodo del respiro di `Skeleton` (`ZERO` = fermo).
    pub shimmer: Duration,
    /// Curva di ciò che compare.
    pub appear: Easing,
    /// Ritardo fra un elemento e il successivo nell'ingresso a cascata (massimo `STAGGER_MAX` elementi).
    pub stagger: Duration,
    /// Spostamento verticale iniziale di ciò che entra in cascata.
    pub enter_dy: Pixels,
    /// Rimbalzo (0 = smorzamento critico) della molla dei pannelli.
    pub spring_bounce: f32,
}

/// Due tocchi entro questo tempo sono un doppio tocco (quello del riconoscitore di GPUI).
pub(crate) const DOUBLE_TAP: Duration = Duration::from_millis(400);

/// Oltre questo indice la cascata non ritarda più: una griglia lunga non deve far attendere gli ultimi elementi.
pub const STAGGER_MAX: usize = 8;

impl Motion {
    pub fn animation(&self, d: Duration, e: Easing) -> Animation {
        Animation::new(d).with_easing(move |t| e.apply(t))
    }

    /// Ingresso standard di un elemento che compare.
    pub fn appear(&self) -> Animation {
        self.animation(self.slow, self.appear)
    }
}

/// Famiglie e pesi: le app registrano i file dei font, il tema dice quali usare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fonts {
    pub ui: &'static str,
    pub mono: &'static str,
}

/// Passo del timer della sfumatura fra due temi (circa un fotogramma a 60 Hz, non agganciato al vsync).
pub(crate) const FADE_STEP: Duration = Duration::from_millis(16);
