use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use super::side_dock::SideDock;
use super::layout::{ShellInsets, ShellLayout, shell_layout};
use crate::overlays::OpenPalette;
use super::navigation::{Back, Forward};
use super::tour::{tour_anchor, tour_anchor_probe};
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::tokens::mix;
use crate::{Breadcrumb, Elevation, Dock, DockItem, IconButton, IconName, IconSource, Kbd, Kosmos, NavItem, Rail, icon};

/// Sezione di navigazione del guscio.
#[derive(Clone)]
pub struct Section {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: IconSource,
    pub badge: Option<SharedString>,
    /// Separatore sopra la sezione nel rail (il dock lo ignora).
    pub separated: bool,
}

impl Section {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>, icon: impl Into<IconSource>) -> Self {
        Self { id: id.into(), label: label.into(), icon: icon.into(), badge: None, separated: false }
    }

    pub fn badge(mut self, b: impl Into<SharedString>) -> Self {
        self.badge = Some(b.into());
        self
    }

    /// Una linea sottile sopra questa sezione nel rail: separa i gruppi (es. lavoro / profilo e impostazioni).
    pub fn separated(mut self) -> Self {
        self.separated = true;
        self
    }
}

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Guscio dell'app: title bar (titolo, ricerca che apre la palette, azioni), rail a sinistra e contenuto; sotto
/// `Shape::dock_below` la rail diventa dock galleggiante in basso. Il contenuto entra con `Motion::appear` a ogni
/// cambio di sezione. La ricerca richiede `overlays::root` e `on_open_palette`.
#[derive(IntoElement)]
pub struct AppShell {
    title: SharedString,
    logo: Option<AnyElement>,
    sections: Vec<Section>,
    selected: SharedString,
    on_select: Option<OnSelect>,
    actions: Vec<AnyElement>,
    content: Option<AnyElement>,
    search_hint: Option<SharedString>,
    rail_footer: Option<AnyElement>,
    rail_header: Option<AnyElement>,
    nav: Option<(bool, bool)>,
    breadcrumb: Option<Breadcrumb>,
    tour_anchors: bool,
    rail_compact: bool,
    side_dock: Option<SideDock>,
}

impl AppShell {
    pub fn new(title: impl Into<SharedString>, selected: impl Into<SharedString>) -> Self {
        Self { title: title.into(), logo: None, sections: Vec::new(), selected: selected.into(), on_select: None, actions: Vec::new(), content: None, search_hint: None, rail_footer: None, rail_header: None, nav: None, breadcrumb: None, tour_anchors: false, rail_compact: false, side_dock: None }
    }

    /// Logo dell'app davanti al nome nella title bar (un `IconTile`, un'`icon`, un'immagine: l'app lo disegna).
    pub fn logo(mut self, l: impl IntoElement) -> Self {
        self.logo = Some(l.into_any_element());
        self
    }

    pub fn sections(mut self, s: impl IntoIterator<Item = Section>) -> Self {
        self.sections.extend(s);
        self
    }

    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// Azione a destra nella title bar (un `IconButton`, un `ThemeToggle`, un `Avatar`); si può chiamare più volte, in ordine.
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }

    /// Testo del campo di ricerca della title bar (default «Cerca»).
    pub fn search_hint(mut self, h: impl Into<SharedString>) -> Self {
        self.search_hint = Some(h.into());
        self
    }

    /// Bottoni indietro/avanti nella title bar (spenti quando non si può) e tasti 4/5 del mouse. Premuti, e con
    /// Alt+←/→, dispatchano `Back`/`Forward`: l'app li ascolta con `on_navigate` e muove la sua `NavHistory`.
    pub fn navigation(mut self, can_back: bool, can_forward: bool) -> Self {
        self.nav = Some((can_back, can_forward));
        self
    }

    /// Percorso nella title bar dopo i bottoni di navigazione; la larghezza disponibile gliela dà il guscio.
    pub fn breadcrumb(mut self, b: Breadcrumb) -> Self {
        self.breadcrumb = Some(b);
        self
    }

    /// Blocco in testa alla rail, sopra le sezioni, con un filo sotto (es. host o account corrente); col dock non si vede.
    pub fn rail_header(mut self, h: impl IntoElement) -> Self {
        self.rail_header = Some(h.into_any_element());
        self
    }

    /// Contenuto sotto le sezioni della rail, dopo un separatore (es. scorciatoie ai progetti); col dock non si
    /// mostra, perché il dock tiene solo le sezioni.
    pub fn rail_footer(mut self, f: impl IntoElement) -> Self {
        self.rail_footer = Some(f.into_any_element());
        self
    }

    /// Rail a sole icone (larghezza `Shape::rail_w_compact`, etichette come tooltip, badge come puntino, separatori senza
    /// margini laterali): l'app lo sceglie a ogni render, p.es. nelle schermate che vogliono tutto lo spazio. Il piè di rail va
    /// dato a sole icone dall'app. Non ha effetto col dock. Larghezza effettiva: `Shape::rail_width(true)`.
    pub fn rail_compact(mut self, c: bool) -> Self {
        self.rail_compact = c;
        self
    }

    /// Dock destro (es. l'assistente): colonna a destra del contenuto con larghezza trascinabile; sotto `dock_below` si
    /// sovrappone al contenuto. L'app tiene aperto/chiuso e larghezza, e li salva con `SideDock::on_resize` e `on_toggle_side_dock`.
    pub fn side_dock(mut self, d: SideDock) -> Self {
        self.side_dock = Some(d);
        self
    }

    /// Chiave d'ancora del campo di ricerca per un [`crate::Tour`] (con [`AppShell::tour_anchors`]).
    pub const ANCHOR_SEARCH: &'static str = "kosmos-shell-search";
    /// Chiave d'ancora dei bottoni indietro/avanti (con [`AppShell::tour_anchors`] e [`AppShell::navigation`]).
    pub const ANCHOR_HISTORY: &'static str = "kosmos-shell-history";

    /// Chiave d'ancora della voce di rail o dock della sezione `id` (con [`AppShell::tour_anchors`]).
    pub fn section_anchor(id: &str) -> SharedString {
        format!("kosmos-shell-nav-{id}").into()
    }

    /// Il guscio registra come bersagli di un [`crate::Tour`] la ricerca, i bottoni di cronologia e ogni voce di
    /// navigazione, misurati dove sono disegnati: l'app passa le chiavi a `TourStep::new` e non stima riquadri.
    pub fn tour_anchors(mut self) -> Self {
        self.tour_anchors = true;
        self
    }

    /// Contenuto della sezione selezionata (di solito una `Page`).
    pub fn content(mut self, c: impl IntoElement) -> Self {
        self.content = Some(c.into_any_element());
        self
    }
}

impl RenderOnce for AppShell {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (common, shell) = {
            let l = crate::labels::Labels::get(cx);
            (l.common.clone(), l.shell.clone())
        };
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s, m) = (*k.palette(), k.theme.shape, k.theme.motion);
        let layout = shell_layout(window.viewport_size().width, s.dock_below);
        let dock_h = s.control_h_lg * 2.;
        let dock_side = self.side_dock.take().filter(SideDock::is_open);
        let side_w = dock_side.as_ref().map_or(Pixels::ZERO, |d| d.current_width(window, cx));
        cx.set_global(match layout {
            ShellLayout::Rail => ShellInsets { left: s.rail_width(self.rail_compact), right: side_w, bottom: Pixels::ZERO },
            ShellLayout::Dock => ShellInsets { left: Pixels::ZERO, right: Pixels::ZERO, bottom: dock_h },
        });
        let pick = |on_select: &Option<OnSelect>, id: SharedString| {
            let f = on_select.clone();
            move |_: &ClickEvent, w: &mut Window, cx: &mut App| {
                if let Some(f) = &f {
                    f(&id, w, cx);
                }
            }
        };
        let anchors = self.tour_anchors;
        let hint = self.search_hint.unwrap_or_else(|| common.search.clone());
        let search = Control::new("kosmos-shell-search".into(), hint.clone(), Role::Button)
            .activate(Some(Box::new(|_, w, cx| w.dispatch_action(OpenPalette.boxed_clone(), cx))))
            .build(s.control_radius(), window, cx, |lv, d| {
                d.relative()
                    .when(anchors, |d| d.child(tour_anchor_probe(Self::ANCHOR_SEARCH)))
                    .flex()
                    .items_center()
                    .gap(sp.s2)
                    .w_full()
                    .max_w(s.rail_w * 1.6)
                    .h(s.control_h)
                    .px(sp.s3)
                    .rounded(s.control_radius())
                    .bg(p.raised)
                    .border_1()
                    .border_color(mix(p.line, p.line_strong, lv.hover))
                    .type_style(k.theme.type_scale.body, None)
                    .text_color(p.fg3)
                    .child(icon(IconName::Search).size(s.icon).color(p.fg3))
                    .child(div().flex_1().truncate().child(crate::inspect::text(hint)))
                    .child(Kbd::new(shell.palette_shortcut.clone()))
            });
        let has_nav = self.nav.is_some() || self.breadcrumb.is_some();
        let nav_buttons = self.nav.map(|(back, fwd)| {
            div().relative().flex().flex_none().items_center().gap(sp.s1)
                .when(anchors, |d| d.child(tour_anchor_probe(Self::ANCHOR_HISTORY)))
                .child(IconButton::new("kosmos-nav-back", IconName::ArrowLeft, common.back.clone()).shortcut(shell.back_shortcut.clone()).disabled(!back)
                    .on_click(|_, w, cx| w.dispatch_action(Back.boxed_clone(), cx))) // componente: IconButton
                .child(IconButton::new("kosmos-nav-forward", IconName::ArrowRight, common.forward.clone()).shortcut(shell.forward_shortcut.clone()).disabled(!fwd)
                    .on_click(|_, w, cx| w.dispatch_action(Forward.boxed_clone(), cx))) // componente: IconButton
        });
        // Spazio per il percorso: la finestra meno margini, ricerca, azioni (min_w), titolo (~60 px), bottoni e spaziature.
        let side = f32::from(s.rail_w) - 16.;
        let used = 32. + 32. + f32::from(s.rail_w) * 1.6 + side + 60. + f32::from(s.control_h) * 2. + 4. + 36.;
        let crumb_room = f32::from(window.viewport_size().width) - used;
        let breadcrumb = self.breadcrumb.map(|b| b.max_width(px(crumb_room.max(80.))));
        let title_bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(sp.s4)
            .h(s.control_h_lg + sp.s3)
            .px(sp.s4)
            .bg(p.bg)
            .when(!s.card_shadow, |d| d.border_b_1().border_color(p.line))
            .child(
                // Con la navigazione il blocco non scende sotto titolo e bottoni (solo il percorso si accorcia): nella
                // finestra stretta è la ricerca a restringersi, non i bottoni a finire tagliati sotto di lei.
                div().flex().items_center().gap(sp.s3).when(has_nav, |d| d.flex_1())
                    .child(
                        div().flex().flex_none().items_center().gap(sp.s2).when(!has_nav, |d| d.min_w(s.rail_w - sp.s4)).type_style(k.theme.type_scale.body, None).font_weight(FontWeight::SEMIBOLD)
                            .children(self.logo)
                            .child(self.title),
                    )
                    .children(nav_buttons)
                    .children(breadcrumb.map(|b| div().flex_1().min_w_0().overflow_hidden().child(b))),
            )
            .child(div().flex().justify_center().when(has_nav, |d| d.min_w(s.control_h_lg * 3.).w(s.rail_w * 1.6)).when(!has_nav, |d| d.flex_1()).child(search))
            .child(div().flex().flex_none().items_center().justify_end().gap(sp.s1).when(layout == ShellLayout::Rail, |d| d.min_w(s.rail_w - sp.s4)).children(self.actions));
        let gap = sp.s2;
        let content = div()
            .id(SharedString::from(format!("kosmos-shell-content-{}", self.selected)))
            .flex_1()
            .min_w_0()
            .h_full()
            .children(self.content);
        // Ingresso della pagina a ogni cambio di sezione; con il movimento ridotto compare ferma (P-12).
        let content = if cx.reduce_motion() {
            content.into_any_element()
        } else {
            content
                .with_animation(
                    SharedString::from(format!("kosmos-shell-in-{}", self.selected)),
                    m.appear(),
                    move |d, t| d.opacity(t.clamp(0., 1.)).mt(gap * (1. - t)),
                )
                .into_any_element()
        };
        let body = div().flex().flex_1().min_h_0();
        let compact = self.rail_compact;
        let body = match layout {
            ShellLayout::Rail => {
                let items = self.sections.iter().enumerate().flat_map(|(i, sec)| {
                    let n = NavItem::new(("kosmos-nav", i), sec.icon.clone(), sec.label.clone())
                        .compact(compact)
                        .active(sec.id == self.selected)
                        .on_click(pick(&self.on_select, sec.id.clone())); // componente: NavItem
                    let n = match &sec.badge {
                        Some(b) => n.badge(b.clone()),
                        None => n,
                    };
                    let line = sec.separated.then(|| div().my(sp.s2).when(!compact, |d| d.mx(sp.s2)).when(compact, |d| d.w_full()).h(s.hairline).bg(p.line).into_any_element());
                    let n = if anchors { tour_anchor(Self::section_anchor(&sec.id), n).into_any_element() } else { n.into_any_element() };
                    line.into_iter().chain([n])
                });
                let footer = self.rail_footer.map(|f| div().mt(sp.s3).pt(sp.s3).border_t_1().border_color(p.line).child(f)).map(|f| f.when(compact, |d| d.flex().flex_col().items_center()));
                let header = self.rail_header.map(|h| div().mb(sp.s3).pb(sp.s3).border_b_1().border_color(p.line).child(h)).map(|h| h.when(compact, |d| d.flex().flex_col().items_center()));
                body.child(Rail::new().compact(compact).children(header).children(items).children(footer)).child(content).children(dock_side)
            }
            ShellLayout::Dock => {
                let items = self.sections.iter().enumerate().map(|(i, sec)| {
                    let d = DockItem::new(("kosmos-dock", i), sec.icon.clone(), sec.label.clone(), sec.id == self.selected)
                        .on_click(pick(&self.on_select, sec.id.clone())); // componente: DockItem
                    if anchors { d.anchor(Self::section_anchor(&sec.id)) } else { d }
                });
                body.child(content).children(dock_side.map(|d| div().absolute().top_0().right_0().bottom_0().shadow(p.shadow(Elevation::Float, s.card_shadow)).child(d))).child(
                    div().absolute().bottom_4().left_0().right_0().flex().justify_center().child(Dock::new(items.collect())),
                )
            }
        };
        div()
            .id("kosmos-shell")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.bg)
            .text_color(p.fg)
            .font_family(k.theme.fonts.ui)
            .type_style(k.theme.type_scale.body, None)
            .when(self.nav.is_some(), |d| {
                d.on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), |_, w, cx| w.dispatch_action(Back.boxed_clone(), cx))
                    .on_mouse_down(MouseButton::Navigate(NavigationDirection::Forward), |_, w, cx| w.dispatch_action(Forward.boxed_clone(), cx))
            })
            .child(title_bar)
            .child(body)
    }
}
