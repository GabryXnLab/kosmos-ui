//! Variante ad alto contrasto di un preset (P-10): testo ≥ 7 sui livelli, bordi ≥ 3, colori di stato e riempimenti dei
//! controlli leggibili, senza gradienti né aloni. Non è un preset a parte: si deriva da qualunque `Theme`, quindi le
//! app con un tema loro la ottengono gratis.

use gpui_kit::{Hsla, px};

use crate::theme::Theme;
use crate::tokens::{Palette, StateScale, contrast, ensure, hex, hexa, mix};

/// `c` spostato verso `target` il minimo che serve a passare `ok`.
fn toward(c: Hsla, target: Hsla, ok: impl Fn(Hsla) -> bool) -> Hsla {
    ensure(20, |t| mix(c, target, t), ok)
}

/// [`toward`] fino a `min` di contrasto su tutti i fondi (opachi).
fn reach(c: Hsla, target: Hsla, on: &[Hsla], min: f32) -> Hsla {
    toward(c, target, |m| on.iter().all(|bg| contrast(m, *bg) >= min))
}

fn palette(p: Palette) -> Palette {
    let (white, black) = (hex(0xFFFFFF), hex(0x000000));
    let (target, opposite) = if p.dark { (white, black) } else { (black, white) };
    let levels = [p.bg, p.surface, p.raised, p.float];
    let text = |c: Hsla| reach(c, target, &levels, 7.);
    let line = reach(p.bg, target, &levels, 3.);
    // Il riempimento si spinge fino a reggere 7:1 il testo di colore opposto (e quindi anche 3:1 sui livelli); il primario
    // anche 4,5 in hover (velo `state.hover` verso `surface`): a 7,01 un primario viola scendeva a 4,49.
    let hover = p.state.hover.max(0.2);
    let primary = toward(p.primary, target, |m| contrast(m, opposite) >= 7. && contrast(opposite, mix(m, p.surface, hover)) >= 4.5);
    let accent = reach(p.accent, target, &[opposite], 7.);
    Palette {
        fg: target,
        fg2: text(p.fg2),
        fg3: text(p.fg3),
        line,
        line_strong: reach(p.bg, target, &levels, 4.5),
        primary,
        on_primary: opposite,
        accent,
        on_accent: opposite,
        highlight: text(p.highlight),
        ok: text(p.ok),
        warn: text(p.warn),
        err: text(p.err),
        info: text(p.info),
        gradient_bottom: p.gradient_top,
        top_highlight: hexa(0x00000000),
        glow: 0.,
        aura: 0.,
        state: StateScale { hover, press: p.state.press.max(0.3), ..p.state },
        ..p
    }
}

impl Theme {
    /// La variante ad alto contrasto di questo tema: stessa forma, spaziatura e movimento, colori più netti e anello di
    /// focus più spesso.
    pub fn high_contrast(mut self) -> Theme {
        self.light = palette(self.light);
        self.dark = palette(self.dark);
        self.controls.focus_ring_w = self.controls.focus_ring_w.max(px(3.));
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::tokens::{contrast, hex};

    /// Un primario che arriva a 7:1 di misura (viola 6247E0 nel chiaro) regge ancora 4,5 in hover.
    #[test]
    fn primary_hover_keeps_aa() {
        let mut t = crate::presets::athena();
        t.light.primary = hex(0x6247E0);
        let p = t.high_contrast().light;
        let r = contrast(p.on_primary, p.hover_of(p.primary, p.surface));
        assert!(r >= 4.5, "primario in hover: {r:.2}");
    }
}
