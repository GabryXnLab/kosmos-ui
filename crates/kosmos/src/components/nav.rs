use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::{Control, FocusGroup};
use super::{IconSource, OnClick, icon, mix, tooltip};
use crate::inspect::Role;
use crate::{Elevation, Kosmos};

/// Voce della rail: attiva = `surface` con icona in accento; badge opzionale a destra.
#[derive(IntoElement)]
pub struct NavItem {
    id: ElementId,
    name: IconSource,
    label: SharedString,
    active: bool,
    badge: Option<SharedString>,
    compact: bool,
    on_click: Option<OnClick>,
}

impl NavItem {
    pub fn new(id: impl Into<ElementId>, name: impl Into<IconSource>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), name: name.into(), label: label.into(), active: false, badge: None, compact: false, on_click: None }
    }

    /// Modo a sole icone (per la `Rail` compatta): icona centrata, etichetta (con il badge) come tooltip, badge come puntino.
    pub fn compact(mut self, c: bool) -> Self {
        self.compact = c;
        self
    }

    pub fn active(mut self, a: bool) -> Self {
        self.active = a;
        self
    }

    pub fn badge(mut self, b: impl Into<SharedString>) -> Self {
        self.badge = Some(b.into());
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for NavItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let on = self.active;
        let compact = self.compact;
        let tip = match (&self.badge, compact) {
            (Some(b), true) => SharedString::from(format!("{} · {b}", self.label)),
            _ => self.label.clone(),
        };
        let (name, label, badge) = (self.name, self.label.clone(), self.badge);
        Control::new(self.id, self.label, Role::Button).roving().selected(on).activate(self.on_click).build(s.control_h, window, cx, move |lv, d| {
        let level = if on { 0. } else { lv.hover };
        let off = |c: Hsla| if lv.disabled { p.disabled_of(c, p.surface) } else { c };
        d
            .relative()
            .flex()
            .items_center()
            .when(compact, |d| d.justify_center())
            .gap(sp.s3)
            .h(s.control_h)
            // A sole icone la voce è un cerchio `control_h`: l'alone resta tondo e dentro la rail.
            .when(compact, |d| d.w(s.control_h).rounded_full())
            .when(!compact, |d| d.w_full().px(sp.s3).rounded(s.r_md))
            .type_style(k.theme.type_scale.body, None)
            .font_weight(FontWeight::MEDIUM)
            .when(on, |d| {
                d.bg(p.surface)
                    .text_color(off(p.fg))
                    .shadow(p.shadow(Elevation::Card, s.card_shadow))
                    .when(!s.card_shadow, |d| d.border_1().border_color(p.line))
            })
            .when(!on, |d| d.bg(mix(transparent_black(), p.hover, level)).text_color(off(mix(p.fg2, p.fg, level))))
            .when(compact, |d| d.tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(tip, None)))
            .child(icon(name).size(s.icon).color(off(if on { p.accent } else { p.fg3 })))
            .when(!compact, |d| d.child(div().flex_1().child(label)))
            .when(compact && badge.is_some(), |d| {
                d.child(div().absolute().top(sp.s1).right(sp.s1_5).size(sp.s2).rounded_full().bg(p.warn))
            })
            .when_some(badge.filter(|_| !compact), |d, b| {
                d.child(
                    div()
                        .px(sp.s2)
                        .rounded(s.control_radius())
                        .bg(p.soft(p.accent))
                        .text_color(p.accent)
                        .type_style(k.theme.type_scale.small, None)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(b),
                )
            })
        })
    }
}

/// Colonna laterale di larghezza `shape.rail_w` (`shape.rail_w_compact` col modo [`Rail::compact`]) che contiene le `NavItem`.
#[derive(IntoElement)]
pub struct Rail {
    children: Vec<AnyElement>,
    compact: bool,
}

impl Rail {
    pub fn new() -> Self {
        Self { children: Vec::new(), compact: false }
    }

    /// Modo a sole icone: larghezza `Shape::rail_w_compact`; le `NavItem` vanno costruite con `.compact(true)` e i figli
    /// restano centrati (le intestazioni testuali vanno omesse dall'app, un separatore è una linea).
    pub fn compact(mut self, c: bool) -> Self {
        self.compact = c;
        self
    }
}

impl Default for Rail {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Rail {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Rail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        FocusGroup::new("kosmos-rail").vertical().flex().flex_col().flex_none().gap((k.theme.shape.stroke + k.theme.controls.focus_ring_w) * 2.).w(s.rail_width(self.compact)).h_full().p(sp.s3).bg(p.bg).when(self.compact, |d| d.items_center()).children(self.children)
    }
}

/// Elemento del [`Dock`]: icona sopra, etichetta sotto.
pub struct DockItem {
    pub id: ElementId,
    pub icon: IconSource,
    pub label: SharedString,
    pub active: bool,
    pub on_click: Option<OnClick>,
    pub anchor: Option<SharedString>,
}

impl DockItem {
    pub fn new(id: impl Into<ElementId>, icon: impl Into<IconSource>, label: impl Into<SharedString>, active: bool) -> Self {
        Self { id: id.into(), icon: icon.into(), label: label.into(), active, on_click: None, anchor: None }
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    /// Registra la voce come bersaglio `key` di un [`crate::Tour`].
    pub fn anchor(mut self, key: impl Into<SharedString>) -> Self {
        self.anchor = Some(key.into());
        self
    }
}

/// Barra galleggiante (a pillola se il tema lo vuole) per gli schermi stretti; il posizionamento è di chi la usa.
#[derive(IntoElement)]
pub struct Dock {
    items: Vec<DockItem>,
}

impl Dock {
    pub fn new(items: Vec<DockItem>) -> Self {
        Self { items }
    }
}

impl RenderOnce for Dock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let r = s.control_radius();
        let inner = s.r_md;
        let mut group = FocusGroup::new("kosmos-dock");
        let items: Vec<_> = group.within(window, cx, |window, cx| self.items.into_iter().map(|it| {
                let on = it.active;
                let (icon_name, label) = (it.icon, it.label);
                Control::new(it.id, label.clone(), Role::Button).roving().selected(on).activate(it.on_click).build(inner, window, cx, move |lv, d| {
                d
                    .relative()
                    .children(it.anchor.map(crate::modules::tour_anchor_probe))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(sp.s0_5)
                    .px(sp.s3)
                    .py(sp.s1_5)
                    .rounded(inner)
                    .type_scaled(k.theme.type_scale.small, 0.9)
                    .font_weight(FontWeight::MEDIUM)
                    .when(on, |d| d.bg(p.soft(p.accent)).text_color(p.accent))
                    .when(!on, |d| d.bg(mix(transparent_black(), p.hover, lv.hover)).text_color(mix(p.fg3, p.fg, lv.hover)))
                    .child(icon(icon_name).size(s.icon).color(if on { p.accent } else { p.fg3 }))
                    .child(label)
                })
            }).collect());
        group
            .flex()
            .flex_none()
            .gap((k.theme.shape.stroke + k.theme.controls.focus_ring_w) * 2.)
            .p(sp.s1_5)
            .rounded(r)
            .bg(p.float)
            .border_1()
            .border_color(p.line)
            .shadow(p.shadow(Elevation::Float, true))
            .children(items)
    }
}
