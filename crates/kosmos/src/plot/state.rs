//! Stato di un grafico: serie, intervalli visibili, cursore e cache della decimazione.

use gpui_kit::{Bounds, Pixels, Point, SharedString};

use super::decimate::{Nearest, decimate_minmax, fit_ranges, nearest_point, pan_range, zoom_range};
use super::series::{MARGIN_BOTTOM, MARGIN_LEFT, MARGIN_RIGHT, MARGIN_TOP, Range, Series};
use super::svg::to_svg;
use crate::Palette;

/// Fattore di zoom per tacca di rotella (rotella in alto = ingrandisce).
const ZOOM_STEP: f64 = 0.9;
/// Raggio (pixel) entro cui il cursore dati aggancia un punto.
const SNAP_PX: f64 = 28.;

#[derive(Clone, Copy, PartialEq, Debug)]
struct CacheKey {
    x_range: Range,
    columns: usize,
    version: u64,
}

pub struct PlotState {
    series: Vec<Series>,
    hidden: Vec<bool>,
    pub(super) x_range: Range,
    pub(super) y_range: Range,
    pub(super) x_label: SharedString,
    pub(super) y_label: SharedString,
    pub(super) x_unit: Option<SharedString>,
    pub(super) y_unit: Option<SharedString>,
    /// Finché è vero l'intervallo segue i dati (zoom e pan lo spengono, il doppio clic lo riaccende).
    auto_fit: bool,
    version: u64,
    cache: Vec<Vec<(f64, f64)>>,
    cache_key: Option<CacheKey>,
    /// Area di tracciamento dell'ultimo fotogramma (coordinate finestra), per mappare i gesti.
    pub(super) plot_bounds: Option<Bounds<Pixels>>,
    pub(super) legend_hits: Vec<Bounds<Pixels>>,
    pub(super) hover: Option<Nearest>,
    last_mouse: Option<Point<Pixels>>,
}

impl PlotState {
    pub fn new() -> Self {
        Self {
            series: Vec::new(),
            hidden: Vec::new(),
            x_range: (0., 1.),
            y_range: (0., 1.),
            x_label: SharedString::default(),
            y_label: SharedString::default(),
            x_unit: None,
            y_unit: None,
            auto_fit: true,
            version: 0,
            cache: Vec::new(),
            cache_key: None,
            plot_bounds: None,
            legend_hits: Vec::new(),
            hover: None,
            last_mouse: None,
        }
    }

    /// Sostituisce le serie; l'intervallo si adatta ai dati solo se era ancora automatico.
    pub fn set_series(&mut self, series: Vec<Series>) {
        self.hidden.resize(series.len(), false);
        self.series = series;
        self.version += 1;
        self.hover = None;
        if self.auto_fit {
            self.fit();
        }
    }

    pub fn labels(&mut self, x: impl Into<SharedString>, y: impl Into<SharedString>) {
        (self.x_label, self.y_label) = (x.into(), y.into());
    }

    /// Unità degli assi, mostrate fra parentesi dopo l'etichetta e nel riquadro del cursore.
    pub fn units(&mut self, x: Option<SharedString>, y: Option<SharedString>) {
        (self.x_unit, self.y_unit) = (x, y);
    }

    pub fn series(&self) -> &[Series] {
        &self.series
    }

    pub fn hidden(&self) -> &[bool] {
        &self.hidden
    }

    pub fn ranges(&self) -> (Range, Range) {
        (self.x_range, self.y_range)
    }

    pub fn set_ranges(&mut self, x: Range, y: Range) {
        (self.x_range, self.y_range, self.auto_fit) = (x, y, false);
        self.hover = None;
    }

    /// Adatta l'intervallo ai dati delle serie visibili.
    pub fn fit(&mut self) {
        if let Some((x, y)) = fit_ranges(&self.series, &self.hidden, 0.06) {
            (self.x_range, self.y_range) = (x, y);
        }
        self.hover = None;
        self.auto_fit = true;
    }

    pub fn toggle_series(&mut self, i: usize) {
        if let Some(h) = self.hidden.get_mut(i) {
            *h = !*h;
            self.hover = None;
            if self.auto_fit {
                self.fit();
            }
        }
    }

    /// SVG del grafico con gli intervalli correnti.
    pub fn to_svg(&self, size: (f64, f64), palette: &Palette) -> String {
        let label = |l: &SharedString, u: &Option<SharedString>| match u {
            Some(u) if !l.is_empty() => format!("{l} [{u}]"),
            Some(u) => format!("[{u}]"),
            None => l.to_string(),
        };
        let (lx, ly) = (label(&self.x_label, &self.x_unit), label(&self.y_label, &self.y_unit));
        to_svg(&self.series, &self.hidden, self.ranges(), (&lx, &ly), size, palette)
    }

    fn per_pixel(&self, b: &Bounds<Pixels>) -> (f64, f64) {
        let (w, h) = (f64::from(b.size.width).max(1.), f64::from(b.size.height).max(1.));
        ((self.x_range.1 - self.x_range.0) / w, (self.y_range.1 - self.y_range.0) / h)
    }

    fn to_data(&self, b: &Bounds<Pixels>, pos: Point<Pixels>) -> (f64, f64) {
        let (px, py) = self.per_pixel(b);
        (self.x_range.0 + f64::from(pos.x - b.origin.x) * px, self.y_range.1 - f64::from(pos.y - b.origin.y) * py)
    }

    pub(super) fn zoom_at(&mut self, pos: Point<Pixels>, lines: f32, y_only: bool) {
        let Some(b) = self.plot_bounds else { return };
        if !b.contains(&pos) {
            return;
        }
        let factor = ZOOM_STEP.powf(f64::from(lines));
        let (cx, cy) = self.to_data(&b, pos);
        self.auto_fit = false;
        if !y_only {
            self.x_range = zoom_range(self.x_range, cx, factor);
        }
        self.y_range = zoom_range(self.y_range, cy, factor);
        self.hover = None;
    }

    pub(super) fn begin_drag(&mut self, pos: Point<Pixels>) {
        self.last_mouse = Some(pos);
    }

    pub(super) fn end_drag(&mut self) {
        self.last_mouse = None;
    }

    /// `true` se la vista è cambiata, come [`Self::hover_at`]: solo allora serve un disegno.
    pub(super) fn drag_to(&mut self, pos: Point<Pixels>) -> bool {
        // Senza `begin_drag` il tasto è stato premuto altrove (o sulla legenda): il trascinamento non è del grafico.
        let (Some(b), Some(prev)) = (self.plot_bounds, self.last_mouse) else { return false };
        self.last_mouse = Some(pos);
        let (px, py) = self.per_pixel(&b);
        self.auto_fit = false;
        self.x_range = pan_range(self.x_range, -f64::from(pos.x - prev.x) * px);
        self.y_range = pan_range(self.y_range, f64::from(pos.y - prev.y) * py);
        self.hover = None;
        true
    }

    pub(super) fn hover_at(&mut self, pos: Point<Pixels>) -> bool {
        let before = self.hover;
        self.hover = self.plot_bounds.filter(|b| b.contains(&pos)).and_then(|b| {
            nearest_point(&self.series, &self.hidden, self.to_data(&b, pos), self.per_pixel(&b), SNAP_PX)
        });
        self.hover != before
    }

    pub(super) fn legend_hit(&self, pos: Point<Pixels>) -> Option<usize> {
        self.legend_hits.iter().position(|b| b.contains(&pos))
    }

    /// Punti da disegnare per serie, ricalcolati solo se cambiano intervallo x, larghezza o dati.
    pub(super) fn ensure_cache(&mut self, columns: usize) {
        let key = CacheKey { x_range: self.x_range, columns, version: self.version };
        if self.cache_key != Some(key) {
            self.cache.clear();
            for s in &self.series {
                let n = s.len();
                self.cache.push(decimate_minmax(&s.xs[..n], &s.ys[..n], self.x_range, columns));
            }
            self.cache_key = Some(key);
        }
    }

    pub(super) fn cache(&self) -> &[Vec<(f64, f64)>] {
        &self.cache
    }
}

impl Default for PlotState {
    fn default() -> Self {
        Self::new()
    }
}

/// Area di tracciamento dentro il riquadro dell'elemento.
pub(super) fn plot_area(b: Bounds<Pixels>) -> Bounds<Pixels> {
    use gpui_kit::{point, px, size};
    let (w, h) = (b.size.width - px(MARGIN_LEFT + MARGIN_RIGHT), b.size.height - px(MARGIN_TOP + MARGIN_BOTTOM));
    Bounds::new(point(b.origin.x + px(MARGIN_LEFT), b.origin.y + px(MARGIN_TOP)), size(w.max(px(1.)), h.max(px(1.))))
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px, size};

    use super::*;

    fn state() -> PlotState {
        let mut s = PlotState::new();
        s.set_series(vec![Series::new("a", vec![0., 10.], vec![0., 100.])]);
        s.plot_bounds = Some(Bounds::new(point(px(0.), px(0.)), size(px(100.), px(100.))));
        s
    }

    #[test]
    fn set_series_fits_and_toggle_refits() {
        let mut s = state();
        assert_eq!(s.x_range, (0., 10.));
        s.set_series(vec![Series::new("a", vec![0., 10.], vec![0., 100.]), Series::new("b", vec![0., 50.], vec![0., 1.])]);
        assert_eq!(s.x_range, (0., 50.));
        s.toggle_series(1);
        assert_eq!(s.x_range, (0., 10.));
    }

    #[test]
    fn zoom_turns_off_auto_fit_and_double_click_restores() {
        let mut s = state();
        s.zoom_at(point(px(50.), px(50.)), 3., false);
        assert!(s.x_range.1 - s.x_range.0 < 10.);
        s.set_series(vec![Series::new("a", vec![0., 20.], vec![0., 1.])]);
        assert!(s.x_range.1 < 10., "il vincolo dell'utente resta");
        s.fit();
        assert_eq!(s.x_range, (0., 20.));
    }

    #[test]
    fn drag_pans_opposite_to_motion() {
        let mut s = state();
        s.begin_drag(point(px(50.), px(50.)));
        s.drag_to(point(px(60.), px(50.)));
        assert!((s.x_range.0 + 1.).abs() < 1e-9, "{:?}", s.x_range);
    }

    #[test]
    fn decimation_cache_reused_until_range_changes() {
        let mut s = state();
        s.ensure_cache(100);
        let a = s.cache()[0].as_ptr();
        s.ensure_cache(100);
        assert_eq!(s.cache()[0].as_ptr(), a, "stessa cache, nessun ricalcolo");
        let key = s.cache_key;
        s.zoom_at(point(px(50.), px(50.)), 1., false);
        s.ensure_cache(100);
        assert_ne!(s.cache_key, key);
    }

    #[test]
    fn hover_snaps_to_nearest_point() {
        let mut s = state();
        s.hover_at(point(px(98.), px(2.)));
        assert_eq!(s.hover.map(|n| n.index), Some(1));
        s.hover_at(point(px(50.), px(95.)));
        assert!(s.hover.is_none());
    }

    #[test]
    fn plot_area_subtracts_margins() {
        let a = plot_area(Bounds::new(point(px(0.), px(0.)), size(px(300.), px(200.))));
        assert_eq!(f32::from(a.size.width), 300. - MARGIN_LEFT - MARGIN_RIGHT);
    }

    #[test]
    fn a_drag_begun_elsewhere_never_pans() {
        let mut s = state();
        assert!(!s.drag_to(point(px(50.), px(50.))) && !s.drag_to(point(px(60.), px(50.))));
        assert_eq!(s.x_range, (0., 10.));
        assert!(s.auto_fit, "il trascinamento di un altro elemento non spegne l'adattamento");
    }

    #[test]
    fn ranges_set_by_the_app_drop_the_cursor() {
        let mut s = state();
        s.hover_at(point(px(98.), px(2.)));
        s.set_ranges((0., 1.), (0., 1.));
        assert!(s.hover.is_none(), "il punto agganciato non è più sotto il puntatore");
    }
}
