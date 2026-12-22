//! Il tema di un'app e lo stato globale di Kosmos (tema + aspetto chiaro/scuro).

use gpui_kit::component::theme::{Theme as KitTheme, ThemeMode};
use gpui_kit::{App, Global, Pixels, Size, Window, px, size};

use crate::tokens::{Controls, Fonts, Motion, Palette, Shape, Space, TypeScale};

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
    /// Il tema in uso: `base` con alto contrasto e scala del testo applicati.
    pub theme: Theme,
    /// Il tema come lo ha dato l'app, senza le preferenze di accessibilità.
    pub(crate) base: Theme,
    pub dark: bool,
    pub high_contrast: bool,
    pub text_scale: f32,
    /// `true` se l'aspetto viene dal sistema ([`crate::install_system`] senza `dark` forzato).
    follows_system: bool,
    /// `true` se `install` ha dato a gpui-component i token di Kosmos; con `install_tokens` il tema di gpui-component resta dell'app.
    sync_components: bool,
}

impl Global for Kosmos {}

impl Kosmos {
    fn new(theme: Theme, dark: bool, sync_components: bool) -> Self {
        Self { theme, base: theme, dark, high_contrast: false, text_scale: 1., follows_system: false, sync_components }
    }

    fn derived(&self) -> Theme {
        let t = if self.high_contrast { self.base.high_contrast() } else { self.base };
        t.scaled(self.text_scale)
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
    cx.set_global(Kosmos::new(theme, dark, true));
    sync_component_theme(cx);
    install_tooltip_timing(&theme, cx);
    crate::components::bind_reorder_keys(cx);
    crate::components::bind_board_keys(cx);
}

/// Un solo ritardo per tooltip e hover card: `Motion::hover_open` (apertura) e `hover_close` (tolleranza fra un innesco e il successivo).
fn install_tooltip_timing(theme: &Theme, cx: &mut App) {
    gpui_kit::base::TooltipDefaults::new().with_show_delay(theme.motion.hover_open).with_grace_period(theme.motion.hover_close).install(cx);
}

/// Come [`install`] ma senza toccare il tema di gpui-component: per le app che lo impostano da sé
/// (Riftgate, `theme::apply`). `set_dark` allora cambia solo il global e ridisegna.
pub fn install_tokens(theme: Theme, dark: bool, cx: &mut App) {
    cx.set_global(Kosmos::new(theme, dark, false));
    install_tooltip_timing(&theme, cx);
    crate::components::bind_reorder_keys(cx);
    crate::components::bind_board_keys(cx);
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
    k.theme = k.derived();
    if Kosmos::get(cx).sync_components {
        sync_component_theme(cx);
    }
    cx.refresh_windows();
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

/// Sostituisce il tema a caldo e ridisegna tutte le finestre (ricarica dei token, `dev_tokens`).
#[cfg(feature = "dev-tokens")]
pub(crate) fn replace_theme(theme: Theme, cx: &mut App) {
    let k = cx.global_mut::<Kosmos>();
    k.base = theme;
    k.theme = k.derived();
    if Kosmos::get(cx).sync_components {
        sync_component_theme(cx);
    }
    cx.refresh_windows();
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
