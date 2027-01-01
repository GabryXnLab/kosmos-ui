use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::TypeStyled;
use super::interact::Control;
use super::{IconSource, OnClick, Spinner, icon, mix, tooltip};
use crate::{DangerStyle, HoverStyle, Kosmos, TypeRole};
use crate::inspect::Role;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Una sola per vista.
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<IconSource>,
    disabled: bool,
    loading: bool,
    reason: Option<SharedString>,
    shortcut: Option<SharedString>,
    badge: Option<SharedString>,
    wrap: bool,
    role: Option<TypeRole>,
    flush: bool,
    on_click: Option<OnClick>,
    style: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            icon: None,
            disabled: false,
            loading: false,
            reason: None,
            shortcut: None,
            badge: None,
            wrap: false,
            role: None,
            flush: false,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.variant = v;
        self
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    pub fn ghost(self) -> Self {
        self.variant(ButtonVariant::Ghost)
    }

    pub fn danger(self) -> Self {
        self.variant(ButtonVariant::Danger)
    }

    pub fn size(mut self, s: ButtonSize) -> Self {
        self.size = s;
        self
    }

    pub fn icon(mut self, name: impl Into<IconSource>) -> Self {
        self.icon = Some(name.into());
        self
    }

    pub fn disabled(mut self, d: bool) -> Self {
        self.disabled = d;
        self
    }

    /// Operazione in corso: uno `Spinner` al posto dell'icona (o, senza icona, a sinistra dell'etichetta, che resta
    /// leggibile ma attenuata), nessun clic, mano e hover spenti; la larghezza è quella di prima. Il bottone resta a
    /// fuoco e l'ispettore lo segna `busy`.
    pub fn loading(mut self, l: bool) -> Self {
        self.loading = l;
        self
    }

    /// Azione negata ma visibile: bottone spento che dice perché in un suggerimento.
    pub fn disabled_reason(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled = true;
        self.reason = Some(reason.into());
        self
    }

    /// Scorciatoia mostrata a destra dell'etichetta («Ctrl ↵»), in un riquadro mono; il tasto vero lo gestisce chi la dichiara.
    pub fn shortcut(mut self, text: impl Into<SharedString>) -> Self {
        self.shortcut = Some(text.into());
        self
    }

    /// Badge numerico (o breve testo) in un riquadro pieno dopo l'etichetta, mono: «Applica piano [14]».
    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.badge = Some(text.into());
        self
    }

    /// Etichetta lunga: il testo va a capo e il bottone cresce in altezza (`min_h`), a tutta larghezza, testo a sinistra.
    pub fn wrap(mut self, w: bool) -> Self {
        self.wrap = w;
        self
    }

    /// Corpo dell'etichetta diverso da quello della taglia: una riga da leggere e non solo da premere.
    pub fn role_size(mut self, r: TypeRole) -> Self {
        self.role = Some(r);
        self
    }

    /// Etichetta a filo, senza margine ai lati: un ghost in colonna con altri testi si allinea a loro.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Margini e posizione nel layout (`.mt_2()`, `.ml_auto()`) senza avvolgere il bottone in un `div`.
impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Un bottone spento non primario (ghost, secondario, danger a contorno) ha il testo `fg3`: con la sola opacità lo stato
/// spento di un ghost (testo `fg2`, nessun fondo) non si distingueva dall'acceso. Il primario resta pieno e più tenue.
fn spent_fg(variant: ButtonVariant, fg: Hsla, fg3: Hsla, active: bool) -> Hsla {
    if active || variant == ButtonVariant::Primary { fg } else { fg3 }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s, sp, c) = (*k.palette(), k.theme.shape, k.theme.space, k.theme.controls);
        let filled_danger = c.danger == DangerStyle::Filled;
        let (bg, fg, hover_bg, border) = match self.variant {
            ButtonVariant::Primary => (p.primary, p.on_primary, p.hover_of(p.primary, p.surface), transparent_black()),
            ButtonVariant::Secondary => (p.raised, p.fg, p.hover_of(p.raised, p.fg), c.edge.color(&p)),
            ButtonVariant::Ghost => (transparent_black(), p.fg2, p.hover_of(transparent_black(), p.fg), transparent_black()),
            ButtonVariant::Danger if filled_danger => (p.err, p.on_primary, p.hover_of(p.err, p.surface), transparent_black()),
            ButtonVariant::Danger => (transparent_black(), p.err, p.soft_of(p.err, p.surface), mix(p.surface, p.err, 0.35)),
        };
        let (h, text) = match self.size {
            ButtonSize::Sm => (s.control_h_sm, k.theme.type_scale.small),
            ButtonSize::Md => (s.control_h, k.theme.type_scale.body),
            ButtonSize::Lg => (s.control_h_lg, k.theme.type_scale.body),
        };
        let text = self.role.map_or(text, |r| k.theme.type_scale.style(r));
        let pad_x = if self.flush { Pixels::ZERO } else { h * c.button_pad_x };
        let pressed_bg = match self.variant {
            ButtonVariant::Primary => p.press_of(p.primary, p.surface),
            ButtonVariant::Danger if filled_danger => p.press_of(p.err, p.surface),
            ButtonVariant::Danger => p.press_of(p.soft_of(p.err, p.surface), p.err),
            ButtonVariant::Secondary => p.press_of(p.raised, p.fg),
            ButtonVariant::Ghost => p.press_of(transparent_black(), p.fg),
        };
        let radius = s.control_radius();
        let (wrap, loading, label, icon_name, shortcut, badge, own) = (self.wrap, self.loading, self.label.clone(), self.icon, self.shortcut, self.badge, self.style);
        let spin_id = ElementId::NamedChild(self.id.clone().into(), "spin".into());
        // Senza icona lo spinner entra accanto all'etichetta, che resta leggibile (attenuata) in ogni variante; per tenere la
        // larghezza il padding cede metà di spinner e gap per lato. Sm ha uno spinner più piccolo dell'icona.
        let spin_px = if self.size == ButtonSize::Sm { (s.icon * 0.75).round() } else { s.icon };
        let beside = loading && icon_name.is_none();
        let el = Control::new(self.id, self.label, Role::Button).disabled(self.disabled).busy(self.loading).activate(self.on_click).build(radius, window, cx, |lv, d| {
            let active = !lv.disabled;
            let off = |c: Hsla| if active || c == transparent_black() { c } else { p.disabled_of(c, p.surface) };
            let (bg, border) = (off(bg), off(border));
            let fg = if active { fg } else { p.disabled_text(spent_fg(self.variant, fg, p.fg3, false), if bg == transparent_black() { p.surface } else { bg }) };
            let hover_fg = if c.hover == HoverStyle::Lift && bg == transparent_black() && self.variant != ButtonVariant::Danger { p.fg } else { fg };
            let dim = loading_label(&p, fg, bg);
            let mut d = d
                .flex_none()
                .gap(sp.s2)
                .map(|d| if wrap { d.min_h(h).w_full().py(sp.s2).justify_start() } else { d.h(h) })
                .px(if beside && !wrap { (pad_x - (spin_px + sp.s2) / 2.).max(Pixels::ZERO) } else { pad_x })
                .rounded(radius)
                // Bordo sempre (trasparente dove la variante non ne ha): tutte le varianti hanno la stessa altezza e larghezza.
                .border_1()
                .border_color(border)
                .bg(mix(mix(bg, hover_bg, lv.hover), pressed_bg, lv.press))
                .text_color(mix(fg, hover_fg, lv.hover))
                .type_style(text, None)
                .font_weight(c.strong_weight)
                .when(!wrap, |d| d.whitespace_nowrap())
                .when(loading && icon_name.is_some(), |d| d.child(div().flex_none().size(s.icon).flex().items_center().justify_center().child(Spinner::new(spin_id.clone()).size(spin_px).color(fg))))
                .when(beside, |d| d.child(Spinner::new(spin_id).size(spin_px).color(fg)))
                .when_some(icon_name.filter(|_| !loading), |d, name| d.child(icon(name).size(s.icon).color(fg)))
                .map(|d| match (wrap, loading) {
                    (true, _) => d.child(div().flex_1().min_w_0().when(loading, |l| l.text_color(dim)).child(crate::inspect::text(label))),
                    (false, true) => d.child(div().text_color(dim).child(crate::inspect::text(label))),
                    (false, false) => d.child(crate::inspect::text(label)),
                })
                .when_some(badge, |d, t| {
                    d.child(div().flex_none().px(sp.s1_5).rounded(s.r_xs).bg(mix(bg_or(bg, p.surface), fg, 0.22)).text_color(fg).font_family(k.theme.fonts.mono).font_weight(c.strong_weight).type_style(k.theme.type_scale.small, Some(k.theme.type_scale.eyebrow.size)).child(crate::inspect::text(t)))
                })
                .when_some(shortcut, |d, t| {
                    d.child(div().flex_none().px(sp.s1_5).py(sp.s0_5).rounded(s.r_xs).border_1().border_color(mix(p.surface, fg, 0.26)).text_color(mix(fg, p.surface, 0.25)).font_family(k.theme.fonts.mono).type_style(k.theme.type_scale.small, Some(k.theme.type_scale.eyebrow.size)).child(crate::inspect::text(t)))
                });
            d.style().refine(&own);
            d
        });
        match self.reason {
            Some(why) => el.tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(why, None)).into_any_element(),
            None => el.into_any_element(),
        }
    }
}

fn bg_or(bg: Hsla, fallback: Hsla) -> Hsla {
    if bg == transparent_black() { fallback } else { bg }
}

/// Etichetta attenuata di un bottone in attesa: sempre almeno 3:1 sul fondo effettivo (surface se il bottone è trasparente).
fn loading_label(p: &crate::tokens::Palette, fg: Hsla, bg: Hsla) -> Hsla {
    let on = if bg == transparent_black() { p.surface } else { bg };
    let t = p.disabled_text(fg, on);
    // Su un fondo pieno nessun inchiostro di superficie arriva a 3:1: meglio il `fg` del bottone che uno di polarità opposta.
    if crate::tokens::contrast(t, on) >= 3. { t } else { fg }
}

#[cfg(test)]
mod tests {
    use super::{ButtonVariant, loading_label, spent_fg};
    use gpui_kit::Hsla;

    #[test]
    fn spent_non_primary_buttons_use_the_dim_text_colour() {
        let (fg, fg3) = (Hsla { h: 0., s: 0., l: 1., a: 1. }, Hsla { h: 0., s: 0., l: 0.5, a: 1. });
        for v in [ButtonVariant::Ghost, ButtonVariant::Secondary, ButtonVariant::Danger] {
            assert_eq!(spent_fg(v, fg, fg3, false), fg3, "{v:?}");
            assert_eq!(spent_fg(v, fg, fg3, true), fg, "{v:?}");
        }
        assert_eq!(spent_fg(ButtonVariant::Primary, fg, fg3, false), fg);
    }

    #[test]
    fn loading_label_keeps_contrast_in_every_preset() {
        for t in [crate::presets::athena(), crate::presets::riftgate_mono()] {
            for p in [&t.light, &t.dark] {
                for fg in [p.err, p.fg, p.fg3, p.primary] {
                    let dim = loading_label(p, fg, gpui_kit::transparent_black());
                    assert!(crate::tokens::contrast(dim, p.surface) >= 3., "{fg:?}");
                }
            }
        }
    }

    #[test]
    fn loading_label_on_a_filled_button_is_readable_or_keeps_the_button_ink() {
        for t in [crate::presets::athena(), crate::presets::riftgate_mono()] {
            for p in [&t.light, &t.dark] {
                for bg in [p.primary, p.err] {
                    let l = loading_label(p, p.on_primary, bg);
                    assert!(l == p.on_primary || crate::tokens::contrast(l, bg) >= 3., "{bg:?}");
                }
            }
        }
    }
}
