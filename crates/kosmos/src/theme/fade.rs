//! Sfumatura fra due temi ([`super::set_theme_fade`]): un timer che vive solo per la durata della transizione.
//! I passi non sono agganciati al vsync e a metà strada il contrasto non è garantito.

use gpui_kit::{App, Global, Task};

use super::{Theme, show};
use crate::tokens::{FADE_STEP, Palette, mix};

/// La transizione in corso; `None` a tema fermo.
#[derive(Default)]
struct Fade(Option<Task<()>>);

impl Global for Fade {}

/// Ferma la transizione in corso, lasciando a schermo ciò che c'è.
pub(super) fn stop(cx: &mut App) {
    cx.default_global::<Fade>().0 = None;
}

/// Porta lo schermo da `from` (ciò che si vede ora, anche a metà di una transizione) a `target`.
pub(super) fn start(from: Theme, target: Theme, smooth: bool, cx: &mut App) {
    stop(cx);
    if !smooth {
        return show(target, cx);
    }
    show(blend(&from, &target, 0.), cx);
    let motion = target.motion;
    let steps = (motion.slow.as_micros() / FADE_STEP.as_micros()).max(1) as u16;
    let task = cx.spawn(async move |cx| {
        for step in 1..=steps {
            cx.background_executor().timer(FADE_STEP).await;
            cx.update(|cx| {
                if step == steps {
                    show(target, cx);
                    stop(cx);
                } else {
                    show(blend(&from, &target, motion.appear.apply(f32::from(step) / f32::from(steps))), cx);
                }
            });
        }
    });
    cx.default_global::<Fade>().0 = Some(task);
}

/// `to` con i colori a `t` (0-1) del percorso da `from`; da 1 in su è `to` stesso. Forma, testo e movimento sono
/// subito quelli di `to`.
fn blend(from: &Theme, to: &Theme, t: f32) -> Theme {
    if t >= 1. {
        return *to;
    }
    Theme { light: palette(&from.light, &to.light, t), dark: palette(&from.dark, &to.dark, t), ..*to }
}

fn palette(a: &Palette, b: &Palette, t: f32) -> Palette {
    let m = |x, y| mix(x, y, t);
    let n = |x: f32, y: f32| x + (y - x) * t.max(0.);
    Palette {
        desk: m(a.desk, b.desk),
        bg: m(a.bg, b.bg),
        surface: m(a.surface, b.surface),
        raised: m(a.raised, b.raised),
        float: m(a.float, b.float),
        hover: m(a.hover, b.hover),
        press: m(a.press, b.press),
        line: m(a.line, b.line),
        line_strong: m(a.line_strong, b.line_strong),
        fg: m(a.fg, b.fg),
        fg2: m(a.fg2, b.fg2),
        fg3: m(a.fg3, b.fg3),
        primary: m(a.primary, b.primary),
        on_primary: m(a.on_primary, b.on_primary),
        accent: m(a.accent, b.accent),
        on_accent: m(a.on_accent, b.on_accent),
        highlight: m(a.highlight, b.highlight),
        ok: m(a.ok, b.ok),
        warn: m(a.warn, b.warn),
        err: m(a.err, b.err),
        info: m(a.info, b.info),
        scrim: m(a.scrim, b.scrim),
        series: std::array::from_fn(|i| m(a.series[i], b.series[i])),
        gradient_top: m(a.gradient_top, b.gradient_top),
        gradient_bottom: m(a.gradient_bottom, b.gradient_bottom),
        top_highlight: m(a.top_highlight, b.top_highlight),
        glow: n(a.glow, b.glow),
        aura: n(a.aura, b.aura),
        ..*b
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Hsla, TestAppContext};

    use super::{FADE_STEP, Fade, Theme, blend};
    use crate::presets;
    use crate::theme::{Kosmos, install, replace_theme, set_theme_fade};

    fn close(a: Hsla, b: Hsla) -> bool {
        let (a, b) = (a.to_rgb(), b.to_rgb());
        [a.r - b.r, a.g - b.g, a.b - b.b, a.a - b.a].iter().all(|d| d.abs() < 0.01)
    }

    #[test]
    fn ends_are_the_two_themes() {
        let (a, b) = (presets::athena(), presets::respiro());
        assert_eq!(blend(&a, &b, 1.), b);
        let start = blend(&a, &b, 0.);
        assert!(close(start.dark.bg, a.dark.bg) && close(start.light.accent, a.light.accent));
        assert_eq!(start.shape, b.shape);
    }

    #[test]
    fn an_interrupted_blend_restarts_from_what_is_shown() {
        let (a, b, c) = (presets::athena(), presets::respiro(), presets::iris());
        let shown = blend(&a, &b, 0.4);
        let next = blend(&shown, &c, 0.);
        assert!(close(next.dark.accent, shown.dark.accent) && close(next.light.bg, shown.light.bg));
    }

    #[test]
    fn a_hue_across_zero_does_not_go_round_the_wheel() {
        let with = |h: f32| -> Theme {
            let mut t = presets::athena();
            t.dark.accent = Hsla { h, s: 1., l: 0.5, a: 1. };
            t
        };
        let mid = blend(&with(0.98), &with(0.02), 0.5).dark.accent.to_rgb();
        assert!(mid.r > 0.95 && mid.g < 0.15 && mid.b < 0.15, "{mid:?}");
    }

    #[gpui_kit::test]
    fn the_fade_ends_on_the_exact_theme_with_no_timer(cx: &mut TestAppContext) {
        let next = presets::respiro();
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(presets::athena(), true, cx);
            set_theme_fade(true, cx);
            replace_theme(next, cx);
            assert_ne!(Kosmos::get(cx).theme, next);
            assert!(cx.global::<Fade>().0.is_some());
        });
        for _ in 0..200 {
            cx.executor().advance_clock(FADE_STEP);
            cx.run_until_parked();
        }
        cx.update(|cx| {
            assert_eq!(Kosmos::get(cx).theme, next);
            assert!(cx.global::<Fade>().0.is_none());
        });
    }
}
