use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::interact::{Control, FocusGroup};
use super::{IconSource, OnClick, icon, mix, tooltip};
use crate::inspect::Role;
use crate::{Elevation, Kosmos, Scroll, Spacing, TypeStyle};

/// Voce della rail: attiva = `surface` con icona in accento; badge opzionale a destra. L'etichetta sta su una riga e
/// si tronca con «…» (icona e badge restano dove sono); il tooltip con l'etichetta intera compare solo se troncata.
/// Troncatura stimata, non misurata sul layout: la larghezza utile è quella di `Shape::rail_w` meno i padding della
/// [`Rail`] (anche quello della sua zona che scorre), il rientro della voce, icona, distanza e badge; l'etichetta è
/// misurata col text system (corpo `body`, peso MEDIUM). Fuori da una `Rail` della larghezza del tema la stima può
/// sbagliare di poco: in dubbio (stima entro il margine) il tooltip c'è.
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
        let truncated = !compact && {
            let body = k.theme.type_scale.body;
            let measure = |text: &SharedString, st: TypeStyle, weight: FontWeight, w: &mut Window| {
                let mut f = font(k.theme.fonts.ui);
                f.weight = weight;
                // `shape_line` non accetta a capo.
                let text = if text.contains('\n') { text.replace('\n', " ").into() } else { text.clone() };
                let run = TextRun { len: text.len(), font: f, color: p.fg, background_color: None, underline: None, strikethrough: None };
                w.text_system().shape_line(text, st.size, &[run], None).width
            };
            let badge_w = self.badge.as_ref().map_or(Pixels::ZERO, |b| sp.s3 + sp.s2 * 2. + measure(b, k.theme.type_scale.small, FontWeight::SEMIBOLD, window));
            let avail = s.rail_width(false) - (sp.s3 * 2. + sp.s1 * 2.) - sp.s3 * 2. - s.icon - sp.s3 - badge_w;
            measure(&self.label, body, FontWeight::MEDIUM, window) > avail
        };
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
            .when(compact || truncated, |d| d.tooltip_show_delay(k.theme.motion.hover_open).tooltip(tooltip(tip, None)))
            .child(div().flex_none().child(icon(name).size(s.icon).color(off(if on { p.accent } else { p.fg3 }))))
            .when(!compact, |d| d.child(div().flex_1().min_w_0().truncate().child(crate::inspect::text(label))))
            .when(compact && badge.is_some(), |d| {
                d.child(div().absolute().top(sp.s1).right(sp.s1_5).size(sp.s2).rounded_full().bg(p.warn))
            })
            .when_some(badge.filter(|_| !compact), |d, b| {
                d.child(
                    div()
                        .flex_none()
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
    footer: Option<AnyElement>,
}

impl Rail {
    pub fn new() -> Self {
        Self { children: Vec::new(), compact: false, footer: None }
    }

    /// Piede fisso in fondo (un solo elemento: più cose, mettile in uno `Stack`; una seconda chiamata sostituisce la prima).
    /// Con il piede i figli stanno in una zona che scorre in verticale e cresce fino al piede, così la colonna non
    /// esce mai dall'altezza data; la zona ha un piccolo rientro (`Space::s1`) perché l'anello di fuoco delle voci non
    /// sia ritagliato, e il piede lo ripete per restare in colonna con le voci. Il focus con le frecce attraversa zona e piede. Senza piede la `Rail` è invariata.
    pub fn footer(mut self, f: impl IntoElement) -> Self {
        self.footer = Some(f.into_any_element());
        self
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
        let gap = (k.theme.shape.stroke + k.theme.controls.focus_ring_w) * 2.;
        let compact = self.compact;
        let group = FocusGroup::new("kosmos-rail").vertical().flex().flex_col().flex_none().gap(gap).w(s.rail_width(compact)).h_full().p(sp.s3).bg(p.bg).when(compact, |d| d.items_center());
        match self.footer {
            None => group.children(self.children).into_any_element(),
            Some(footer) => {
                let list = div().flex().flex_col().w_full().gap(gap).when(compact, |d| d.items_center()).children(self.children);
                let zone = Scroll::new("kosmos-rail-scroll").grow().no_min_h().pad_x(Spacing::S1).pad_y(Spacing::S1).child(list);
                group.child(zone).child(div().flex_none().px(sp.s1).child(footer)).into_any_element()
            }
        }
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
                    .child(crate::inspect::text(label))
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
