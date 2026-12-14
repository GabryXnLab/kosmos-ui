//! Aspetto condiviso di un evento nelle tre viste: solo token, la tinta è `Palette::series`.

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::types::EventKind;
use crate::{Palette, mix};

pub(super) struct Look {
    pub bg: Option<Hsla>,
    pub border: Option<Hsla>,
    pub dashed: bool,
    /// Tacca a sinistra nel colore della tinta.
    pub bar: bool,
    /// Anello esterno (scadenze).
    pub ring: Option<Hsla>,
    pub fg: Hsla,
    pub fg2: Hsla,
    pub tint: Hsla,
}

pub(super) fn look(kind: EventKind, tint: usize, p: &Palette) -> Look {
    look_with(kind, p.series(tint), p)
}

/// Come `look`, con la tinta già scelta (la legenda usa un grigio neutro).
pub(super) fn look_with(kind: EventKind, c: Hsla, p: &Palette) -> Look {
    match kind {
        EventKind::Block => Look { bg: Some(mix(p.surface, c, 0.2)), border: None, dashed: false, bar: true, ring: None, fg: p.fg, fg2: p.fg2, tint: c },
        EventKind::Outline => Look { bg: None, border: Some(mix(p.surface, c, 0.75)), dashed: true, bar: false, ring: None, fg: p.fg, fg2: p.fg2, tint: c },
        EventKind::Emphasis => Look { bg: Some(c), border: None, dashed: false, bar: false, ring: Some(p.highlight), fg: p.on_accent, fg2: p.on_accent, tint: c },
    }
}

/// Applica fondo, bordo e anello di `look` a un contenitore già dimensionato; `bar` è lo spessore della barra laterale (`Shape::bar`).
pub(super) fn paint<T: Styled>(d: T, l: &Look, radius: Pixels, bar: Pixels) -> T {
    let mut d = d.rounded(radius).overflow_hidden();
    if let Some(bg) = l.bg {
        d = d.bg(bg);
    }
    if let Some(b) = l.border {
        d = d.border_1().border_color(b);
        if l.dashed {
            d = d.border_dashed();
        }
    }
    if let Some(r) = l.ring {
        d = d.border_2().border_color(r);
    }
    if l.bar {
        d = d.border_l(bar).border_color(l.tint);
    }
    d
}

/// `look` smorzato (giorno fuori mese, evento passato): ogni colore si avvicina al fondo `on`, opaco, senza opacità
/// sull'elemento.
pub(super) fn faded(l: Look, p: &Palette, on: Hsla) -> Look {
    let f = |c: Hsla| p.disabled_of(c, on);
    Look { bg: l.bg.map(f), border: l.border.map(f), fg: f(l.fg), fg2: f(l.fg2), tint: f(l.tint), ring: l.ring.map(f), ..l }
}
