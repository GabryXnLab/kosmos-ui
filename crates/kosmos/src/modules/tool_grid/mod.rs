//! Launcher di strumenti (`ToolGrid`): card per categoria con ricerca sfocata, filtri a chip, Recenti e Preferiti,
//! tastiera. I dati e i preferiti li possiede l'app; la logica pura sta in `plan`.

mod cards;
mod plan;

use std::rc::Rc;

use gpui_kit::component::input::InputEvent;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::layout::{available_width, grid_columns};
use super::measure::container_width;
pub use plan::{GridSection, GridSectionKind, Nav, Pos, Tint, ToolCategory, ToolEntry, build_sections, chip_counts, filter_tools, navigate, remap_category, section_cols};
use crate::TypeStyled;
use crate::components::interact::Control;
use crate::inspect::Role;
use crate::labels::ToolGridLabels;
use crate::{Button, Card, EmptyState, Field, IconName, InputState, Kbd, Kosmos, TileSize, Tone, icon, mix};

type OnId = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Larghezze (contenitore) alle quali Recenti e Preferiti passano da 1 a 2 e da 2 a 4 colonne.
const MINI_NARROW: f32 = 560.;
const MINI_WIDE: f32 = 860.;

/// Launcher: `tools` raggruppati in `categories` (la posizione della categoria dà la tinta), `recents` e `favorites`
/// sono id in ordine di comparsa. Un clic su una card (o Invio) chiama `on_open(id)`; la stella chiama
/// `on_toggle_favorite(id)` e l'app aggiorna i preferiti con [`ToolGrid::set_favorites`]. Frecce spostano la card
/// attiva, Invio la apre, Esc azzera ricerca e filtro. Le colonne vengono dalla larghezza del contenitore.
pub struct ToolGrid {
    id: &'static str,
    tools: Vec<ToolEntry>,
    categories: Vec<ToolCategory>,
    recents: Vec<SharedString>,
    favorites: Vec<SharedString>,
    search: Entity<InputState>,
    query: String,
    category: Option<usize>,
    active: Option<Pos>,
    /// (card, colonne) per sezione, come disegnate all'ultimo fotogramma: la tastiera si muove su questa forma.
    shape: Vec<(usize, usize)>,
    on_open: Option<OnId>,
    on_toggle_favorite: Option<OnId>,
    labels: Option<ToolGridLabels>,
    empty_favorites: bool,
    hints: Vec<(SharedString, SharedString)>,
    focus: FocusHandle,
    _sub: Subscription,
}

impl ToolGrid {
    pub fn new(id: &'static str, tools: Vec<ToolEntry>, categories: Vec<ToolCategory>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(crate::labels::Labels::get(cx).tool_grid.search.clone()));
        let sub = cx.subscribe_in(&search, window, |this, input, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => {
                this.query = input.read(cx).value().to_string();
                this.active = None;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.open_active(true, window, cx),
            _ => {}
        });
        Self {
            id,
            tools,
            categories,
            recents: Vec::new(),
            favorites: Vec::new(),
            search,
            query: String::new(),
            category: None,
            active: None,
            shape: Vec::new(),
            on_open: None,
            on_toggle_favorite: None,
            labels: None,
            empty_favorites: false,
            hints: Vec::new(),
            focus: cx.focus_handle(),
            _sub: sub,
        }
    }

    /// Testi di questo launcher (il lessico dell'istanza: «azione», «servizio»…); senza, valgono quelli di `set_labels`.
    pub fn set_labels(&mut self, labels: ToolGridLabels, window: &mut Window, cx: &mut Context<Self>) {
        let placeholder = labels.search.clone();
        self.search.update(cx, |s, cx| s.set_placeholder(placeholder, window, cx));
        self.labels = Some(labels);
        cx.notify();
    }

    fn labels<'a>(&'a self, cx: &'a App) -> &'a ToolGridLabels {
        self.labels.as_ref().unwrap_or(&crate::labels::Labels::get(cx).tool_grid)
    }

    pub fn on_open(&mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
        self.on_open = Some(Rc::new(f));
    }

    pub fn on_toggle_favorite(&mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) {
        self.on_toggle_favorite = Some(Rc::new(f));
    }

    /// Nuovo catalogo: aggiorna voci e categorie conservando ricerca, filtro di categoria (per id: se la categoria non c'è più
    /// il filtro si azzera), recenti e preferiti (gli id che non esistono più non si disegnano). La card attiva si azzera.
    pub fn set_tools(&mut self, tools: Vec<ToolEntry>, categories: Vec<ToolCategory>, cx: &mut Context<Self>) {
        self.category = remap_category(&self.categories, &categories, self.category);
        self.tools = tools;
        self.categories = categories;
        self.active = None;
        cx.notify();
    }

    /// Strumenti usati di recente, id dal più recente.
    pub fn set_recents(&mut self, ids: Vec<SharedString>, cx: &mut Context<Self>) {
        self.recents = ids;
        self.active = None;
        cx.notify();
    }

    pub fn set_favorites(&mut self, ids: Vec<SharedString>, cx: &mut Context<Self>) {
        self.favorites = ids;
        self.active = None;
        cx.notify();
    }

    /// Porta il cursore nel campo di ricerca (la scorciatoia «/» dell'app).
    pub fn focus_search(&self, window: &mut Window, cx: &mut Context<Self>) {
        let h = self.search.read(cx).focus_handle(cx);
        window.focus(&h, cx);
    }

    /// Con `true` la sezione Preferiti compare anche senza preferiti, con lo slot tratteggiato «aggiungi» (default: nascosta, come Recenti).
    pub fn show_empty_favorites(mut self, on: bool) -> Self {
        self.empty_favorites = on;
        self
    }

    /// Riga di suggerimenti in fondo (tasto, azione), es. `[("↑↓", "per muoverti"), ("↵", "per aprire")]`; i testi li dà l'app.
    pub fn hints(mut self, hints: impl IntoIterator<Item = (SharedString, SharedString)>) -> Self {
        self.hints = hints.into_iter().collect();
        self
    }

    fn hint_row(&self, cx: &App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        div().flex().flex_wrap().items_center().justify_center().gap_x(sp.s4).gap_y(sp.s1).pt(sp.s2).type_style(k.theme.type_scale.small, None).text_color(p.fg3).children(self.hints.iter().map(|(key, label)| {
            div().flex().items_center().gap(sp.s1_5).child(Kbd::new(key.clone())).child(label.clone())
        }))
    }

    pub fn favorites(&self) -> &[SharedString] {
        &self.favorites
    }

    fn sections(&self) -> Vec<GridSection> {
        let cat = self.category.map(|c| self.categories[c].id.as_ref());
        build_sections(&self.tools, &self.categories, &self.query, cat, &self.recents, &self.favorites, self.empty_favorites)
    }

    /// Apre la card attiva; con `or_first` e una ricerca in corso, in mancanza di una attiva apre il primo risultato.
    fn open_active(&mut self, or_first: bool, window: &mut Window, cx: &mut Context<Self>) {
        let pos = self.active.or_else(|| (or_first && !self.query.trim().is_empty()).then_some((0, 0)));
        let id = pos.and_then(|(s, i)| self.sections().get(s).and_then(|sec| sec.items.get(i)).map(|&t| self.tools[t].id.clone()));
        if let (Some(id), Some(f)) = (id, self.on_open.clone()) {
            // Nella finestra che ha ricevuto il tasto: `active_window` può essere un'altra (o nessuna).
            cx.defer_in(window, move |_, window, cx| f(&id, window, cx));
        }
    }

    /// Esc: azzera ricerca, filtro e card attiva.
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.category = None;
        self.active = None;
        self.query.clear();
        self.search.update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let in_search = self.search.read(cx).focus_handle(cx).is_focused(window);
        let nav = match ev.keystroke.key.as_str() {
            "escape" => return self.reset(window, cx),
            "/" if !in_search => return self.focus_search(window, cx),
            "enter" if !in_search => return self.open_active(false, window, cx),
            "down" => Nav::Down,
            "up" => Nav::Up,
            "left" if !in_search => Nav::Left,
            "right" if !in_search => Nav::Right,
            _ => return,
        };
        // Senza card attiva il primo tasto sceglie la prima card, qualunque sia la direzione.
        self.active = match self.active {
            Some(pos) => Some(navigate(&self.shape, pos, nav)),
            None => Some(navigate(&self.shape, (usize::MAX, 0), nav)).filter(|&(s, _)| s < self.shape.len()),
        };
        if self.active.is_some() && in_search {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    fn chips(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let (total, per) = chip_counts(&self.tools, &self.categories, &self.query);
        let chip = |window: &mut Window, cx: &mut Context<Self>, ix: usize, label: SharedString, n: usize, tint: Option<Tint>, sel: Option<usize>| {
            let color = tint.map_or(p.accent, |t| t.color(&p));
            let on = self.category == sel;
            let activate: crate::components::OnClick = Box::new(cx.listener(move |t, _, _, cx| {
                t.category = sel;
                t.active = None;
                cx.notify();
            }));
            Control::new(("tg-chip", ix).into(), label.clone(), Role::Toggle).selected(on).activate(Some(activate)).build(s.control_radius(), window, cx, |lv, d| {
                d.flex()
                    .items_center()
                    .gap(sp.s2)
                    .h(s.control_h_sm)
                    .px(sp.s3_5)
                    .rounded(s.control_radius())
                    .border_1()
                    .type_style(k.theme.type_scale.small, None)
                    .font_weight(FontWeight::MEDIUM)
                    .when(on, |d| d.bg(p.soft_of(color, p.raised)).border_color(mix(p.raised, color, 0.45)).text_color(p.fg))
                    .when(!on, |d| d.bg(mix(p.raised, p.hover, lv.hover)).border_color(p.line).text_color(mix(p.fg2, p.fg, lv.hover)))
                    .when_some(tint, |d, t| d.child(div().size(sp.s2).rounded_full().bg(t.color(&p))))
                    .child(label)
                    .child(div().font_family(k.theme.fonts.mono).type_style(k.theme.type_scale.eyebrow, None).text_color(if on { p.fg2 } else { p.fg3 }).child(n.to_string()))
            })
        };
        let all = self.labels(cx).all.clone();
        let first = chip(window, cx, 0, all, total, None, None);
        let rest: Vec<_> = self.categories.iter().enumerate().map(|(i, c)| chip(window, cx, i + 1, c.name.clone(), per[i], Some(self.cat_tint(i)), Some(i))).collect();
        div().flex().flex_wrap().gap(sp.s2).child(first).children(rest)
    }

    fn cat_tint(&self, ci: usize) -> Tint {
        self.categories[ci].tint.unwrap_or(Tint::Series(ci))
    }

    fn section_header(&self, sec: &GridSection, cx: &App) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let p = *k.palette();
        let ty = k.theme.type_scale;
        let l = self.labels(cx);
        let (title, hint, ico, tint, count): (SharedString, SharedString, crate::IconSource, Tint, Option<usize>) = match sec.kind {
            GridSectionKind::Recent => (l.recent.clone(), l.recent_hint.clone(), IconName::Clock.into(), Tint::Tone(Tone::Accent), None),
            GridSectionKind::Favorites => (l.favorites.clone(), l.favorites_hint.clone(), IconName::Star.into(), Tint::Tone(Tone::Highlight), None),
            GridSectionKind::Category(ci) => {
                let c = &self.categories[ci];
                (c.name.clone(), c.description.clone(), c.icon.clone(), self.cat_tint(ci), Some(sec.items.len()))
            }
            GridSectionKind::Results => (l.results.clone(), SharedString::default(), IconName::Search.into(), Tint::Tone(Tone::Accent), Some(sec.items.len())),
        };
        div()
            .flex()
            .items_center()
            .gap(sp.s2_5)
            .mt(sp.s2)
            .child(tint.tile(ico).size(TileSize::Sm))
            .child(div().type_style(ty.title, None).text_color(p.fg).child(title))
            .when_some(count, |d, n| {
                d.child(div().px(sp.s2).py(sp.s1).rounded_full().bg(p.raised).font_family(k.theme.fonts.mono).type_style(k.theme.type_scale.eyebrow, None).text_color(p.fg3).child(n.to_string()))
            })
            .child(div().type_style(ty.small, None).text_color(p.fg3).child(hint))
            .child(div().flex_1().h(k.theme.shape.hairline).bg(p.line))
    }

    fn section_body(&self, window: &mut Window, si: usize, sec: &GridSection, cols: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let (p, s) = (*k.palette(), k.theme.shape);
        let compact = matches!(sec.kind, GridSectionKind::Recent | GridSectionKind::Favorites);
        let mut cells: Vec<AnyElement> = Vec::new();
        for (ii, &ti) in sec.items.iter().enumerate() {
            let t = &self.tools[ti];
            let ci = self.categories.iter().position(|c| c.id == t.category);
            let cat_name = ci.map_or("", |c| self.categories[c].name.as_ref());
            let tint = self.cat_tint(ci.unwrap_or(0));
            let active = self.active == Some((si, ii));
            let id = ElementId::NamedInteger(self.id.into(), (si * 10_000 + ii) as u64);
            let tool_id = t.id.clone();
            let open = {
                let (this, tool_id) = (cx.entity(), tool_id.clone());
                move |w: &mut Window, cx: &mut App| {
                    if let Some(f) = this.read(cx).on_open.clone() {
                        f(&tool_id, w, cx);
                    }
                }
            };
            if compact {
                cells.push(cards::mini_card(id, t, (cat_name, tint), active, cx, open).into_any_element());
            } else {
                let on = self.favorites.contains(&t.id);
                let this = cx.entity();
                let star_id = ElementId::NamedInteger("tg-star".into(), (si * 10_000 + ii) as u64);
                let star_label = self.labels(cx).favorites.clone();
                let star = cards::star(star_id, on, star_label, window, cx, move |w, cx| {
                    if let Some(f) = this.read(cx).on_toggle_favorite.clone() {
                        f(&tool_id, w, cx);
                    }
                });
                cells.push(cards::full_card(id, t, (cat_name, tint), &self.query, active, star, cx, open).into_any_element());
            }
        }
        if sec.kind == GridSectionKind::Favorites {
            let l = self.labels(cx);
            let hint = if sec.items.is_empty() { l.favorites_empty.clone() } else { l.add_more.clone() };
            cells.push(
                Card::new()
                    .dashed()
                    .rounded(s.r_lg)
                    .padding(sp.s2_5)
                    .min_h(s.row_h + sp.s4)
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(sp.s2)
                    .type_style(k.theme.type_scale.small, None)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.fg2)
                    .child(icon(IconName::Star).color(p.fg2))
                    .child(div().min_w_0().child(hint))
                    .into_any_element(),
            );
        }
        div().grid().grid_cols(cols.clamp(1, u16::MAX as usize) as u16).gap(sp.s4).children(cells)
    }

    fn no_results(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let l = self.labels(cx);
        let title = if self.query.trim().is_empty() { l.empty_category.to_string() } else { crate::labels::fill(&l.no_results_for, "q", self.query.trim()) };
        EmptyState::new(title)
            .icon(IconName::Search)
            .detail(l.no_results_hint.clone())
            .action(Button::new("tg-reset", l.clear.clone()).ghost().on_click(cx.listener(|t, _, w, cx| t.reset(w, cx)))) // componente: Button
    }
}

impl Render for ToolGrid {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let sp = k.theme.space;
        let s = k.theme.shape;
        let fallback = available_width(window, cx);
        let (width, sonda) = container_width(&ElementId::NamedInteger(self.id.into(), u64::MAX), window, cx, fallback);
        let full_cols = grid_columns(width, s.card_min_w, sp.s4);
        let sections = self.sections();
        self.shape = sections.iter().map(|sec| (sec.items.len(), section_cols(sec.kind, full_cols, f32::from(width), MINI_NARROW, MINI_WIDE))).collect();
        if self.active.is_some_and(|(si, ii)| self.shape.get(si).is_none_or(|&(n, _)| ii >= n)) {
            self.active = None;
        }
        let body = if sections.is_empty() {
            div().child(self.no_results(cx)).into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(sp.s4)
                .children(sections.iter().enumerate().map(|(si, sec)| {
                    div().flex().flex_col().gap(sp.s3).child(self.section_header(sec, cx)).child(self.section_body(window, si, sec, self.shape[si].1, cx))
                }).collect::<Vec<_>>())
                .into_any_element()
        };
        div()
            .id(self.id)
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|t, ev: &KeyDownEvent, w, cx| t.on_key(ev, w, cx)))
            .flex()
            .flex_col()
            .w_full()
            .gap(sp.s4)
            .child(sonda)
            .child(Field::new(&self.search).label(crate::labels::Labels::get(cx).tool_grid.search.clone()).icon(IconName::Search).clearable(true).full_width().tall().when(self.query.is_empty(), |f| f.trailing(Kbd::new("/").keycap())))
            .child(self.chips(window, cx))
            .child(body)
            .when(!self.hints.is_empty(), |d| d.child(self.hint_row(cx)))
    }
}
