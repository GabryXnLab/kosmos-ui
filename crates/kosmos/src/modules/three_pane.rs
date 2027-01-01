use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use std::rc::Rc;

use super::measure::container_width;
use super::three_pane_drawer as drawer;
use super::three_pane_resize::{CENTER_MIN, OnResizeEnd, ResizeState, Side, SideSize, fit_sides, handle, measure};
use crate::{Card, IconButton, IconName, Kosmos};

/// Larghezza di un pannello laterale aperto a sinistra (fonti) e a destra (uscite), e di quello ridotto a striscia.
pub const LEFT_W: f32 = 288.;
pub const RIGHT_W: f32 = 312.;
pub const COLLAPSED_W: f32 = 56.;

/// Larghezza di un pannello laterale: `open` se aperto, la striscia di `COLLAPSED_W` se compresso.
pub fn pane_width(collapsed: bool, open: Pixels) -> Pixels {
    if collapsed { px(COLLAPSED_W) } else { open }
}

/// Lato del pannello: dice quale icona di pannello mostrare nel bottone che comprime/espande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneEdge {
    Left,
    Right,
}

impl PaneEdge {
    fn toggle_icon(self, collapsed: bool) -> IconName {
        match (self, collapsed) {
            (PaneEdge::Left, false) => IconName::PanelLeftClose,
            (PaneEdge::Left, true) => IconName::PanelLeftOpen,
            (PaneEdge::Right, false) => IconName::PanelRightClose,
            (PaneEdge::Right, true) => IconName::PanelRightOpen,
        }
    }
}

type OnToggle = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Un pannello laterale comprimibile. Lo stato (`collapsed`) lo possiede la vista: `on_toggle` lo inverte.
/// Aperto mostra intestazione (titolo, azioni, bottone di compressione) e `body`; compresso mostra la striscia
/// con il bottone di espansione e le voci `mini` (icone, tessere) una sotto l'altra.
pub struct SidePane {
    id: SharedString,
    edge: PaneEdge,
    title: SharedString,
    collapsed: bool,
    width: Pixels,
    toggle_tip: Option<SharedString>,
    header: Vec<AnyElement>,
    body: AnyElement,
    mini: Vec<AnyElement>,
    on_toggle: Option<OnToggle>,
    resize: Option<(f32, f32)>,
}

impl SidePane {
    /// Pannello di sinistra, largo `LEFT_W` da aperto.
    pub fn left(id: impl Into<SharedString>, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        Self::new(id, PaneEdge::Left, px(LEFT_W), title, body)
    }

    /// Pannello di destra, largo `RIGHT_W` da aperto.
    pub fn right(id: impl Into<SharedString>, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        Self::new(id, PaneEdge::Right, px(RIGHT_W), title, body)
    }

    fn new(id: impl Into<SharedString>, edge: PaneEdge, width: Pixels, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        Self { id: id.into(), edge, title: title.into(), collapsed: false, width, toggle_tip: None, header: Vec::new(), body: body.into_any_element(), mini: Vec::new(), on_toggle: None, resize: None }
    }

    pub fn collapsed(mut self, c: bool) -> Self {
        self.collapsed = c;
        self
    }

    /// Larghezza da aperto, al posto del default.
    pub fn width(mut self, w: Pixels) -> Self {
        self.width = w;
        self
    }

    /// Rende il pannello ridimensionabile con la maniglia (serve l'`id` del `ThreePane`): larghezza da aperto fra
    /// `min` e `max` px. Un pannello compresso resta alla striscia.
    pub fn resizable(mut self, min: f32, max: f32) -> Self {
        self.resize = Some((min, max));
        self
    }

    /// Suggerimento del bottone di compressione (testo dell'app).
    pub fn toggle_tooltip(mut self, t: impl Into<SharedString>) -> Self {
        self.toggle_tip = Some(t.into());
        self
    }

    /// Azione nell'intestazione, prima del bottone di compressione.
    pub fn header_action(mut self, a: impl IntoElement) -> Self {
        self.header.push(a.into_any_element());
        self
    }

    /// Voce della striscia compressa (di norma un `IconButton` o un `IconTile`).
    pub fn mini(mut self, m: impl IntoElement) -> Self {
        self.mini.push(m.into_any_element());
        self
    }

    /// Un separatore sottile fra gruppi di voci della striscia.
    pub fn mini_separator(mut self) -> Self {
        self.mini.push(MiniSeparator.into_any_element());
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }
}

#[derive(IntoElement)]
struct MiniSeparator;

impl RenderOnce for MiniSeparator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = Kosmos::get(cx);
        div().w(k.theme.space.s6).h(k.theme.shape.hairline).my(k.theme.space.s1).bg(k.palette().line)
    }
}

/// Tre pannelli affiancati: due laterali comprimibili e un centro che prende lo spazio rimasto.
/// I pannelli stanno su `Card` senza margine interno; l'altezza è quella del contenitore.
#[derive(IntoElement)]
pub struct ThreePane {
    id: Option<ElementId>,
    left: Option<SidePane>,
    center: Option<AnyElement>,
    right: Option<SidePane>,
    center_min: f32,
    on_resize_end: Option<OnResizeEnd>,
    compact_below: Option<Pixels>,
    drawer_initially: Option<PaneEdge>,
}

impl ThreePane {
    pub fn new() -> Self {
        Self { id: None, left: None, center: None, right: None, center_min: CENTER_MIN, on_resize_end: None, compact_below: None, drawer_initially: None }
    }

    /// Id stabile: serve alle maniglie dei pannelli `resizable`, che tengono le larghezze trascinate nella finestra.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Soglia di larghezza del contenitore sotto cui i laterali diventano cassetti (default `Shape::compact_below`): restano le
    /// strisce con le voci `mini`, e il bottone di ciascuna apre il cassetto con titolo, azioni e corpo del pannello.
    pub fn compact_below(mut self, w: Pixels) -> Self {
        self.compact_below = Some(w);
        self
    }

    /// Cassetto già aperto la prima volta che il contenitore è compatto (poi decide l'utente): per anteprime e catture.
    pub fn drawer_initially(mut self, edge: PaneEdge) -> Self {
        self.drawer_initially = Some(edge);
        self
    }

    /// Larghezza minima del centro (default `CENTER_MIN`): i laterali non lo schiacciano.
    pub fn center_min(mut self, px: f32) -> Self {
        self.center_min = px;
        self
    }

    /// Al rilascio di una maniglia: larghezze (px) scelte per sinistro e destro (`None` = mai trascinato). Qui l'app le salva
    /// e al prossimo avvio le rida' con `SidePane::width`.
    pub fn on_resize_end(mut self, f: impl Fn(Option<f32>, Option<f32>, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize_end = Some(Rc::new(f));
        self
    }

    pub fn left(mut self, p: SidePane) -> Self {
        self.left = Some(p);
        self
    }

    /// Contenuto del centro: sta sulla stessa superficie dei laterali.
    pub fn center(mut self, c: impl IntoElement) -> Self {
        self.center = Some(c.into_any_element());
        self
    }

    pub fn right(mut self, p: SidePane) -> Self {
        self.right = Some(p);
        self
    }
}

impl Default for ThreePane {
    fn default() -> Self {
        Self::new()
    }
}

/// Il centro: una card senza margine interno che prende lo spazio rimasto.
fn center_card(center: Option<AnyElement>) -> Card {
    Card::new().padding(Pixels::ZERO).flex_1().min_w_0().h_full().overflow_hidden().children(center)
}

/// Spazio fra i pannelli: il `gutter` del tema, almeno 8 px (la maniglia di trascinamento ci sta).
fn min_gutter(cx: &App) -> Pixels {
    let t = Kosmos::get(cx).theme;
    t.shape.gutter.max(t.space.s2)
}

fn render_side(pane: SidePane, width: Pixels, cx: &mut App) -> impl IntoElement {
    let k = *Kosmos::get(cx);
    let sp = k.theme.space;
    let (p, s) = (*k.palette(), k.theme.shape);
    let SidePane { id, edge, title, collapsed, toggle_tip, header, body, mini, on_toggle, .. } = pane;
    let on_toggle = on_toggle.map(std::rc::Rc::new);
    let toggle = {
        let mut b = IconButton::new(SharedString::from(format!("{id}-toggle")), edge.toggle_icon(collapsed), toggle_tip.unwrap_or_else(|| title.clone()));
        if let Some(f) = on_toggle {
            b = b.on_click(move |_, w, cx| f(w, cx)); // componente: IconButton
        }
        b
    };
    let content = if collapsed {
        let strip = div()
            .flex()
            .flex_col()
            .items_center()
            .flex_1()
            .min_h_0()
            .id(SharedString::from(format!("{id}-mini")))
            .overflow_y_scroll()
            .gap(sp.s1_5)
            .py(sp.s2_5)
            .child(toggle)
            .child(MiniSeparator)
            .children(mini);
        crate::inspect::tracked(strip, id.clone(), crate::inspect::ScrollAxis::Y)
    } else {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(sp.s2)
                    .h(s.row_h + sp.s2)
                    .pl(sp.s4)
                    .pr(sp.s2_5)
                    .child(div().flex_1().min_w_0().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(title))
                    .children(header)
                    .child(toggle),
            )
            .child(div().flex().flex_col().flex_1().min_h_0().px(sp.s3).pb(sp.s3).child(body))
            .into_any_element()
    };
    Card::new().padding(Pixels::ZERO).flex_none().h_full().w(pane_width(collapsed, width)).overflow_hidden().rounded(s.r_xl).child(content)
}

impl ThreePane {
    /// Spec di un laterale per `fit_sides`: ridimensionabile solo se aperto e con `resizable`.
    fn spec(pane: &Option<SidePane>, dragged: Option<f32>) -> Result<SideSize, f32> {
        match pane {
            None => Err(0.),
            Some(p) => match p.resize.filter(|_| !p.collapsed) {
                Some((min, max)) => Ok(SideSize { width: dragged.unwrap_or(f32::from(p.width)), min, max }),
                None => Err(f32::from(pane_width(p.collapsed, p.width))),
            },
        }
    }
}

impl RenderOnce for ThreePane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = self.id.clone().unwrap_or_else(|| ElementId::from("kosmos-three-pane"));
        let below = self.compact_below.unwrap_or(Kosmos::get(cx).theme.shape.compact_below);
        let fallback = window.viewport_size().width;
        let (width, sonda) = container_width(&ElementId::NamedChild(key.clone().into(), "width".into()), window, cx, fallback);
        let state = drawer::state(&key, window, cx);
        // Il lato dell'ultimo cassetto aperto: se l'app toglie quel pannello il cassetto si chiude, non riappare con lui.
        let first = self.drawer_initially;
        let side = window.use_keyed_state(ElementId::NamedChild(key.clone().into(), "drawer-side".into()), cx, |_, _| first);
        let inner = if width < below {
            self.compact(&state, &side, width, window, cx)
        } else {
            drawer::reset(&state, window, cx);
            self.wide(window, cx)
        };
        div().relative().size_full().min_h_0().child(sonda).child(inner)
    }
}

impl ThreePane {
    /// Sotto la soglia: centro a tutta larghezza fra due strisce; i laterali stanno nei cassetti.
    fn compact(self, state: &drawer::Drawer, side: &Entity<Option<PaneEdge>>, container: Pixels, window: &mut Window, cx: &mut App) -> AnyElement {
        drawer::seed(state, self.drawer_initially, cx);
        let gone = match *side.read(cx) {
            Some(PaneEdge::Left) => self.left.is_none(),
            Some(PaneEdge::Right) => self.right.is_none(),
            None => false,
        };
        if gone {
            drawer::reset(state, window, cx);
        }
        let mut layers = Vec::new();
        let mut strip = |pane: Option<SidePane>, cx: &mut App| -> Option<AnyElement> {
            let SidePane { id, edge, title, width, toggle_tip, header, body, mini, .. } = pane?;
            let (st, side) = (state.clone(), side.clone());
            let opener: OnToggle = Box::new(move |w, cx| {
                side.update(cx, |s, _| *s = Some(edge));
                drawer::open(&st, edge, w, cx)
            });
            layers.push(drawer::Content { edge, title: title.clone(), header, body, width });
            let strip = SidePane { id, edge, title, collapsed: true, width, toggle_tip, header: Vec::new(), body: div().into_any_element(), mini, on_toggle: Some(opener), resize: None };
            Some(render_side(strip, px(COLLAPSED_W), cx).into_any_element())
        };
        let (l, r) = (strip(self.left, cx), strip(self.right, cx));
        let gutter = min_gutter(cx);
        let spacer = move |on: bool| on.then(|| div().flex_none().w(gutter).h_full());
        let (hl, hr) = (l.is_some(), r.is_some());
        let mut root = div()
            .relative()
            .flex()
            .size_full()
            .min_h_0()
            .children(l)
            .children(spacer(hl))
            .child(center_card(self.center))
            .children(spacer(hr))
            .children(r);
        for content in layers {
            root = root.children(drawer::layer(state, content, container, window, cx));
        }
        root.into_any_element()
    }

    fn wide(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let gutter = Kosmos::get(cx).theme.shape.gutter;
        let side = |p: &Option<SidePane>| p.as_ref().is_some_and(|p| p.resize.is_some() && !p.collapsed);
        let resizable = self.id.clone().filter(|_| side(&self.left) || side(&self.right));
        let Some(id) = resizable else {
            let width = |p: &SidePane| pane_width(p.collapsed, p.width);
            return div()
                .flex()
                .size_full()
                .min_h_0()
                .gap(gutter)
                .children(self.left.map(|l| render_side_at(l, width, cx)))
                .child(center_card(self.center))
                .children(self.right.map(|r| render_side_at(r, width, cx)))
                .into_any_element();
        };
        let state = window.use_keyed_state(id.clone(), cx, |_, _| ResizeState::default());
        let (dl, dr, total) = {
            let s = state.read(cx);
            (s.left, s.right, s.total())
        };
        let (ls, rs) = (Self::spec(&self.left, dl), Self::spec(&self.right, dr));
        let junctions = f32::from(min_gutter(cx)) * (self.left.is_some() as u8 + self.right.is_some() as u8) as f32;
        let cm = self.center_min;
        let (lw, rw) = if total > 0. {
            fit_sides(total, junctions, cm, ls, rs)
        } else {
            let req = |s: Result<SideSize, f32>| s.map_or_else(|f| f, |s| s.width);
            (req(ls), req(rs))
        };
        let fit = move |which: Side, raw: f32, total: f32| match which {
            Side::Left => fit_sides(total, junctions, cm, ls.map(|s| SideSize { width: raw, ..s }), rs).0,
            Side::Right => fit_sides(total, junctions, cm, ls, rs.map(|s| SideSize { width: raw, ..s })).1,
        };
        let no_hover = crate::components::hover_off(window);
        let spacer = || div().flex_none().w(min_gutter(cx)).h_full();
        let join = |which: Side, pane: &Option<SidePane>, cx: &App| -> Option<AnyElement> {
            let p = pane.as_ref()?;
            Some(if p.resize.is_some() && !p.collapsed {
                handle(&id, which, &state, fit, self.on_resize_end.clone(), no_hover, cx).into_any_element()
            } else {
                spacer().into_any_element()
            })
        };
        let (jl, jr) = (join(Side::Left, &self.left, cx), join(Side::Right, &self.right, cx));
        div()
            .relative()
            .flex()
            .size_full()
            .min_h_0()
            .child(measure(&state))
            .children(self.left.map(|l| render_side(l, px(lw), cx)))
            .children(jl)
            .child(center_card(self.center))
            .children(jr)
            .children(self.right.map(|r| render_side(r, px(rw), cx)))
            .into_any_element()
    }
}

fn render_side_at(pane: SidePane, width: impl Fn(&SidePane) -> Pixels, cx: &mut App) -> impl IntoElement {
    let w = width(&pane);
    render_side(pane, w, cx)
}

#[cfg(test)]
mod tests {
    use super::{COLLAPSED_W, LEFT_W, PaneEdge, RIGHT_W, SidePane, pane_width};
    use crate::IconName;
    use gpui_kit::{div, px};

    #[test]
    fn collapsed_pane_is_a_strip() {
        assert_eq!(pane_width(true, px(LEFT_W)), px(COLLAPSED_W));
        assert_eq!(pane_width(false, px(LEFT_W)), px(288.));
        assert_eq!(pane_width(false, px(RIGHT_W)), px(312.));
    }

    #[test]
    fn toggle_icon_flips_with_state_and_edge() {
        assert_eq!(PaneEdge::Left.toggle_icon(false), IconName::PanelLeftClose);
        assert_eq!(PaneEdge::Left.toggle_icon(true), IconName::PanelLeftOpen);
        assert_eq!(PaneEdge::Right.toggle_icon(false), IconName::PanelRightClose);
        assert_eq!(PaneEdge::Right.toggle_icon(true), IconName::PanelRightOpen);
    }

    #[test]
    fn side_pane_collects_mini_entries() {
        let p = SidePane::left("fonti", "Fonti", div()).mini(div()).mini_separator().mini(div()).collapsed(true);
        assert_eq!(p.mini.len(), 3);
        assert!(p.collapsed);
    }
}
