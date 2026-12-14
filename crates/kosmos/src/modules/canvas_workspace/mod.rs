//! `CanvasWorkspace`: schema dell'area di lavoro di un editor grafico a tutta finestra (barra sopra, pannello
//! sinistro, canvas, dock flottante, barra di stato). Sta dentro `overlays::open_fullscreen`. Non possiede stato:
//! larghezza e apertura del pannello, apertura del dock li tiene l'app (come `SidePane`) e li ridà a ogni disegno.
//! Sotto `drawer_below` px di finestra il pannello diventa un cassetto sopra il canvas, con velo e pulsante ←.

mod logic;

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub use logic::{CANVAS_MIN, DRAWER_BELOW, PANEL_DEFAULT, PANEL_MAX, PANEL_MIN, PanelPlacement, dock_over_drawer, docked_width, drawer_width, panel_mode, pill_visible};

use crate::components::interact::Control;
use crate::inspect::Role;
use crate::tokens::mix;
use crate::{Elevation, icon, IconButton, IconName, Kosmos, Labels, Split, TypeStyled};

type Callback = Rc<dyn Fn(&mut Window, &mut App)>;
type OnResize = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// Larghezza massima del dock (px); il margine dal bordo del canvas è `sp.s3`.
const DOCK_MAX_W: f32 = 880.;
const HEADER_H: f32 = 44.;
const STATUS_H: f32 = 32.;

#[derive(IntoElement)]
pub struct CanvasWorkspace {
    id: SharedString,
    bar: Option<AnyElement>,
    title: Option<AnyElement>,
    actions: Option<AnyElement>,
    panel: Option<AnyElement>,
    panel_open: bool,
    panel_width: f32,
    drawer_below: f32,
    canvas: Option<AnyElement>,
    dock: Option<AnyElement>,
    dock_open: bool,
    status: Option<AnyElement>,
    status_end: Option<AnyElement>,
    on_panel_close: Option<Callback>,
    pill: Option<SharedString>,
    on_panel_open: Option<Callback>,
    on_panel_resize: Option<OnResize>,
}

impl CanvasWorkspace {
    /// `id` stabile: la maniglia del pannello vi tiene la misura durante il trascinamento.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            bar: None,
            title: None,
            actions: None,
            panel: None,
            panel_open: true,
            panel_width: PANEL_DEFAULT,
            drawer_below: DRAWER_BELOW,
            canvas: None,
            dock: None,
            dock_open: false,
            status: None,
            status_end: None,
            on_panel_close: None,
            pill: None,
            on_panel_open: None,
            on_panel_resize: None,
        }
    }

    /// Barra in alto, a tutta larghezza (di norma titolo, azioni e una `ToolBar`).
    pub fn bar(mut self, el: impl IntoElement) -> Self {
        self.bar = Some(el.into_any_element());
        self
    }

    /// Corpo del pannello sinistro (di norma un `ObjectList`).
    pub fn panel(mut self, el: impl IntoElement) -> Self {
        self.panel = Some(el.into_any_element());
        self
    }

    /// Titolo nell'intestazione del pannello (di norma un testo e un contatore).
    pub fn panel_title(mut self, el: impl IntoElement) -> Self {
        self.title = Some(el.into_any_element());
        self
    }

    /// Azioni a destra nell'intestazione del pannello.
    pub fn panel_actions(mut self, el: impl IntoElement) -> Self {
        self.actions = Some(el.into_any_element());
        self
    }

    /// Pannello aperto o chiuso (lo stato è dell'app; il pulsante che lo inverte sta nella sua barra).
    pub fn panel_open(mut self, open: bool) -> Self {
        self.panel_open = open;
        self
    }

    /// Larghezza del pannello affiancato in px (la misura salvata dall'app); vale `PANEL_DEFAULT` se non si dà.
    pub fn panel_width(mut self, px: f32) -> Self {
        self.panel_width = px;
        self
    }

    /// Soglia di larghezza della finestra sotto la quale il pannello diventa cassetto (default `DRAWER_BELOW`).
    pub fn drawer_below(mut self, px: f32) -> Self {
        self.drawer_below = px;
        self
    }

    /// Richiesta di chiudere il cassetto (← o clic sul velo): l'app mette `panel_open(false)`.
    pub fn on_panel_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_panel_close = Some(Rc::new(f));
        self
    }

    /// Testo della pillola d'apertura (es. «Oggetti 3»): in alto a sinistra sul canvas, solo quando il pannello è un
    /// cassetto chiuso. Il clic chiama `on_panel_open`.
    pub fn panel_pill(mut self, label: impl Into<SharedString>) -> Self {
        self.pill = Some(label.into());
        self
    }

    /// Richiesta di aprire il cassetto (clic sulla pillola): l'app mette `panel_open(true)`.
    pub fn on_panel_open(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_panel_open = Some(Rc::new(f));
        self
    }

    /// Rilascio della maniglia: la nuova larghezza in px, da salvare e ridare con `panel_width`.
    pub fn on_panel_resize(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_panel_resize = Some(Rc::new(f));
        self
    }

    /// Il canvas: prende lo spazio rimasto e ritaglia i figli.
    pub fn canvas(mut self, el: impl IntoElement) -> Self {
        self.canvas = Some(el.into_any_element());
        self
    }

    /// Dock flottante in basso sul canvas (di norma una `SymbolKeyboard`); si vede solo con `dock_open(true)`.
    pub fn dock(mut self, el: impl IntoElement) -> Self {
        self.dock = Some(el.into_any_element());
        self
    }

    pub fn dock_open(mut self, open: bool) -> Self {
        self.dock_open = open;
        self
    }

    /// Barra di stato, a sinistra (messaggio dello strumento).
    pub fn status(mut self, el: impl IntoElement) -> Self {
        self.status = Some(el.into_any_element());
        self
    }

    /// Barra di stato, a destra (coordinate, scala).
    pub fn status_end(mut self, el: impl IntoElement) -> Self {
        self.status_end = Some(el.into_any_element());
        self
    }
}

impl RenderOnce for CanvasWorkspace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let total = f32::from(window.viewport_size().width);
        let mode = panel_mode(total, self.drawer_below);
        let Self { id, bar, title, actions, panel, panel_open, panel_width, canvas, dock, dock_open, status, status_end, on_panel_close, pill, on_panel_open, on_panel_resize, .. } = self;

        let over_drawer = dock_over_drawer(mode, panel_open);
        let dock_el = dock.filter(|_| dock_open).map(|dock| {
            div().absolute().left_0().right_0().bottom(sp.s3).px(sp.s3).flex().justify_center().child(
                div()
                    .w_full()
                    .max_w(px(DOCK_MAX_W))
                    .rounded(s.r_xl)
                    .bg(p.raised)
                    .border_1()
                    .border_color(p.line_strong)
                    .shadow(p.shadow(Elevation::Float, s.card_shadow))
                    .overflow_hidden()
                    .child(dock),
            )
        });
        let (dock_in_card, dock_above) = if over_drawer { (None, dock_el) } else { (dock_el, None) };
        let pill_el = pill.filter(|_| pill_visible(mode, panel_open, true)).map(|label| {
            let f = on_panel_open.clone();
            Control::new(SharedString::from(format!("{id}-pill")).into(), label.clone(), Role::Button)
                .activate(Some(Box::new(move |_, w, cx| {
                    if let Some(f) = &f {
                        f(w, cx)
                    }
                })))
                .build(s.r_xl, window, cx, |lv, d| {
                    d.absolute()
                        .left(sp.s2_5)
                        .top(sp.s2_5)
                        .h(s.control_h)
                        .px(sp.s3)
                        .flex()
                        .items_center()
                        .gap(sp.s2)
                        .rounded_full()
                        .bg(mix(p.float, p.hover, lv.hover))
                        .border_1()
                        .border_color(p.line_strong)
                        .shadow(p.shadow(Elevation::Card, s.card_shadow))
                        .type_style(k.theme.type_scale.small, None)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.fg)
                        .child(icon(IconName::PanelLeft).color(p.accent))
                        .child(label)
                })
        });

        let canvas_card = div()
            .relative()
            .size_full()
            .rounded(s.r_xl)
            .bg(p.bg)
            .border_1()
            .border_color(p.line)
            .overflow_hidden()
            .children(canvas)
            .children(pill_el)
            .children(dock_in_card);

        let drawer = mode == PanelPlacement::Drawer;
        let close_tip = Labels::get(cx).canvas_workspace.close_panel.clone();
        let panel_card = panel.map(|body| {
            let header = div()
                .flex()
                .flex_none()
                .items_center()
                .gap(sp.s2)
                .h(px(HEADER_H))
                .px(sp.s3)
                .border_b_1()
                .border_color(p.line)
                .when(drawer, |d| {
                    d.child(IconButton::new(SharedString::from(format!("{id}-close")), IconName::ArrowLeft, close_tip.clone()).on_click({ // componente: IconButton
                        let f = on_panel_close.clone();
                        move |_, w, cx| {
                            if let Some(f) = &f {
                                f(w, cx)
                            }
                        }
                    }))
                })
                .child(div().flex_1().min_w_0().type_style(k.theme.type_scale.body, None).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).children(title))
                .children(actions);
            div()
                .size_full()
                .flex()
                .flex_col()
                .rounded(s.r_xl)
                .bg(if drawer { p.float } else { p.bg })
                .border_1()
                .border_color(if drawer { p.line_strong } else { p.line })
                .overflow_hidden()
                .child(header)
                .child(div().flex_1().min_h_0().child(body))
        });

        let body = match (mode, panel_card, panel_open) {
            (PanelPlacement::Docked, Some(card), true) => {
                let w = docked_width(panel_width, total);
                let mut split = Split::horizontal(SharedString::from(format!("{id}-split"))).first_px(w).min(PANEL_MIN, CANVAS_MIN).max(PANEL_MAX).first(card).second(canvas_card);
                if let Some(f) = on_panel_resize {
                    split = split.on_resize_end(move |w, win, cx| f(w, win, cx));
                }
                split.into_any_element()
            }
            (PanelPlacement::Drawer, Some(card), true) => {
                let w = drawer_width(panel_width, total);
                let f = on_panel_close.clone();
                let veil = Control::new(SharedString::from(format!("{id}-veil")).into(), close_tip.clone(), Role::Button)
                    .activate(Some(Box::new(move |_, w, cx| {
                        if let Some(f) = &f {
                            f(w, cx)
                        }
                    })))
                    .build(s.r_xl, window, cx, |_, d| d.absolute().inset_0().rounded(s.r_xl).bg(p.scrim));
                div()
                    .relative()
                    .size_full()
                    .child(canvas_card)
                    .child(veil)
                    .child(div().absolute().left_0().top_0().bottom_0().w(px(w)).rounded(s.r_xl).shadow(p.shadow(Elevation::Modal, s.card_shadow)).child(card))
                    .children(dock_above)
                    .into_any_element()
            }
            _ => canvas_card.into_any_element(),
        };

        let status_bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(sp.s3)
            .h(px(STATUS_H))
            .px(sp.s3)
            .rounded(s.r_lg)
            .bg(p.surface)
            .border_1()
            .border_color(p.line)
            .type_style(k.theme.type_scale.small, None)
            .text_color(p.fg2)
            .child(div().flex_1().min_w_0().overflow_hidden().children(status))
            .children(status_end.map(|e| div().flex_none().font_family(k.theme.fonts.mono).child(e)));

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(sp.s2_5)
            .p(sp.s2_5)
            .bg(p.desk)
            .text_color(p.fg)
            .children(bar.map(|b| div().flex_none().child(b)))
            .child(div().flex_1().min_h_0().child(body))
            .child(status_bar)
    }
}
