//! Preferenze del sistema che Kosmos segue (P-10): chiaro/scuro (`observe_window_appearance` di GPUI), movimento ridotto,
//! alto contrasto, scala del testo e, se l'app lo chiede, colore d'accento. Su Linux e FreeBSD le ultime quattro si leggono
//! da `org.freedesktop.portal.Settings` una volta e poi a ogni cambiamento (`system/portal.rs`): a schermo fermo nessun
//! risveglio. Altrove il portale non c'è e restano neutre (`docs/WINDOWS.md`).

use gpui_kit::{App, Hsla, Window, WindowAppearance};

use crate::theme::{Theme, follows_system, mark_following_system, set_accent, set_accessibility, set_dark_all};

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod portal;

/// Quanto seguire il sistema. `None` = segue; `Some(v)` = l'app forza il valore e il sistema non conta.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SystemOptions {
    pub dark: Option<bool>,
    pub reduce_motion: Option<bool>,
    pub high_contrast: Option<bool>,
    pub text_scale: Option<f32>,
    /// `true` se il tema dell'app prende l'accento scelto nel sistema ([`Theme::with_accent`]); spento di default.
    pub follow_accent: bool,
}

/// Preferenze lette dal sistema in un istante.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemPrefs {
    pub reduce_motion: bool,
    pub high_contrast: bool,
    pub text_scale: f32,
    /// Accento scelto nel sistema; `None` se non ce n'è uno.
    pub accent: Option<Hsla>,
}

impl Default for SystemPrefs {
    fn default() -> Self {
        Self { reduce_motion: false, high_contrast: false, text_scale: 1., accent: None }
    }
}

pub fn is_dark(a: WindowAppearance) -> bool {
    matches!(a, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// Applica le preferenze a un'installazione già fatta (movimento a GPUI, contrasto, scala e accento al tema).
pub(crate) fn apply(o: SystemOptions, prefs: SystemPrefs, cx: &mut App) {
    cx.set_reduce_motion(o.reduce_motion.unwrap_or(prefs.reduce_motion));
    set_accessibility(o.high_contrast.unwrap_or(prefs.high_contrast), o.text_scale.unwrap_or(prefs.text_scale), cx);
    if o.follow_accent {
        set_accent(prefs.accent, cx);
    }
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
/// ridotto, alto contrasto, scala del testo e accento. Ciò che `options` forza non viene più riletto dal sistema.
pub fn install_system(base: Theme, options: SystemOptions, cx: &mut App) {
    crate::theme::install(base, options.dark.unwrap_or_else(|| is_dark(cx.window_appearance())), cx);
    if options.dark.is_none() {
        mark_following_system(cx);
    }
    apply(options, SystemPrefs::default(), cx);
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if options.reduce_motion.is_none() || options.high_contrast.is_none() || options.text_scale.is_none() || options.follow_accent {
        portal::follow(options, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Rgba, TestAppContext};

    use super::*;
    use crate::theme::Kosmos;

    #[gpui_kit::test]
    fn accent_derives_from_the_app_theme_only_when_asked(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let forced = SystemOptions { dark: Some(true), reduce_motion: Some(false), high_contrast: Some(false), text_scale: Some(1.), follow_accent: false };
            let base = crate::presets::athena();
            let red: Hsla = Rgba { r: 0.8, g: 0.1, b: 0.1, a: 1. }.into();
            let blue: Hsla = Rgba { r: 0.1, g: 0.2, b: 0.8, a: 1. }.into();
            let prefs = |accent| SystemPrefs { accent, ..Default::default() };
            install_system(base, forced, cx);
            apply(forced, prefs(Some(red)), cx);
            assert_eq!(Kosmos::get(cx).theme, base);

            let follow = SystemOptions { follow_accent: true, ..forced };
            apply(follow, prefs(Some(red)), cx);
            apply(follow, prefs(Some(blue)), cx);
            assert_eq!(Kosmos::get(cx).theme, base.with_accent(blue));
            apply(follow, prefs(None), cx);
            assert_eq!(Kosmos::get(cx).theme, base);
        });
    }
}
