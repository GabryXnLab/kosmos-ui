//! Token del design system. I componenti leggono solo questi: un'app cambia aspetto dando un altro
//! [`crate::Theme`], mai scrivendo colori, raggi o durate nelle viste.

pub(crate) mod app_grid;
mod controls;
pub(crate) mod dock;
pub(crate) mod glass;
pub(crate) mod lock;
mod motion;
mod oklch;
mod palette;
pub(crate) mod pick;
mod profile;
pub(crate) mod notif_card;
pub(crate) mod round;
mod shape;
mod space;
mod type_scale;
mod width;

pub use controls::{ConsequencesStyle, Controls, DangerStyle, DotHalo, ErrorStyle, HoverStyle, ListRowStyle, MetricStyle, PageHeaderStyle, ProgressFill, SegmentedStyle, SortCycle, ToastStyle};
pub use app_grid::AppMetrics;
pub use dock::HomeDockMetrics;
pub use glass::Glass;
pub use motion::{Easing, Fonts, Motion, STAGGER_MAX};
pub(crate) use motion::{DOUBLE_TAP, FADE_STEP};
pub use oklch::Oklch;
pub use pick::hue_stops;
pub(crate) use oklch::ensure;
pub use palette::{BorderTone, Elevation, Level, Palette, StateScale};
pub use profile::RenderProfile;
pub use width::WidthClass;
pub(crate) use width::SEARCH_MAX_W;
pub use shape::{MIN_TARGET, RadiusStep, Shape};
pub use space::{Space, Spacing};
pub(crate) use type_scale::FIT_TEXT_LINE;
pub use type_scale::{TypeRole, TypeScale, TypeStyle};

use gpui_kit::{Hsla, Rgba, rgb, rgba, transparent_black};


/// `0xRRGGBB` → colore.
pub fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

/// Moduli scuri e fondo chiaro di un codice QR: si legge solo così, in qualunque tema (una palette invertirebbe la polarità).
pub fn qr_colors() -> (Hsla, Hsla) {
    (hex(0x0a0a0a), hex(0xffffff))
}

/// `0xRRGGBBAA` → colore con trasparenza.
pub fn hexa(v: u32) -> Hsla {
    rgba(v).into()
}

/// Interpolazione `a`→`b` con `t` in 0-1 (fuori intervallo viene limitato), in RGBA premoltiplicato: un colore
/// trasparente non trascina la tinta e svanisce senza passare da toni intermedi.
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0., 1.);
    let (a, b) = (a.to_rgb(), b.to_rgb());
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= f32::EPSILON {
        return transparent_black();
    }
    let ch = |x: f32, y: f32| ((x * a.a) * (1. - t) + (y * b.a) * t) / alpha;
    Rgba { r: ch(a.r, b.r), g: ch(a.g, b.g), b: ch(a.b, b.b), a: alpha }.into()
}

fn luminance(c: Hsla) -> f32 {
    let c = Rgba::from(c);
    let ch = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b)
}

/// Rapporto di contrasto WCAG fra due colori opachi.
pub fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests;
