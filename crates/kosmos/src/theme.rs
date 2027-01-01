//! Il tema di un'app e lo stato globale di Kosmos (tema + aspetto chiaro/scuro).

use gpui_kit::component::theme::{Theme as KitTheme, ThemeMode};
use gpui_kit::{App, Global, Hsla, Pixels, Size, Window, px, size};

use crate::tokens::{Controls, Fonts, Motion, Palette, RenderProfile, Shape, Space, TypeScale};

mod density;
mod derive;
mod fade;
mod scope;

pub use derive::ThemeRecipe;
pub use scope::ThemeScope;
pub(crate) use derive::corrected;

/// L'identità visiva di un'app: stessi componenti, token suoi.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub name: &'static str,
    pub light: Palette,
    pub dark: Palette,
    pub shape: Shape,
    /// Scala di spaziatura (densità del preset); `shape.page_pad` e `shape.gutter` ne sono passi.
    pub space: Space,
    pub motion: Motion,
    pub fonts: Fonts,
    /// Scala tipografica a 8 ruoli.
    pub type_scale: TypeScale,
    pub controls: Controls,
}

impl Theme {
    /// Il tema di Athena: `kosmos::presets::athena()`.
    pub fn athena() -> Self {
        crate::presets::athena()
    }

    pub fn palette(&self, dark: bool) -> &Palette {
        if dark { &self.dark } else { &self.light }
    }
}

/// Stato globale: un solo tema per processo, aspetto commutabile a caldo.
#[derive(Clone, Copy, Debug)]
pub struct Kosmos {
    /// Il tema in uso: `base` con accento, alto contrasto, scala del testo e profilo applicati, in quest'ordine.
    pub theme: Theme,
    /// Il tema come lo ha dato l'app, senza accento e preferenze.
    pub(crate) base: Theme,
    /// Accento scelto ([`set_accent`]); `None` = quello del tema.
    accent: Option<Hsla>,
    /// I cambi di colore sfumano ([`set_theme_fade`]).
    fade: bool,
    pub dark: bool,
    pub high_contrast: bool,
    pub text_scale: f32,
    /// Profilo di resa scelto dall'app ([`set_render_profile`]).
    pub profile: RenderProfile,
    /// `true` se l'aspetto viene dal sistema ([`crate::install_system`] senza `dark` forzato).
    follows_system: bool,
    /// `true` se `install` ha dato a gpui-component i token di Kosmos; con `install_tokens` il tema di gpui-component resta dell'app.
    sync_components: bool,
}

impl Global for Kosmos {}

impl Kosmos {
    fn new(theme: Theme, dark: bool, sync_components: bool) -> Self {
        Self { theme, base: theme, accent: None, fade: false, dark, high_contrast: false, text_scale: 1., profile: RenderProfile::Full, follows_system: false, sync_components }
    }

    /// L'unico punto che ricava il tema in uso: lo stato dà lo stesso tema in qualunque ordine sia stato cambiato.
    fn derived(&self) -> Theme {
        let mut t = self.accent.map_or(self.base, |tint| self.base.with_accent(tint));
        if self.high_contrast {
            t = t.high_contrast();
            // L'alto contrasto garantisce il riempimento, non l'accento scritto su hover, premuto e fondi tenui.
            if self.accent.is_some() {
                t = t.readable_accent();
            }
        }
        t.scaled(self.text_scale).for_profile(self.profile)
    }

    pub fn get(cx: &App) -> &Kosmos {
        cx.global::<Kosmos>()
    }

    pub fn palette(&self) -> &Palette {
        self.theme.palette(self.dark)
    }
}

/// Dimensione della finestra principale: `KOSMOS_WINDOW=<L>x<A>` (cattura di `scripts/scatta.sh`, prova delle
/// larghezze) o `default`.
pub fn window_size(default: Size<Pixels>) -> Size<Pixels> {
    let parsed = std::env::var("KOSMOS_WINDOW").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some(size(px(w.parse().ok()?), px(h.parse().ok()?)))
    });
    parsed.unwrap_or(default)
}

/// Da chiamare una volta dopo `gpui_kit::init`: fissa tema e aspetto e allinea gpui-component.
pub fn install(theme: Theme, dark: bool, cx: &mut App) {
    fade::stop(cx);
    cx.set_global(Kosmos::new(theme, dark, true));
    sync_component_theme(cx);
    install_tooltip_timing(&theme, cx);
    crate::components::bind_reorder_keys(cx);
    crate::components::bind_board_keys(cx);
    crate::components::watch_back_key(cx);
}

/// Un solo ritardo per tooltip e hover card: `Motion::hover_open` (apertura) e `hover_close` (tolleranza fra un innesco e il successivo).
fn install_tooltip_timing(theme: &Theme, cx: &mut App) {
    gpui_kit::base::TooltipDefaults::new().with_show_delay(theme.motion.hover_open).with_grace_period(theme.motion.hover_close).install(cx);
}

/// Come [`install`] ma senza toccare il tema di gpui-component: per le app che lo impostano da sé
/// (Riftgate, `theme::apply`). `set_dark` allora cambia solo il global e ridisegna.
pub fn install_tokens(theme: Theme, dark: bool, cx: &mut App) {
    fade::stop(cx);
    cx.set_global(Kosmos::new(theme, dark, false));
    install_tooltip_timing(&theme, cx);
    crate::components::bind_reorder_keys(cx);
    crate::components::bind_board_keys(cx);
    crate::components::watch_back_key(cx);
}

/// Cambia aspetto a caldo e ridisegna la finestra.
pub fn set_dark(dark: bool, window: &mut Window, cx: &mut App) {
    cx.global_mut::<Kosmos>().dark = dark;
    if Kosmos::get(cx).sync_components {
        sync_component_theme(cx);
    }
    window.refresh();
}

/// Alto contrasto e scala del testo (1 = invariata) a caldo: rideriva il tema dal `base` dell'app e ridisegna tutto.
pub fn set_accessibility(high_contrast: bool, text_scale: f32, cx: &mut App) {
    let k = cx.global_mut::<Kosmos>();
    if (k.high_contrast, k.text_scale) == (high_contrast, text_scale) {
        return;
    }
    k.high_contrast = high_contrast;
    k.text_scale = text_scale;
    rederive(cx);
}

/// Profilo di resa a caldo (l'app lo sceglie all'avvio): aspetto, accento, contrasto e scala restano.
pub fn set_render_profile(profile: RenderProfile, cx: &mut App) {
    let k = cx.global_mut::<Kosmos>();
    if k.profile == profile {
        return;
    }
    k.profile = profile;
    rederive(cx);
}

/// Accento a caldo, scelto dall'utente nell'app o nel sistema; `None` torna a quello del tema. Qualunque tinta va bene: se ne
/// sposta la luminosità finché si legge ([`Theme::with_accent`]), anche con l'alto contrasto e in qualunque ordine rispetto a
/// tema, aspetto, contrasto e scala. Con [`crate::SystemOptions::follow_accent`] quello del sistema
/// torna a ogni cambio delle sue preferenze.
pub fn set_accent(accent: Option<Hsla>, cx: &mut App) {
    let k = cx.global_mut::<Kosmos>();
    if k.accent == accent {
        return;
    }
    k.accent = accent;
    rederive(cx);
}

/// Dopo un cambio di stato: tema nuovo, gpui-component allineato, un ridisegno.
fn rederive(cx: &mut App) {
    let k = *Kosmos::get(cx);
    let target = k.derived();
    let smooth = k.fade && k.profile == RenderProfile::Full && !cx.reduce_motion() && (k.theme.light, k.theme.dark) != (target.light, target.dark);
    fade::start(k.theme, target, smooth, cx);
}

/// Mette `theme` a schermo.
fn show(theme: Theme, cx: &mut App) {
    let k = cx.global_mut::<Kosmos>();
    k.theme = theme;
    if k.sync_components {
        sync_component_theme(cx);
    }
    cx.refresh_windows();
}

/// Facoltativo, spento di default: i cambi del tema effettivo (tema, accento, contrasto) sfumano i colori in
/// `Motion::slow` invece di scattare; mai in [`RenderProfile::Lite`] né con il movimento ridotto. Il passaggio
/// chiaro/scuro ([`set_dark`]) non ricava un tema nuovo e resta secco. Due limiti: i passi vengono da un timer, non
/// dal vsync, e a metà transizione il contrasto non è garantito.
pub fn set_theme_fade(on: bool, cx: &mut App) {
    cx.global_mut::<Kosmos>().fade = on;
    if !on {
        rederive(cx);
    }
}

/// Cambia aspetto in tutte le finestre (il sistema ne cambia uno solo, il tema è globale).
pub(crate) fn set_dark_all(dark: bool, cx: &mut App) {
    if Kosmos::get(cx).dark == dark {
        return;
    }
    cx.global_mut::<Kosmos>().dark = dark;
    if Kosmos::get(cx).sync_components {
        sync_component_theme(cx);
    }
    cx.refresh_windows();
}

pub(crate) fn follows_system(cx: &App) -> bool {
    Kosmos::get(cx).follows_system
}

pub(crate) fn mark_following_system(cx: &mut App) {
    cx.global_mut::<Kosmos>().follows_system = true;
}

/// Sostituisce il tema dell'app a caldo e ridisegna tutte le finestre una volta: aspetto chiaro/scuro, segui-sistema,
/// accento seguito, alto contrasto, scala del testo e profilo restano quelli in uso. I colori cambiano di colpo, salvo
/// [`set_theme_fade`].
pub fn replace_theme(theme: Theme, cx: &mut App) {
    cx.global_mut::<Kosmos>().base = theme;
    install_tooltip_timing(&theme, cx);
    rederive(cx);
}

/// Porta i token in gpui-component, così i suoi widget (input, menu, tabelle) parlano la stessa lingua.
fn sync_component_theme(cx: &mut App) {
    let k = *Kosmos::get(cx);
    KitTheme::change(if k.dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
    // `update`, non `global_mut`: da gpui-component 0.9 il tema tiene i colori anche in `tokens` (sfondi) e in una
    // copia per gpui-base (barre di scorrimento); solo `update` li riallinea dopo la modifica.
    KitTheme::update(cx, |t| {
        t.font_family = k.theme.fonts.ui.into();
        t.mono_font_family = k.theme.fonts.mono.into();
        t.font_size = k.theme.type_scale.body.size;
        t.radius = k.theme.shape.r_md;
        t.radius_lg = k.theme.shape.r_lg;
        t.shadow = k.theme.shape.card_shadow;
        t.sheet.margin_top = px(0.);
        t.colors = crate::component_colors::colors(k.palette());
        // Durate e curva di ingresso/uscita dei dialog di gpui-component (`DialogEntrance::FadeSlide`, `duration_normal`).
        let m = k.theme.motion;
        t.motion.duration_fast = m.fast;
        t.motion.duration_normal = m.slow;
        t.motion.duration_slow = m.slow;
        t.motion.easing_enter = gpui_kit::base::Easing::Custom(std::rc::Rc::new(move |x| m.appear.apply(x)));
    });
}

#[cfg(test)]
mod order_tests;
