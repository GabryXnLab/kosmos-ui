use gpui_kit::{Hsla, Rgba};

use super::{athena, iris, respiro, riftgate_mono};
use crate::tokens::{Easing, Palette, hex, mix};
use crate::{Theme, ThemeRecipe};

fn luminance(c: Hsla) -> f32 {
    let c = Rgba::from(c);
    let ch = |v: f32| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b)
}

fn contrast(a: Hsla, b: Hsla) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn themes() -> [Theme; 4] {
    [athena(), riftgate_mono(), iris(), respiro()]
}

/// Lo scheletro si vede da fermo: almeno 1,4:1 su `surface` e `bg` nei tre temi (athena scuro e chiaro, mono).
#[test]
fn skeleton_is_visible_on_surfaces() {
    for t in themes() {
        for p in [&t.dark, &t.light] {
            for (s, name) in [(p.surface, "surface"), (p.bg, "bg")] {
                let r = contrast(p.skeleton_of(s), s);
                assert!(r >= 1.4, "{} scheletro su {name}: {r:.2}", t.name);
            }
        }
    }
}

/// Testo e testo secondario AA (4,5) su ogni superficie; le didascalie almeno 3:1 (testo piccolo non essenziale).
#[test]
fn text_contrast_on_every_surface() {
    for t in themes() {
        for p in [t.light, t.dark] {
            // fg3 è anche il «—» del valore ignoto (regola di Riftgate): nel mono regge AA come il resto del testo, hover compreso.
            let fg3_min = if t.name == riftgate_mono().name { 4.5 } else { 3.0 };
            for (s, name) in [(p.bg, "bg"), (p.surface, "surface"), (p.raised, "raised"), (p.float, "float"), (p.hover, "hover")] {
                assert!(contrast(p.fg, s) >= 4.5, "{} fg su {name}", t.name);
                assert!(contrast(p.fg2, s) >= 4.5, "{} fg2 su {name}: {}", t.name, contrast(p.fg2, s));
                assert!(contrast(p.fg3, s) >= fg3_min, "{} fg3 su {name}: {}", t.name, contrast(p.fg3, s));
            }
            assert!(contrast(p.on_primary, p.primary) >= 4.5, "{} testo sul primario", t.name);
            assert!(contrast(p.on_accent, p.accent) >= 4.5, "{} testo sull'accento", t.name);
        }
    }
}

/// Riftgate Mono: gli stati (ok, warn, err, info) e l'accento, usati come testo, reggono AA (4,5:1) su ogni superficie, nei due temi
/// (il test AA di Riftgate misura così: `ok` 0x15803D su `bg` dava 4,48).
#[test]
fn mono_state_colors_meet_aa_on_every_surface() {
    let t = riftgate_mono();
    for p in [t.light, t.dark] {
        for (s, sn) in [(p.bg, "bg"), (p.surface, "surface"), (p.raised, "raised"), (p.float, "float"), (p.hover, "hover")] {
            for (c, cn) in [(p.ok, "ok"), (p.warn, "warn"), (p.err, "err"), (p.info, "info"), (p.accent, "accent")] {
                let r = contrast(c, s);
                assert!(r >= 4.5, "mono {} {cn} su {sn}: {r:.3}", if p.dark { "scuro" } else { "chiaro" });
            }
        }
    }
}

/// Il testo sul primario e sull'accento resta ≥ 4,0 in hover (il chiaro di Athena parte da 4,94: a 4,5 lo stato non si vedrebbe; deviazione dal §C2) e pressione (colori derivati, §C2); il disabilitato
/// non scende sotto 1,5 sul suo fondo (soglia misurata alla prima scrittura: da non peggiorare).
#[test]
fn derived_state_contrast() {
    for t in themes() {
        for p in [t.light, t.dark] {
            for (c, on_c, name) in [(p.primary, p.on_primary, "primario"), (p.accent, p.on_accent, "accento")] {
                for (f, st) in [(p.hover_of(c, p.surface), "hover"), (p.press_of(c, p.surface), "press")] {
                    assert!(contrast(on_c, f) >= 4.0, "{} {} {name} {st}: {:.2} (base {:.2})", t.name, if p.dark { "scuro" } else { "chiaro" }, contrast(on_c, f), contrast(on_c, c));
                }
            }
            for s in [p.bg, p.surface, p.raised] {
                let r = contrast(p.disabled_of(p.fg, s), s);
                assert!(r >= 1.5, "{} fg disabilitato: {r:.2}", t.name);
            }
        }
    }
}

/// Il testo di un `Button` disabilitato regge 3:1 sul suo fondo (§C2): primario e pericolo pieni (fondo schiarito verso `surface`),
/// secondario (`raised` spento), ghost e pericolo a contorno (fondo del livello).
#[test]
fn disabled_button_text_contrast() {
    for t in themes() {
        for p in [t.light, t.dark] {
            let fondi = [
                (p.disabled_of(p.primary, p.surface), p.on_primary, "primario"),
                (p.disabled_of(p.err, p.surface), p.on_primary, "pericolo pieno"),
                (p.disabled_of(p.raised, p.surface), p.fg, "secondario"),
                (p.surface, p.fg2, "ghost su surface"),
                (p.bg, p.fg2, "ghost su bg"),
                (p.raised, p.fg2, "ghost su raised"),
            ];
            for (on, fg, name) in fondi {
                let testo = p.disabled_text(fg, on);
                let r = contrast(testo, on);
                assert!(r >= 3.0, "{} {} {name} disabilitato: {r:.2}", t.name, if p.dark { "scuro" } else { "chiaro" });
            }
        }
    }
}

/// Hover e pressione si vedono (P-04a, revisione agy-ui: 0,06 e 0,10 erano impercettibili) e la pressione è un colore, non
/// una dissolvenza del controllo.
#[test]
fn hover_and_press_are_visible() {
    for t in themes() {
        for p in [t.light, t.dark] {
            // Il tetto in chiaro viene dal contrasto del testo sul primario (≥ 4,0, `derived_state_contrast`): Athena 0,11, Mono 0,15.
            let (hover, press) = if p.dark { (0.12, 0.18) } else { (0.10, 0.11) };
            assert!(p.state.hover >= hover && p.state.press >= press && p.state.press > p.state.hover, "{} {:?}", t.name, p.state);
        }
    }
}

/// Alfa composto sul fondo: la tinta con trasparenza (serie 8 di Mono) si giudica come appare.
fn over(c: Hsla, bg: Hsla) -> Hsla {
    crate::tokens::mix(bg, c.opacity(1.), c.a)
}

/// Le 8 tinte di serie reggono su `surface` e `raised` (grafica: 3:1) in ogni tema e preset.
#[test]
fn series_contrast_on_surface_and_raised() {
    for t in themes() {
        for p in [t.light, t.dark] {
            assert_eq!(p.series.len(), 8);
            for (i, c) in p.series.iter().enumerate() {
                for (s, name) in [(p.surface, "surface"), (p.raised, "raised")] {
                    let r = contrast(over(*c, s), s);
                    assert!(r >= 3.0, "{} {} series[{i}] su {name}: {r:.2}", t.name, if p.dark { "scuro" } else { "chiaro" });
                }
            }
        }
    }
}

/// Le tinte di serie di Athena si possono usare anche come testo (4,5:1 su `surface`) salvo l'oro/arancio chiaro dichiarato nel rapporto.
#[test]
fn athena_series_readable_as_text() {
    let t = athena();
    for p in [t.light, t.dark] {
        for (i, c) in p.series.iter().enumerate() {
            let r = contrast(*c, p.surface);
            assert!(r >= 4.5, "athena {} series[{i}] come testo su surface: {r:.2}", if p.dark { "scuro" } else { "chiaro" });
        }
    }
}

/// Gradiente e luce: Athena li ha, Mono è piatto e senza alone né banda.
#[test]
fn depth_tokens_per_preset() {
    let (a, m) = (athena(), riftgate_mono());
    for p in [a.light, a.dark] {
        assert!(p.has_surface_gradient() && p.top_highlight.a > 0. && p.glow > 0. && p.aura > 0.);
        assert!(!p.shadow(crate::Elevation::AccentGlow, true).is_empty());
    }
    for p in [m.light, m.dark] {
        assert!(!p.has_surface_gradient() && p.top_highlight.a == 0. && p.glow == 0. && p.aura == 0.);
        assert!(p.shadow(crate::Elevation::AccentGlow, true).is_empty());
        assert_eq!(p.gradient_top, p.surface);
    }
    // raised e float sono livelli distinti in Athena scuro.
    assert_ne!(a.dark.raised, a.dark.float);
}

#[test]
fn palettes_declare_their_mode() {
    for t in themes() {
        assert!(t.dark.dark && !t.light.dark, "{}", t.name);
    }
}

/// Le curve partono da 0 e arrivano a 1; la molla supera 1 di poco e non oscilla sotto.
#[test]
fn easing_endpoints_and_spring_overshoot() {
    for e in [Easing::EaseOut, Easing::EaseInOut, Easing::Spring] {
        assert!(e.apply(0.).abs() < 1e-6 && (e.apply(1.) - 1.).abs() < 1e-6, "{e:?}");
    }
    let peak = (0..=100).map(|i| Easing::Spring.apply(i as f32 / 100.)).fold(0f32, f32::max);
    assert!(peak > 1.0 && peak < 1.1, "picco {peak}");
}

/// P-15: `Controls` tiene solo varianti e le misure che non derivano dalla scala; Athena e Riftgate Mono scelgono le loro.
#[test]
fn controls_match_each_app() {
    use gpui_kit::{FontWeight, px};

    use crate::components::{IconName, Ink};
    use crate::tokens::*;

    let a = athena().controls;
    assert_eq!((a.switch_h, a.progress_h, a.card_pad, a.table_outer_pad_x), (px(22.), px(8.), px(20.), px(0.)));
    assert_eq!((a.strong_weight, a.note_ink, a.edge, a.outline, a.inset_bg), (FontWeight::SEMIBOLD, Ink::Fg2, BorderTone::Line, None, Level::Raised));
    assert_eq!((a.danger, a.progress_fill, a.segmented, a.error, a.menu_ink), (DangerStyle::Filled, ProgressFill::Accent, SegmentedStyle::Raised, ErrorStyle::Tinted, Ink::Fg));
    assert_eq!((a.toast, a.metric, a.page_header, a.table_sort, a.list_row), (ToastStyle::Glyph, MetricStyle::Tile, PageHeaderStyle::Inline, SortCycle::ThreeState, ListRowStyle::Card));
    assert_eq!((a.field_radius, a.icon_button_radius, a.pill_radius, a.state_tile_radius), (RadiusStep::Xs, RadiusStep::Control, RadiusStep::Control, RadiusStep::Lg));
    assert_eq!((a.error_icon, a.dot_halo, a.confirm_consequences, a.hover), (IconName::TriangleAlert, DotHalo::Ring, ConsequencesStyle::Boxed, HoverStyle::Lift));
    assert!(!athena().motion.shimmer.is_zero());

    let m = riftgate_mono().controls;
    assert_eq!((m.switch_h, m.progress_h, m.card_pad, m.table_outer_pad_x), (px(20.), px(3.), px(10.), px(14.)));
    assert_eq!((m.strong_weight, m.note_ink, m.edge, m.outline, m.inset_bg), (FontWeight::MEDIUM, Ink::Fg3, BorderTone::Strong, Some(BorderTone::Line), Level::Bg));
    assert_eq!((m.danger, m.progress_fill, m.segmented, m.error, m.menu_ink), (DangerStyle::Outline, ProgressFill::Fg, SegmentedStyle::Primary, ErrorStyle::Boxed, Ink::Fg2));
    assert_eq!((m.toast, m.metric, m.page_header, m.table_sort, m.list_row), (ToastStyle::Dot, MetricStyle::Compact, PageHeaderStyle::Wrapping, SortCycle::TwoState, ListRowStyle::Ledger));
    assert_eq!((m.field_radius, m.icon_button_radius, m.pill_radius, m.state_tile_radius), (RadiusStep::Control, RadiusStep::Sm, RadiusStep::Xs, RadiusStep::Md));
    assert_eq!((m.error_icon, m.dot_halo, m.confirm_consequences, m.hover), (IconName::CircleAlert, DotHalo::OkShadow, ConsequencesStyle::Bulleted, HoverStyle::Fill));
    assert_eq!((m.button_pad_x * 30.).round(), 13.);
    assert!(riftgate_mono().motion.shimmer.is_zero());
}

#[test]
fn hover_card_delays_come_from_tokens() {
    use std::time::Duration;
    for t in [athena(), riftgate_mono()] {
        assert_eq!((t.motion.hover_open, t.motion.hover_close), (Duration::from_millis(700), Duration::from_millis(300)));
    }
}

#[test]
fn compact_rail_is_narrower_and_selected_by_rail_width() {
    for t in themes() {
        let s = t.shape;
        assert!(s.rail_w_compact < s.rail_w && s.rail_w_compact > s.icon + s.icon);
        assert_eq!(s.rail_width(true), s.rail_w_compact);
        assert_eq!(s.rail_width(false), s.rail_w);
    }
}

/// P-10: nell'alto contrasto il testo regge 7:1 su ogni livello, i bordi dei controlli 3:1, il testo sul primario e
/// sull'accento 7:1, i colori di stato 7:1; la forma resta quella del preset.
#[test]
fn high_contrast_contrast() {
    for base in themes() {
        let t = base.high_contrast();
        assert_eq!((t.shape, t.space, t.motion), (base.shape, base.space, base.motion), "{}: la forma non cambia", t.name);
        for p in [t.light, t.dark] {
            let name = format!("{} {}", t.name, if p.dark { "scuro" } else { "chiaro" });
            for (s, lv) in [(p.bg, "bg"), (p.surface, "surface"), (p.raised, "raised"), (p.float, "float")] {
                for (c, n) in [(p.fg, "fg"), (p.fg2, "fg2"), (p.fg3, "fg3"), (p.ok, "ok"), (p.warn, "warn"), (p.err, "err"), (p.info, "info"), (p.highlight, "highlight")] {
                    assert!(contrast(c, s) >= 7., "{name} {n} su {lv}: {:.2}", contrast(c, s));
                }
                assert!(contrast(p.line, s) >= 3., "{name} line su {lv}: {:.2}", contrast(p.line, s));
                assert!(contrast(p.line_strong, s) >= 4.5, "{name} line_strong su {lv}: {:.2}", contrast(p.line_strong, s));
                assert!(contrast(p.primary, s) >= 3. && contrast(p.accent, s) >= 3., "{name} primario/accento su {lv}");
            }
            assert!(contrast(p.on_primary, p.primary) >= 7., "{name} testo sul primario");
            assert!(contrast(p.on_accent, p.accent) >= 7., "{name} testo sull'accento");
            assert!(contrast(p.on_primary, p.hover_of(p.primary, p.surface)) >= 4.5, "{name} primario in hover");
        }
    }
}

/// Lo `Spinner` (di default `fg2`) si vede da fermo come un elemento grafico: almeno 3:1 su ogni superficie in cui sta.
#[test]
fn spinner_is_visible_on_every_surface() {
    for t in themes() {
        for p in [&t.dark, &t.light] {
            for (s, name) in [(p.bg, "bg"), (p.surface, "surface"), (p.raised, "raised"), (p.float, "float")] {
                let r = contrast(p.fg2, s);
                assert!(r >= 3., "{} spinner (fg2) su {name}: {r:.2}", t.name);
            }
        }
    }
}

/// Segnaposto di `Picture`: spinner di almeno 32 px, in `fg2` con contrasto 3:1 sul fondo `raised` in ogni tema.
#[test]
fn picture_placeholder_spinner_is_visible() {
    for t in themes() {
        let size = crate::components::placeholder_spinner_size(&t.shape);
        assert!(size >= gpui_kit::px(32.), "{}: spinner {size:?}", t.name);
        for p in [&t.dark, &t.light] {
            let r = contrast(p.fg2, p.raised);
            assert!(r >= 3., "{} spinner su raised: {r:.2}", t.name);
        }
    }
}

/// Iris (D262): gli stati e la coppia primario/accento si leggono su `surface` e `raised` (testo 4,5, grafica 3) nei due
/// temi, come misura `contrasto.py` del mockup; gradiente, luce e alone presenti; densità compatta e card con ombra.
#[test]
fn iris_matches_mockup() {
    let t = iris();
    assert_eq!(t.space, crate::tokens::Space::compact());
    assert!(t.shape.card_shadow && !t.shape.pill_controls);
    for p in [t.light, t.dark] {
        let tema = if p.dark { "scuro" } else { "chiaro" };
        assert!(p.has_surface_gradient() && p.top_highlight.a > 0. && p.glow > 0. && p.aura > 0., "iris {tema}: profondità");
        for (s, sn) in [(p.surface, "surface"), (p.raised, "raised")] {
            for (c, cn) in [(p.ok, "ok"), (p.warn, "warn"), (p.err, "err"), (p.info, "info")] {
                let r = contrast(c, s);
                assert!(r >= 4.5, "iris {tema} {cn} su {sn}: {r:.2}");
            }
            for (c, cn) in [(p.primary, "primary"), (p.accent, "accent")] {
                let r = contrast(c, s);
                assert!(r >= 3., "iris {tema} {cn} su {sn}: {r:.2}");
            }
        }
    }
}

/// Il colore come arriva sullo schermo, a 8 bit per canale.
fn eight_bit(c: Hsla) -> Hsla {
    let c = Rgba::from(c);
    let q = |v: f32| (v * 255.).round() / 255.;
    Rgba { r: q(c.r), g: q(c.g), b: q(c.b), a: c.a }.into()
}

fn levels(p: &Palette) -> [(Hsla, &'static str); 4] {
    [(p.bg, "bg"), (p.surface, "surface"), (p.raised, "raised"), (p.float, "float")]
}

/// Accento come testo sui livelli, su hover e premuto e sui fondi tenui sopra ciascuno.
fn assert_readable(p: &Palette, what: &str) {
    let soft = if p.dark { 0.14 } else { 0.11 };
    for (on, level) in levels(p).into_iter().chain([(p.hover, "hover"), (p.press, "press")]) {
        for (bg, kind) in [(on, "pieno"), (mix(on, p.accent, soft), "soft"), (p.soft_of(p.accent, on), "soft_of")] {
            let r = contrast(eight_bit(p.accent), eight_bit(bg));
            assert!(r >= 4.5, "{what}: accento su {level} {kind} {r:.3}");
        }
    }
}

/// Accento leggibile come testo ([`assert_readable`]) e testo sul riempimento leggibile a riposo, in hover e premuto.
fn assert_accent(p: &Palette, what: &str) {
    assert_eq!((p.primary, p.on_primary), (p.accent, p.on_accent), "{what}");
    assert_readable(p, what);
    for (on, level) in levels(p) {
        for (fill, state) in [(p.accent, "riposo"), (p.hover_of(p.accent, on), "hover"), (p.press_of(p.accent, on), "premuto")] {
            let r = contrast(eight_bit(p.on_accent), eight_bit(fill));
            assert!(r >= 4.5, "{what}: testo sull'accento, {state} su {level} {r:.3}");
        }
    }
}

/// 360 tinte e gli estremi (grigi, nero, bianco, primari) su ogni preset nei due aspetti: nessuna resta illeggibile e
/// il resto della palette non si muove.
#[test]
fn with_accent_keeps_contrast_for_every_tint() {
    let wheel = (0..360).map(|h| gpui_kit::Hsla { h: h as f32 / 360., s: 0.8, l: 0.55, a: 1. });
    let extremes = [0x000000, 0xFFFFFF, 0x808080, 0xFFFF00, 0x0000FF, 0xFF0000, 0x00FF00, 0x00FFFF, 0xFF00FF, 0x010101, 0xFEFEFE].map(hex);
    let tints: Vec<Hsla> = wheel.chain(extremes).collect();
    for base in themes() {
        for tint in &tints {
            let t = base.with_accent(*tint);
            for (p, old) in [(t.light, base.light), (t.dark, base.dark)] {
                assert_accent(&p, &format!("{} {} {tint:?}", t.name, if p.dark { "scuro" } else { "chiaro" }));
                let rest = Palette { accent: old.accent, on_accent: old.on_accent, primary: old.primary, on_primary: old.on_primary, ..p };
                assert_eq!(rest, old, "{}", t.name);
            }
            let hc = t.high_contrast().readable_accent();
            for p in [hc.light, hc.dark] {
                let what = format!("{} alto contrasto {} {tint:?}", t.name, if p.dark { "scuro" } else { "chiaro" });
                assert_readable(&p, &what);
                let r = contrast(eight_bit(p.on_accent), eight_bit(p.accent));
                assert!(r >= 4.5, "{what}: testo sull'accento {r:.3}");
            }
        }
    }
}

/// Testi e stati di respiro ≥ 4,5:1 sui livelli (i valori dei mockup corretti dalla derivazione) e soglie da telefono.
#[test]
fn respiro_meets_aa_on_every_level() {
    let t = respiro();
    for p in [t.light, t.dark] {
        let mode = if p.dark { "scuro" } else { "chiaro" };
        assert_accent(&p, &format!("respiro {mode}"));
        for (on, level) in levels(&p) {
            for (c, n) in [(p.fg, "fg"), (p.fg2, "fg2"), (p.fg3, "fg3"), (p.highlight, "highlight"), (p.ok, "ok"), (p.warn, "warn"), (p.err, "err"), (p.info, "info")] {
                let r = contrast(eight_bit(c), eight_bit(on));
                assert!(r >= 4.5, "respiro {mode} {n} su {level}: {r:.3}");
            }
        }
    }
    assert_eq!((t.shape.dock_below, t.shape.compact_below, t.controls.min_target), (gpui_kit::px(600.), gpui_kit::px(600.), gpui_kit::px(48.)));
}

/// Tutte e otto le tinte delle icone app di respiro in chiaro usano glifo bianco con contrasto >= 4,5:1.
#[test]
fn respiro_light_app_icons_use_white_glyph_with_aa_contrast() {
    let p = respiro().light;
    for i in 0..8 {
        let tone = p.series(i);
        let (_, _, _, _, ink) = crate::tokens::app_grid::app_icon_tile_colors(tone);
        let r = contrast(gpui_kit::white(), tone);
        assert_eq!(ink, gpui_kit::white(), "respiro chiaro series[{i}] deve usare glifo bianco (W={r:.2})");
        assert!(r >= 4.5, "respiro chiaro series[{i}] contrasto col bianco: {r:.2}");
    }
}

#[test]
fn recipe_builds_readable_themes_for_any_neutral() {
    for hue in (0..360).step_by(30) {
        for chroma in [0., 0.015, 0.04] {
            for form in themes() {
                let t = ThemeRecipe { name: "prova", neutral_hue: hue as f32, neutral_chroma: chroma, accent: hex(0x808000), form }.theme();
                assert_eq!((t.shape, t.space, t.motion), (form.shape, form.space, form.motion));
                for p in [t.light, t.dark] {
                    let what = format!("{} {hue} {chroma} {}", form.name, if p.dark { "scuro" } else { "chiaro" });
                    assert_accent(&p, &what);
                    for (on, level) in levels(&p) {
                        for (c, n) in [(p.fg, "fg"), (p.fg2, "fg2"), (p.fg3, "fg3"), (p.ok, "ok"), (p.warn, "warn"), (p.err, "err"), (p.info, "info")] {
                            let r = contrast(eight_bit(c), eight_bit(on));
                            assert!(r >= 4.5, "{what} {n} su {level}: {r:.3}");
                        }
                    }
                }
            }
        }
    }
}
