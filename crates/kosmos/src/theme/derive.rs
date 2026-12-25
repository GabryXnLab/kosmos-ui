//! Ruoli derivati: l'accento scelto dall'utente ([`Theme::with_accent`]) e i temi da ricetta ([`ThemeRecipe`]).
//! Della tinta si tengono tono e croma; la luminosità la decide il contrasto, quindi nessuna tinta viene rifiutata.

use gpui_kit::Hsla;

use super::Theme;
use crate::tokens::{Oklch, Palette, RenderProfile, contrast, ensure, hex, mix};

/// AA del testo, con un margine per l'arrotondamento a 8 bit del colore disegnato.
const TEXT: f32 = 4.55;
/// Grafica (icone di categoria), con lo stesso margine.
const GRAPHIC: f32 = 3.05;
/// Passi di luminosità fra il colore di partenza e il nero (chiaro) o il bianco (scuro).
const STEPS: u16 = 200;

fn levels(p: &Palette) -> [Hsla; 4] {
    [p.bg, p.surface, p.raised, p.float]
}

/// Il colore di tinta `from` spostato in luminosità, dal suo valore verso il nero o il bianco, finché passa `ok`.
fn shift(from: Oklch, dark: bool, ok: impl Fn(Hsla) -> bool) -> Hsla {
    let end = if dark { 1. } else { 0. };
    ensure(STEPS, |t| Oklch { l: from.l + (end - from.l) * t, ..from }.color(), ok)
}

/// `c` se già regge `min` su tutti i fondi, altrimenti la stessa tinta più scura (chiaro) o più chiara (scuro).
fn legible(c: Hsla, on: &[Hsla], min: f32, dark: bool) -> Hsla {
    let ok = |m: Hsla| on.iter().all(|bg| contrast(m, *bg) >= min);
    if ok(c) { c } else { shift(Oklch::of(c), dark, ok) }
}

/// I due testi possibili su un riempimento, dal preferito: bianco e il tono profondo della tinta (chiaro), l'inverso (scuro).
fn inks(tint: Oklch, dark: bool) -> [Hsla; 2] {
    let (white, deep) = (hex(0xFFFFFF), Oklch { l: 0.17, c: tint.c.min(0.04), h: tint.h }.color());
    if dark { [deep, white] } else { [white, deep] }
}

/// `c` si legge come testo sui livelli, su hover e premuto e sui fondi tenui suoi stesi sopra ciascuno
/// ([`Palette::soft`] e [`Palette::soft_of`]).
fn readable(p: &Palette, c: Hsla) -> bool {
    levels(p).iter().chain(&[p.hover, p.press]).all(|on| [*on, mix(*on, c, p.soft_alpha()), p.soft_of(c, *on)].iter().all(|bg| contrast(c, *bg) >= TEXT))
}

/// Accento e primario da `tint`: leggibile come testo ([`readable`]), con il suo testo leggibile anche in hover e premuto.
/// `inks` sono i testi ammessi sul riempimento, dal preferito.
fn fit_accent(p: Palette, tint: Oklch, inks: &[Hsla]) -> Palette {
    let levels = levels(&p);
    let ink_on = |fill: Hsla| {
        inks.iter().copied().find(|ink| {
            levels.iter().all(|on| [fill, p.hover_of(fill, *on), p.press_of(fill, *on)].iter().all(|f| contrast(*ink, *f) >= TEXT))
        })
    };
    let fill = shift(tint, p.dark, |c| readable(&p, c) && ink_on(c).is_some());
    let ink = ink_on(fill).unwrap_or(inks[0]);
    Palette { accent: fill, on_accent: ink, primary: fill, on_primary: ink, ..p }
}

fn accented(p: Palette, tint: Hsla) -> Palette {
    let tint = Oklch::of(tint);
    fit_accent(p, tint, &inks(tint, p.dark))
}

/// La palette con testi, stati, serie e accento portati al contrasto dove non lo raggiungono; il primario è l'accento.
pub(crate) fn corrected(p: Palette) -> Palette {
    let on = levels(&p);
    let text = |c: Hsla| legible(c, &on, TEXT, p.dark);
    let q = Palette {
        fg: text(p.fg),
        fg2: text(p.fg2),
        fg3: text(p.fg3),
        highlight: text(p.highlight),
        ok: text(p.ok),
        warn: text(p.warn),
        err: text(p.err),
        info: text(p.info),
        series: p.series.map(|c| legible(c, &[p.surface, p.raised], GRAPHIC, p.dark)),
        ..p
    };
    let tint = Oklch::of(p.accent);
    let [first, second] = inks(tint, p.dark);
    fit_accent(q, tint, &[p.on_accent, first, second])
}

impl Theme {
    /// Sposta l'accento dove non è [`readable`], tenendo il suo testo: dopo l'alto contrasto di un accento scelto.
    pub(crate) fn readable_accent(mut self) -> Theme {
        for p in [&mut self.light, &mut self.dark] {
            if !readable(p, p.accent) {
                *p = fit_accent(*p, Oklch::of(p.accent), &[p.on_accent]);
            }
        }
        self
    }

    /// Lo stesso tema con `tint` come accento, in chiaro e in scuro: `accent`, `primary`, i loro `on_*` e quindi
    /// l'alone e i fondi tenui. Si tiene la tinta e si sposta la luminosità quanto serve (accento ≥ 4,5:1 sui livelli, hover,
    /// premuto e fondi tenui; testo sul riempimento ≥ 4,5:1 anche in hover e premuto); neutri, `highlight`, serie e stati restano del tema.
    /// L'opacità dell'alone (`Palette::glow`) è del tema. Si applica prima di alto contrasto e scala del testo.
    pub fn with_accent(mut self, tint: Hsla) -> Theme {
        self.light = accented(self.light, tint);
        self.dark = accented(self.dark, tint);
        self
    }
}

/// Un tema senza decine di colori scritti a mano: neutri da tinta e croma, accento, e la forma di un tema esistente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeRecipe {
    pub name: &'static str,
    /// Tinta OKLCH dei neutri, in gradi.
    pub neutral_hue: f32,
    /// Croma OKLCH dei neutri sul livello `surface`: 0 = grigi puri, ~0,02 = tinta percepibile (tetto 0,04).
    pub neutral_chroma: f32,
    /// Accento predefinito; l'utente lo cambia con [`Theme::with_accent`].
    pub accent: Hsla,
    /// Da qui forma, spaziatura, movimento, font, scala e controlli, e per ogni aspetto `highlight`, serie, stati,
    /// velo, quantità degli stati, alone e banda (corretti per contrasto dove serve).
    pub form: Theme,
}

impl ThemeRecipe {
    /// Il tema completo, chiaro e scuro, con testi e stati ≥ 4,5:1 sui livelli.
    pub fn theme(&self) -> Theme {
        Theme { name: self.name, light: self.palette(self.form.light), dark: self.palette(self.form.dark), ..self.form }
    }

    fn palette(&self, base: Palette) -> Palette {
        let chroma = self.neutral_chroma.clamp(0., 0.04);
        // (luminosità, croma relativa) di desk, bg, surface, raised, float, hover, press, fg, fg2, fg3, gradiente
        // alto e basso: le luminosità del preset `respiro`.
        let steps: [(f32, f32); 12] = if base.dark {
            [(0.154, 0.5), (0.187, 0.6), (0.231, 1.), (0.273, 1.2), (0.310, 1.4), (0.337, 1.6), (0.372, 1.8), (0.959, 0.5), (0.787, 0.8), (0.667, 1.2), (0.270, 1.3), (0.227, 1.)]
        } else {
            [(0.879, 1.), (0.953, 0.7), (1., 0.), (0.924, 1.), (1., 0.), (0.897, 1.1), (0.863, 1.3), (0.215, 0.5), (0.408, 0.8), (0.507, 1.), (1., 0.), (0.977, 0.5)]
        };
        let [desk, bg, surface, raised, float, hover, press, fg, fg2, fg3, top, bottom] =
            steps.map(|(l, k)| Oklch { l, c: chroma * k, h: self.neutral_hue }.color());
        let (line, line_strong) = Palette::lines_of(fg);
        let gradient = base.has_surface_gradient();
        let neutral = Palette {
            desk,
            bg,
            surface,
            raised,
            float,
            hover,
            press,
            line,
            line_strong,
            fg,
            fg2,
            fg3,
            gradient_top: if gradient { top } else { surface },
            gradient_bottom: if gradient { bottom } else { surface },
            profile: RenderProfile::Full,
            ..base
        };
        corrected(accented(neutral, self.accent))
    }
}
