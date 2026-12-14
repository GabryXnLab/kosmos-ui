//! Dashboard: hero, riga di KPI e sezioni in due regioni (principale e laterale) che si riorganizzano su 3, 2 o 1
//! colonne secondo la larghezza del **contenitore** (non della finestra).

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::grid12::{Breakpoint, Span, breakpoint};
use super::layout::available_width;
use super::measure::container_width;
use crate::plot::MetricTile;
use crate::{Card, CardAura, Elevation, Kosmos, SectionHeader, Shape, Stagger};

/// Larghezza minima di una tile KPI (quella di `MetricTile`).
const KPI_MIN_W: f32 = MetricTile::MIN_W;
/// Colonne (su 12) della regione principale quando la laterale le sta accanto, di partenza: 8 + 4.
const MAIN_SPAN: u16 = 8;
/// Tile KPI per riga al massimo, di partenza.
const KPI_MAX: u16 = 4;
/// Divisori di 12: i soli numeri di colonne che riempiono la riga.
const FIT: [u16; 6] = [6, 5, 4, 3, 2, 1];

/// Come la dashboard si dispone a una larghezza: calcolo puro, senza finestra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DashPlan {
    /// La regione laterale sta accanto alla principale (da `bp_xl`); altrimenti sotto.
    pub aside_beside: bool,
    /// Colonne di sezioni nella regione principale (1 o 2).
    pub main_cols: u16,
    /// Colonne di sezioni nella regione laterale (1 o 2; 2 solo quando sta sotto e c'è spazio).
    pub aside_cols: u16,
    /// Tile KPI per riga (al massimo `kpi_max`, di partenza 4; mai più dei KPI).
    pub kpi_cols: u16,
}

impl DashPlan {
    /// Colonne visibili: sezioni principali più la laterale accanto (3 larga, 2 media, 1 stretta).
    pub fn columns(&self) -> u16 {
        self.main_cols + u16::from(self.aside_beside)
    }
}

/// Larghezze (principale, laterale) con la laterale accanto: `main_span` e il resto di 12 colonne con gutter `gap`.
fn region_widths(width: Pixels, gap: Pixels, main_span: u16) -> (Pixels, Pixels) {
    let col = (width - gap * 11.) / 12.;
    let span = |n: u16| col * f32::from(n) + gap * f32::from(n - 1);
    (span(main_span), span(Span::COLUMNS - main_span))
}

/// Piano per un contenitore largo `width` con `kpis` tile.
pub fn dashboard_plan(width: Pixels, kpis: usize, s: &Shape) -> DashPlan {
    dashboard_plan_with(width, kpis, s, MAIN_SPAN, KPI_MAX)
}

/// Come [`dashboard_plan`] con la regione principale su `main_span` colonne di 12 (1..=11, di partenza 8) e al più
/// `kpi_max` tile KPI per riga (di partenza 4).
pub fn dashboard_plan_with(width: Pixels, kpis: usize, s: &Shape, main_span: u16, kpi_max: u16) -> DashPlan {
    plan(width, kpis, s, main_span, kpi_max, true)
}

/// Come [`dashboard_plan_with`]; con `has_aside` falso la regione principale occupa tutte le 12 colonne.
pub fn dashboard_plan_aside(width: Pixels, kpis: usize, s: &Shape, main_span: u16, kpi_max: u16, has_aside: bool) -> DashPlan {
    plan(width, kpis, s, main_span, kpi_max, has_aside)
}

fn plan(width: Pixels, kpis: usize, s: &Shape, main_span: u16, kpi_max: u16, has_aside: bool) -> DashPlan {
    let main_span = if has_aside { main_span.clamp(1, Span::COLUMNS - 1) } else { Span::COLUMNS };
    let width = if f32::from(width).is_finite() { width.max(Pixels::ZERO) } else { Pixels::ZERO };
    let beside = breakpoint(width, s) >= Breakpoint::Xl;
    let (main_w, _) = if beside && has_aside { region_widths(width, s.gutter, main_span) } else { (width, width) };
    let cols = |w: Pixels| if w >= s.bp_md { 2 } else { 1 };
    let fit = (f32::from(main_w + s.gutter) / (KPI_MIN_W + f32::from(s.gutter))).floor() as usize;
    let n = kpis.max(1);
    let want = fit.clamp(1, usize::from(kpi_max.max(1))).min(n) as u16;
    // Nessuna tile sola in fondo: fra i numeri che entrano si preferisce un divisore dei KPI (4 su 3 posti → 2 + 2);
    // senza divisori, il più grande che non lascia un resto di 1 (5 su 4 posti → 3 + 2, 7 → 4 + 3).
    let even = FIT
        .into_iter()
        .find(|c| *c <= want && *c > 1 && n.is_multiple_of(usize::from(*c)))
        .or_else(|| FIT.into_iter().find(|c| *c <= want && *c > 1 && n % usize::from(*c) != 1));
    DashPlan {
        aside_beside: beside && has_aside,
        main_cols: cols(main_w),
        aside_cols: if beside { 1 } else { cols(width) },
        kpi_cols: even.or_else(|| FIT.into_iter().find(|c| *c <= want)).unwrap_or(1),
    }
}

/// Sezione di una dashboard: card con titolo, azione a destra e contenuto. Una sezione `full()` occupa tutta la riga
/// della sua regione (grafico largo); le altre si affiancano a coppie quando c'è spazio.
pub struct DashSection {
    title: SharedString,
    eyebrow: Option<SharedString>,
    action: Option<AnyElement>,
    full: bool,
    children: Vec<AnyElement>,
}

impl DashSection {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self { title: title.into(), eyebrow: None, action: None, full: false, children: Vec::new() }
    }

    pub fn eyebrow(mut self, e: impl Into<SharedString>) -> Self {
        self.eyebrow = Some(e.into());
        self
    }

    /// Elemento a destra dell'intestazione: un `Pill`, un `Button` ghost.
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.action = Some(a.into_any_element());
        self
    }

    /// Occupa tutta la riga della regione.
    pub fn full(mut self) -> Self {
        self.full = true;
        self
    }

    fn card(self, gap: Pixels) -> impl IntoElement {
        let mut head = SectionHeader::new(self.title);
        head = match self.eyebrow {
            Some(e) => head.eyebrow(e),
            None => head,
        };
        if let Some(a) = self.action {
            head = head.action(a);
        }
        Card::new().h_full().gap(gap).child(head).children(self.children)
    }
}

impl ParentElement for DashSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Griglia a 12 colonne con celle `(span, contenuto)`. Gli span sono già calcolati dal piano, quindi nessuna misura.
fn grid(gap: Pixels, cells: impl IntoIterator<Item = (u16, AnyElement)>) -> Div {
    div().w_full().grid().grid_cols(Span::COLUMNS).gap(gap).children(cells.into_iter().map(|(n, c)| div().col_span(n).min_w_0().flex().flex_col().child(c)))
}

fn sections(gap: Pixels, cols: u16, items: Vec<DashSection>) -> Div {
    let each = Span::COLUMNS / cols;
    grid(gap, items.into_iter().map(|s| (if s.full { Span::COLUMNS } else { each }, s.card(gap).into_any_element())))
}

/// Pagina di sintesi: `Dashboard::new("oggi").hero(..).kpis([..]).main([..]).aside([..])`. Il contenuto è dell'app;
/// colonne, spazi, card e aura sono del modulo.
#[derive(IntoElement)]
pub struct Dashboard {
    id: ElementId,
    hero: Option<AnyElement>,
    kpis: Vec<MetricTile>,
    main: Vec<DashSection>,
    aside: Vec<DashSection>,
    main_span: u16,
    kpi_max: u16,
    kpis_in_hero: bool,
}

impl Dashboard {
    /// `id` distingue più dashboard nella stessa vista (la larghezza misurata è per id).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), hero: None, kpis: Vec::new(), main: Vec::new(), aside: Vec::new(), main_span: MAIN_SPAN, kpi_max: KPI_MAX, kpis_in_hero: false }
    }

    /// Banner d'apertura: in una card con aura d'accento, in cima alla regione principale.
    pub fn hero(mut self, h: impl IntoElement) -> Self {
        self.hero = Some(h.into_any_element());
        self
    }

    pub fn kpis(mut self, tiles: impl IntoIterator<Item = MetricTile>) -> Self {
        self.kpis.extend(tiles);
        self
    }

    /// I KPI stanno dentro la card dell'hero, sotto il suo contenuto (testata di dettaglio con statistiche), invece
    /// che sotto la card. Senza `.hero(..)` non cambia nulla.
    pub fn kpis_in_hero(mut self) -> Self {
        self.kpis_in_hero = true;
        self
    }

    /// Sezioni della regione principale, sotto hero e KPI.
    pub fn main(mut self, items: impl IntoIterator<Item = DashSection>) -> Self {
        self.main.extend(items);
        self
    }

    /// Colonne (su 12) della regione principale quando la laterale le sta accanto; il resto va alla laterale. Di
    /// partenza 8.
    pub fn split(mut self, main_span: u16) -> Self {
        self.main_span = main_span.clamp(1, Span::COLUMNS - 1);
        self
    }

    /// Tile KPI per riga al massimo (di partenza 4).
    pub fn kpi_max(mut self, n: u16) -> Self {
        self.kpi_max = n.max(1);
        self
    }

    /// Sezioni della regione laterale: accanto alla principale da `bp_xl`, altrimenti sotto.
    pub fn aside(mut self, items: impl IntoIterator<Item = DashSection>) -> Self {
        self.aside.extend(items);
        self
    }
}

impl RenderOnce for Dashboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Senza aside il piano usa tutta la larghezza (`dashboard_plan_aside`): niente colonna laterale vuota.
        let s = Kosmos::get(cx).theme.shape;
        let fallback = available_width(window, cx);
        let (width, sonda) = container_width(&self.id, window, cx, fallback);
        let has_aside = !self.aside.is_empty();
        let plan = dashboard_plan_aside(width, self.kpis.len(), &s, self.main_span, self.kpi_max, has_aside);
        let gap = s.gutter;
        let mut main = div().flex().flex_col().gap(gap).min_w_0();
        let in_hero = self.kpis_in_hero && self.hero.is_some();
        let kpi_grid = (!self.kpis.is_empty()).then(|| {
            let base = SharedString::from(format!("{:?}-kpi", self.id));
            div().grid().grid_cols(plan.kpi_cols).gap(gap).children(self.kpis.into_iter().enumerate().map(|(i, t)| {
                Stagger::new(base.clone(), i).w_full().flex().flex_col().child(t.w_full().flex_1())
            }))
        });
        let (inner, outer) = if in_hero { (kpi_grid, None) } else { (None, kpi_grid) };
        if let Some(h) = self.hero {
            let content = div().flex().flex_col().gap(gap).child(h).children(inner);
            main = main.child(Card::new().aura(CardAura::Accent).elevation(Elevation::AccentGlow).padding(s.r_xl).child(content));
        }
        main = main.children(outer);
        main = main.when(!self.main.is_empty(), |d| d.child(sections(gap, plan.main_cols, self.main)));
        let aside = (!self.aside.is_empty()).then(|| sections(gap, plan.aside_cols, self.aside));
        let body = if plan.aside_beside {
            grid(gap, [(self.main_span, main.into_any_element())].into_iter().chain(aside.map(|a| (Span::COLUMNS - self.main_span, a.into_any_element()))))
        } else {
            div().flex().flex_col().gap(gap).child(main).children(aside)
        };
        div().relative().w_full().child(sonda).child(body)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::{Dashboard, DashPlan, dashboard_plan, dashboard_plan_aside, dashboard_plan_with, region_widths};
    use crate::presets;

    fn at(w: f32, kpis: usize) -> DashPlan {
        dashboard_plan(px(w), kpis, &presets::athena().shape)
    }

    #[test]
    fn three_two_one_columns_follow_the_container() {
        assert_eq!(at(1150., 4).columns(), 3);
        assert_eq!(at(960., 4).columns(), 3);
        assert_eq!(at(940., 4).columns(), 2);
        assert_eq!(at(735., 4).columns(), 2);
        assert_eq!(at(560., 4).columns(), 2);
        assert_eq!(at(500., 4).columns(), 1);
        assert_eq!(at(0., 4).columns(), 1);
    }

    #[test]
    fn aside_sits_beside_only_when_wide_and_goes_below_in_two_columns() {
        let wide = at(1150., 4);
        assert!(wide.aside_beside);
        assert_eq!((wide.main_cols, wide.aside_cols), (2, 1));
        let mid = at(800., 4);
        assert!(!mid.aside_beside);
        assert_eq!((mid.main_cols, mid.aside_cols), (2, 2));
        let narrow = at(420., 4);
        assert_eq!((narrow.main_cols, narrow.aside_cols), (1, 1));
    }

    #[test]
    fn kpi_columns_fit_the_main_region_and_divide_twelve() {
        assert_eq!(at(1150., 4).kpi_cols, 4);
        assert_eq!(at(735., 4).kpi_cols, 4);
        assert_eq!(at(560., 4).kpi_cols, 2); // 3 posti: 2 + 2, non 3 + 1
        assert_eq!(at(560., 6).kpi_cols, 3);
        assert_eq!(at(560., 5).kpi_cols, 3);
        assert_eq!(at(420., 4).kpi_cols, 2);
        assert_eq!(at(300., 4).kpi_cols, 1);
        assert_eq!(at(1150., 2).kpi_cols, 2);
        assert_eq!(at(1150., 5).kpi_cols, 3); // 4 posti: 3 + 2, non 4 + 1
        assert_eq!(at(1150., 0).kpi_cols, 1);
        for w in (0..2000).step_by(37) {
            for n in 0..9 {
                assert_eq!(12 % at(w as f32, n).kpi_cols, 0);
            }
        }
    }

    #[test]
    fn without_aside_the_main_region_takes_all_columns() {
        for th in [presets::athena(), presets::riftgate_mono()] {
            let s = th.shape;
            let with = dashboard_plan_aside(px(1150.), 5, &s, 8, 5, true);
            let without = dashboard_plan_aside(px(1150.), 5, &s, 8, 5, false);
            assert!(with.aside_beside && !without.aside_beside);
            assert!(without.kpi_cols > with.kpi_cols, "{} vs {}", without.kpi_cols, with.kpi_cols);
            assert_eq!(without.main_cols, 2);
        }
    }

    #[test]
    fn kpis_in_hero_is_off_by_default_and_opt_in() {
        assert!(!Dashboard::new("d").kpis_in_hero);
        assert!(Dashboard::new("d").kpis_in_hero().kpis_in_hero);
    }

    #[test]
    fn five_kpis_fit_one_row_when_the_dashboard_allows_five() {
        let s = presets::athena().shape;
        assert_eq!(dashboard_plan_with(px(2000.), 5, &s, 8, 5).kpi_cols, 5);
        assert!(dashboard_plan(px(2000.), 5, &s).kpi_cols <= 4, "di serie al massimo 4");
    }

    #[test]
    fn four_kpis_share_one_row_in_a_1280_window_with_the_rail() {
        for th in [presets::athena(), presets::riftgate_mono()] {
            let s = th.shape;
            let w = crate::modules::layout::content_width(px(1280.), s.rail_w, s.page_pad, s.content_max_w);
            let plan = dashboard_plan(w, 4, &s);
            assert!(plan.aside_beside);
            assert_eq!(plan.kpi_cols, 4, "contenitore {w:?}");
        }
    }

    #[test]
    fn plan_is_the_same_for_the_mono_preset() {
        let (a, m) = (presets::athena().shape, presets::riftgate_mono().shape);
        for w in [0., 400., 560., 760., 960., 1400.] {
            assert_eq!(dashboard_plan(px(w), 4, &a), dashboard_plan(px(w), 4, &m));
        }
    }

    #[test]
    fn regions_split_eight_and_four_with_the_gutter() {
        let (m, a) = region_widths(px(1200.), px(16.), 8);
        assert!((f32::from(m + a) + 16. - 1200.).abs() < 0.01);
        assert!(m > a * 1.9);
    }

    #[test]
    fn split_and_kpi_max_change_the_plan_and_defaults_do_not() {
        let s = presets::athena().shape;
        for w in [0., 420., 560., 800., 1150., 1600.] {
            for n in 0..9 {
                assert_eq!(dashboard_plan(px(w), n, &s), dashboard_plan_with(px(w), n, &s, 8, 4));
            }
        }
        // Più KPI per riga quando il contenitore li regge.
        assert_eq!(dashboard_plan_with(px(1600.), 6, &s, 8, 6).kpi_cols, 6);
        assert_eq!(dashboard_plan_with(px(1600.), 6, &s, 8, 4).kpi_cols, 3);
    }

    #[test]
    fn kpis_without_divisors_never_leave_a_lone_tile() {
        let s = presets::athena().shape;
        let cols = |n, max| dashboard_plan_with(px(1600.), n, &s, 8, max).kpi_cols;
        assert_eq!(cols(5, 4), 3, "5 su 4 posti: 3 + 2, non 4 + 1");
        assert_eq!(cols(7, 4), 4, "7 su 4 posti: 4 + 3");
        assert_eq!(cols(4, 3), 2, "4 su 3 posti: 2 + 2");
        assert_eq!(cols(6, 4), 3, "6 su 4 posti: divisore, invariato");
    }

    #[test]
    fn narrower_main_region_leaves_less_room() {
        let s = presets::athena().shape;
        // Una regione principale più stretta lascia meno spazio alle tile.
        assert!(dashboard_plan_with(px(1150.), 4, &s, 4, 4).kpi_cols < dashboard_plan(px(1150.), 4, &s).kpi_cols);
        let (m, a) = region_widths(px(1200.), px(16.), 6);
        assert!((f32::from(m - a)).abs() < 0.01);
    }

    #[test]
    fn degenerate_widths_give_one_column() {
        assert_eq!(at(f32::NAN, 4).columns(), 1);
        assert_eq!(at(-5., 4).columns(), 1);
    }
}
