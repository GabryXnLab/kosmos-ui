//! Preferenze del sistema che Kosmos segue (P-10): chiaro/scuro (`observe_window_appearance` di GPUI), movimento ridotto,
//! alto contrasto e scala del testo. Su Linux GPUI legge dal portale solo il chiaro/scuro: le altre tre si leggono qui da
//! `org.freedesktop.portal.Settings` con `gdbus` (nessuna dipendenza in più; se manca `gdbus` o il portale, valori neutri).
//! Su Windows il portale non c'è: `gdbus` non si lancia e le tre preferenze restano neutre (`docs/WINDOWS.md`).

use std::process::Command;
use std::time::Duration;

use gpui_kit::{App, Window, WindowAppearance};

use crate::theme::{Theme, follows_system, mark_following_system, set_accessibility, set_dark_all};

/// Quanto seguire il sistema. `None` = segue; `Some(v)` = l'app forza il valore e il sistema non conta.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SystemOptions {
    pub dark: Option<bool>,
    pub reduce_motion: Option<bool>,
    pub high_contrast: Option<bool>,
    pub text_scale: Option<f32>,
}

/// Preferenze lette dal sistema in un istante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemPrefs {
    pub reduce_motion: bool,
    pub high_contrast: bool,
    pub text_scale: f32,
}

impl Default for SystemPrefs {
    fn default() -> Self {
        Self { reduce_motion: false, high_contrast: false, text_scale: 1. }
    }
}

pub fn is_dark(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// Estrae l'ultimo numero da un'uscita di `gdbus call` tipo `(<<uint32 1>>,)` o `(<<1.25>>,)` (il tipo `uint32` ha
/// cifre anche lui, il valore viene dopo).
fn parse_number(out: &str) -> Option<f32> {
    out.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter_map(|t| t.parse().ok()).next_back()
}

/// `reduced-motion`: 1 = ridotto. `contrast`: 1 = più contrasto.
fn portal_flag(out: &str) -> bool {
    parse_number(out).is_some_and(|v| v >= 1.)
}

fn read(ns: &str, key: &str) -> Option<String> {
    if cfg!(windows) {
        return None;
    }
    let out = Command::new("gdbus")
        .args(["call", "--session", "--timeout", "2", "--dest", "org.freedesktop.portal.Desktop", "--object-path", "/org/freedesktop/portal/desktop", "--method", "org.freedesktop.portal.Settings.Read", ns, key])
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Legge le preferenze dal portale; ciò che non risponde resta neutro.
pub fn read_prefs() -> SystemPrefs {
    let flag = |key| read("org.freedesktop.appearance", key).is_some_and(|o| portal_flag(&o));
    SystemPrefs {
        reduce_motion: flag("reduced-motion"),
        high_contrast: flag("contrast"),
        text_scale: read("org.gnome.desktop.interface", "text-scaling-factor").and_then(|o| parse_number(&o)).filter(|k| (0.5..=3.).contains(k)).unwrap_or(1.),
    }
}

/// Applica le preferenze a un'installazione già fatta (movimento a GPUI, contrasto e scala al tema).
pub(crate) fn apply(o: SystemOptions, prefs: SystemPrefs, cx: &mut App) {
    cx.set_reduce_motion(o.reduce_motion.unwrap_or(prefs.reduce_motion));
    set_accessibility(o.high_contrast.unwrap_or(prefs.high_contrast), o.text_scale.unwrap_or(prefs.text_scale), cx);
}

/// Da chiamare una volta per finestra, dopo `open_window`: ne segue i cambi di chiaro/scuro del sistema. GPUI ha un solo
/// osservatore per finestra e nessun gancio alla sua creazione, quindi questa riga non si può mettere in `install_system`.
/// Allinea subito l'aspetto, utile se la finestra nasce con un aspetto diverso da quello globale.
pub fn follow_window_appearance(window: &mut Window, cx: &mut App) {
    if !follows_system(cx) {
        return;
    }
    set_dark_all(is_dark(window.appearance()), cx);
    window.observe_window_appearance(|w, cx| set_dark_all(is_dark(w.appearance()), cx)).detach();
}

/// Una sola chiamata d'installazione: tema, aspetto iniziale del sistema (i cambi a caldo: [`follow_window_appearance`]), movimento
/// ridotto, alto contrasto e scala del testo. Ciò che `options` forza non viene più riletto dal sistema.
pub fn install_system(base: Theme, options: SystemOptions, cx: &mut App) {
    crate::theme::install(base, options.dark.unwrap_or_else(|| is_dark(cx.window_appearance())), cx);
    if options.dark.is_none() {
        mark_following_system(cx);
    }
    if options.reduce_motion.is_none() || options.high_contrast.is_none() || options.text_scale.is_none() {
        cx.spawn(async move |cx| {
            let mut last = None;
            loop {
                let prefs = cx.background_executor().spawn(async { read_prefs() }).await;
                if last != Some(prefs) {
                    last = Some(prefs);
                    cx.update(|cx| apply(options, prefs, cx));
                }
                cx.background_executor().timer(Duration::from_secs(3)).await;
            }
        })
        .detach();
    } else {
        apply(options, SystemPrefs::default(), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_portal_output() {
        assert_eq!(parse_number("(<<uint32 1>>,)\n"), Some(1.));
        assert_eq!(parse_number("(<<1.25>>,)"), Some(1.25));
        assert!(portal_flag("(<<uint32 1>>,)"));
        assert!(!portal_flag("(<<uint32 0>>,)"));
        assert!(!portal_flag("Error"));
    }
}
