use gpui_kit::prelude::*;
use gpui_kit::*;

use super::interact::Control;
use super::{OnClick, mix};
use crate::{Elevation, Kosmos, Level, Palette, RadiusStep, Shape};
use crate::inspect::{Inspect, Probe, Role};

/// Luce d'angolo di una card: banda superiore sfumata dal colore verso il trasparente (`Palette::aura`; i temi
/// senza decorazioni, come Mono, non la disegnano). Per hero e card in evidenza (es. il progetto, la categoria), non per card qualunque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardAura {
    /// Colore d'accento, banda alta 120 px (hero).
    Accent,
    /// Colore `series(i)`, banda alta 88 px (card di una categoria, di un progetto).
    Series(usize),
}

impl CardAura {
    fn color(self, p: &Palette) -> Hsla {
        match self {
            CardAura::Accent => p.accent,
            CardAura::Series(i) => p.series(i),
        }
    }

    fn height(self) -> Pixels {
        px(match self {
            CardAura::Accent => 120.,
            CardAura::Series(_) => 88.,
        })
    }
}

/// Superficie `surface` con raggio `r_xl`; l'ombra segue `Elevation` e il tema (`card_shadow`).
#[derive(IntoElement)]
pub struct Card {
    elevation: Elevation,
    radius: Option<RadiusStep>,
    level: Level,
    padding: Option<Pixels>,
    fill: bool,
    dashed: bool,
    aura: Option<CardAura>,
    swap: Option<(AnyElement, AnyElement)>,
    id: Option<ElementId>,
    on_click: Option<OnClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new() -> Self {
        Self { elevation: Elevation::Card, radius: None, level: Level::Surface, padding: None, fill: false, dashed: false, aura: None, swap: None, id: None, on_click: None, style: StyleRefinement::default(), children: Vec::new() }
    }

    pub fn elevation(mut self, e: Elevation) -> Self {
        self.elevation = e;
        self
    }

    /// Livello della superficie: `Level::Raised` per una card dentro un'altra card (altrimenti, in chiaro, bianco su bianco).
    /// Raggio della scala del tema al posto di `r_xl`; la riga di luce, il velo di hover e l'aura lo seguono. Con `Elevation::Flat` manca anche la riga di luce.
    pub fn radius(mut self, r: RadiusStep) -> Self {
        self.radius = Some(r);
        self
    }

    pub fn level(mut self, l: Level) -> Self {
        self.level = l;
        self
    }

    pub fn padding(mut self, p: Pixels) -> Self {
        self.padding = Some(p);
        self
    }

    /// Banda «Corner Aura» in alto (hero, card di una categoria).
    pub fn aura(mut self, a: CardAura) -> Self {
        self.aura = Some(a);
        self
    }

    /// Segnaposto «aggiungi»: bordo tratteggiato, fondo trasparente e niente ombra né aura. Con `.on_click` resta cliccabile.
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    /// Piede a due stati con l'altezza di `rest`: a riposo si vede `rest` (es. i chip), con il mouse sopra la card compare
    /// `hover` (es. le azioni) al suo posto, senza cambiare l'altezza. Richiede `.id(..)` (nome del gruppo di hover).
    pub fn footer_swap(mut self, rest: impl IntoElement, hover: impl IntoElement) -> Self {
        self.swap = Some((rest.into_any_element(), hover.into_any_element()));
        self
    }

    /// Occupa lo spazio libero della riga (`flex_1`).
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }
}

impl Card {
    /// Dà alla card uno stato proprio; richiesto da `on_click`.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Card cliccabile; senza `.id(..)` il clic non è collegato.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Margini e dimensioni di layout (`.mt_2()`, `.w_full()`, `.flex_1()`) senza avvolgere la card in un `div`.
impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let rad = self.radius.map_or(s.r_xl, |r| r.px(&s));
        let aura = self.aura.filter(|_| p.aura > 0. && !self.dashed);
        let mut kids: Vec<AnyElement> = Vec::new();
        if !self.dashed && self.elevation != Elevation::Flat && p.top_highlight.a > 0. {
            kids.push(div().absolute().top_0().left(rad).right(rad).h(s.hairline).bg(p.top_highlight).into_any_element());
        }
        if let Some(a) = aura {
            let c = a.color(&p);
            // Altezza al più quella della card e angoli tutti arrotondati: il clip di GPUI è rettangolare, e una banda
            // più alta di una card bassa uscirebbe dagli angoli inferiori.
            kids.push(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(a.height())
                    .max_h_full()
                    .rounded(Shape::inner(rad, s.hairline))
                    .bg(linear_gradient(180., linear_color_stop(c.opacity(p.aura), 0.), linear_color_stop(c.opacity(0.), 1.)))
                    .into_any_element(),
            );
        }
        let n_head = kids.len();
        kids.extend(self.children);
        let group = match (self.id.as_ref(), self.swap) {
            (Some(id), Some((rest, over))) => {
                let group = SharedString::from(format!("card-swap-{id}"));
                let (g1, g2) = (group.clone(), group.clone());
                let no_hover = super::hover_off(window);
                kids.push(
                    div()
                        .relative()
                        .child(div().group_hover(g1, |d| if !no_hover { d.invisible() } else { d }).child(rest))
                        .child(div().absolute().top_0().left_0().right_0().bottom_0().invisible().group_hover(g2, |d| if !no_hover { d.visible() } else { d }).child(over))
                        .into_any_element(),
                );
                Some(group)
            }
            _ => None,
        };
        let mut look = Look { lift: 0., dashed: self.dashed, level: self.level, padding: self.padding, elevation: self.elevation, fill: self.fill, overflow: aura.is_some(), group, rad };
        let own = self.style;
        // Card cliccabile (con id): nucleo dell'interazione; velo `hover` che sale in `Motion::fast` (nessun bordo o ombra nuovi).
        match (self.id, self.on_click) {
            (Some(id), Some(f)) => {
                let label = SharedString::from(id.to_string());
                Control::new(id, label, Role::Card)
                    .activate(Some(f))
                    .build(rad, window, cx, move |lv, d| {
                        let tail = kids.split_off(n_head);
                        // Alzata: l'ombra sale con il velo di hover, nello stesso `fast`.
                        look.lift = lv.hover;
                        let veil = div().absolute().top_0().left_0().right_0().bottom_0().rounded(rad).bg(mix(gpui_kit::transparent_black(), p.hover, lv.hover));
                        let mut kids = kids;
                        kids.push(veil.into_any_element());
                        kids.extend(tail);
                        let mut d = card_frame(d, &k, &look).items_stretch().justify_start().children(kids);
                        if lv.disabled {
                            let on = p.bg;
                            d = d.bg(p.disabled_of(look.level.color(&p), on)).border_color(p.disabled_of(p.line, on)).text_color(p.disabled_text(p.fg, on));
                        }
                        d.style().refine(&own);
                        d
                    })
                    .into_any_element()
            }
            (id, _) => {
                let mut el = card_frame(div(), &k, &look).probe(|| Probe::new(Role::Card).id(id.as_ref())).children(kids);
                el.style().refine(&own);
                el.into_any_element()
            }
        }
    }
}

struct Look {
    lift: f32,
    dashed: bool,
    level: Level,
    padding: Option<Pixels>,
    elevation: Elevation,
    fill: bool,
    overflow: bool,
    group: Option<SharedString>,
    rad: Pixels,
}

fn card_frame<E: Styled + InteractiveElement + FluentBuilder>(d: E, k: &Kosmos, l: &Look) -> E {
    let (p, s) = (k.palette(), k.theme.shape);
    d.flex()
        .flex_col()
        .min_w_0()
        .rounded(l.rad)
        .when(!l.dashed && p.has_surface_gradient() && l.level == Level::Surface, |d| d.bg(linear_gradient(180., linear_color_stop(p.gradient_top, 0.), linear_color_stop(p.gradient_bottom, 1.))))
        .when(!l.dashed && (!p.has_surface_gradient() || l.level != Level::Surface), |d| d.bg(l.level.color(p)))
        .p(l.padding.unwrap_or(k.theme.controls.card_pad))
        .when(!l.dashed, |d| d.shadow(p.shadow_lift(l.elevation, s.card_shadow, l.lift)))
        // Il bordo c'è sempre (in chiaro l'ombra sola non separa due superfici bianche); il riflesso in alto è una riga dentro.
        .border_1()
        .border_color(if l.dashed { p.line_strong } else { p.line })
        .when(l.dashed, |d| d.border_dashed())
        .relative()
        .when(l.fill, |d| d.flex_1())
        .when(l.overflow, |d| d.overflow_hidden())
        .when_some(l.group.clone(), |d, g| d.group(g))
}
