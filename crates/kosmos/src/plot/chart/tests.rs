use super::bars::{BarChart, Bars};
use super::rounds::{Donut, Gauge, RadialBar, Ring, Slice};
use super::{AreaChart, LineChart, Series};
use crate::{Labels, Palette};

fn pal() -> Palette {
    crate::presets::athena().dark
}
use super::round::Form;

fn s(name: &str, ys: &[f64]) -> Series {
    Series::new(name, (0..ys.len()).map(|i| i as f64).collect::<Vec<_>>(), ys.to_vec())
}

#[test]
fn area_domain_starts_at_zero_line_follows_data() {
    let a = AreaChart::new().series(vec![s("a", &[38., 90.])]);
    assert_eq!(a.view, Some(((0., 1.), (0., 100.))));
    let l = LineChart::new().series(vec![s("a", &[38., 118.])]);
    let (_, (lo, hi)) = l.view.unwrap();
    assert!(lo <= 38. && lo > 0. && hi >= 118., "{lo} {hi}");
    assert!(l.y_step.is_some());
}

#[test]
fn fixed_y_domain_wins_over_data() {
    let c = AreaChart::new().series(vec![s("a", &[3., 4.])]).y_domain(0., 100.);
    assert_eq!(c.view.unwrap().1, (0., 100.));
    assert_eq!(c.y_step, None);
}

#[test]
fn hidden_series_leave_the_domain() {
    let mut c = LineChart::new().series(vec![s("a", &[0., 10.]), s("b", &[0., 1000.])]);
    assert!(c.view.unwrap().1.1 >= 1000.);
    c.hidden[1] = true;
    c.recompute();
    assert!(c.view.unwrap().1.1 <= 20., "{:?}", c.view);
    c.hidden[0] = true;
    c.recompute();
    assert!(c.view.is_some(), "senza serie visibili resta il dominio di prima");
}

#[test]
fn empty_chart_has_no_view() {
    assert_eq!(AreaChart::new().series(Vec::new()).view, None);
    assert_eq!(AreaChart::new().series(vec![s("a", &[])]).view, None);
}

#[test]
fn bar_domain_includes_zero_and_follows_stacking() {
    let g = BarChart::new().categories(["a", "b"]).series(vec![Bars::new("x", vec![30., 40.]), Bars::new("y", vec![50., 10.])]);
    assert_eq!(g.view.unwrap().0.1, 60., "affiancate: il massimo singolo");
    let s = BarChart::new().categories(["a", "b"]).stacked().series(vec![Bars::new("x", vec![30., 40.]), Bars::new("y", vec![50., 10.])]);
    assert_eq!(s.view.unwrap().0, (0., 80.), "impilate: il totale più alto, 80");
    let mut h = s;
    h.hidden[1] = true;
    h.recompute();
    assert_eq!(h.view.unwrap().0.1, 40.);
    assert_eq!(BarChart::new().categories(["a"]).series(vec![Bars::new("x", vec![0.])]).view.unwrap().0, (0., 1.));
    assert!(BarChart::new().is_empty() && BarChart::new().categories(["a"]).is_empty());
}

#[test]
fn bar_rects_are_cached_per_visible_series_and_skip_zero() {
    use gpui_kit::{point, px, size, Bounds};
    let mut c = BarChart::new().categories(["a", "b"]).series(vec![Bars::new("x", vec![30., 0.]), Bars::new("y", vec![5., 10.])]);
    let b = Bounds::new(point(px(0.), px(0.)), size(px(200.), px(100.)));
    let vs = c.value_scale(b).unwrap();
    c.rebuild(b, &vs);
    let cache = c.cache.as_ref().unwrap();
    assert_eq!(cache.bars.len(), 3, "il valore zero non ha barra");
    let key = cache.key;
    c.rebuild(b, &vs);
    assert_eq!(c.cache.as_ref().unwrap().key, key);
    let x = &c.cache.as_ref().unwrap().bars;
    assert!(x[0].rect.x < x[2].rect.x && x[0].rect.h > x[1].rect.h);
}

#[test]
fn donut_hides_slices_and_reports_share() {
    let d = Donut::new().slices(vec![Slice::new("a", 30.), Slice::new("b", 10.)]);
    let p = pal();
    let arcs = d.data.arcs(&[false, false], 100., &p);
    assert_eq!(arcs.len(), 2);
    let hid = d.data.arcs(&[false, true], 100., &p);
    assert!(hid[1].span.0 == hid[1].span.1, "la fetta spenta non ha arco");
    let (_, rows) = d.data.tip(0, &[false, false], &p, &Labels::italian()).unwrap();
    assert_eq!(rows[1].2, "75 %");
    assert!(Donut::new().data.is_empty() && Donut::new().slices(vec![Slice::new("a", 0.)]).data.is_empty());
}

#[test]
fn radial_has_track_soft_and_value_per_ring() {
    let r = RadialBar::new().rings(vec![Ring::new("A", 52., 94.).soft(81.), Ring::new("B", 10., 20.)]);
    let arcs = r.data.arcs(&[false, true], 80., &pal());
    assert_eq!(arcs.len(), 4, "A: binario+chiaro+valore; B spenta: solo binario");
    assert!(arcs[0].r_out > arcs[3].r_out);
    let (_, rows) = r.data.tip(0, &[false, false], &pal(), &Labels::italian()).unwrap();
    assert_eq!(rows[0].2, "52 di 94");
}

#[test]
fn gauge_unknown_value_draws_only_the_track() {
    let known = Gauge::new(72.).target(90.).caption("Padronanza");
    assert_eq!(known.data.arcs(&[], 80., &pal()).len(), 3);
    assert_eq!(known.data.centre(&Labels::italian()).unwrap(), ("72".into(), "Padronanza".into()));
    let unknown = Gauge::new(f64::NAN);
    assert_eq!(unknown.data.arcs(&[], 80., &pal()).len(), 1);
    assert_eq!(unknown.data.centre(&Labels::italian()).unwrap().0, "—");
}

#[test]
fn imposed_y_step_wins_over_the_derived_and_the_fixed_domain() {
    let c = AreaChart::new().series(vec![s("a", &[3., 4.])]).y_domain(0., 100.).y_step(25.);
    assert_eq!(c.y_step, Some(25.));
    let c = AreaChart::new().y_step(25.).series(vec![s("a", &[38., 90.])]);
    assert_eq!(c.y_step, Some(25.));
    assert_eq!(AreaChart::new().y_step(0.).y_step_set, None, "passo nullo = ignorato");
}

#[test]
fn reference_line_does_not_take_width_from_vertical_bars() {
    use super::bars::margins;
    assert_eq!(margins(true, true, false), margins(true, false, false));
    assert_eq!(margins(true, false, false).3, 28.);
}

#[test]
fn reference_name_moves_left_when_the_last_bar_is_tallest() {
    use super::bars_marks::reference_side;
    use crate::plot::render::Align;
    let side = |tops: Vec<(f32, f32, usize)>| reference_side(500., 8, 11., tops.into_iter());
    // ultima barra alta quanto l'area: il nome passa a sinistra
    assert!(matches!(side(vec![(30., 40., 2), (470., 0., 2)]), Align::Left));
    // ultima barra bassa: resta a destra
    assert!(matches!(side(vec![(30., 40., 2), (470., 90., 2)]), Align::Right));
    // alte sia la prima sia l'ultima: resta a destra
    assert!(matches!(side(vec![(30., 0., 2), (470., 0., 2)]), Align::Right));
}

#[test]
fn reference_name_is_pulled_toward_the_text_colour() {
    use super::bars_marks::reference_text;
    let p = crate::presets::athena().light;
    let (amber, fg) = (p.highlight, p.fg);
    let t = reference_text(amber, fg);
    assert!(t.l < amber.l && t.l > fg.l, "piu scuro dell'ambra, non ancora fg");
}

#[test]
fn highlight_band_stays_inside_the_frame() {
    use super::bars::margins;
    use super::bars_marks::band_extent;
    for sub in [false, true] {
        let (up, extra) = band_extent(sub);
        let (_, _, top, bottom) = margins(true, false, sub);
        assert!(up <= top, "la banda non esce sopra");
        assert!(extra <= bottom + 8. - 4., "la banda finisce prima del bordo");
    }
}

#[test]
fn x_ticks_leave_room_for_the_end_label() {
    use super::axes::x_ticks;
    assert_eq!(x_ticks((0., 56.), 560., Some(14.), 0.), vec![0., 14., 28., 42., 56.]);
    assert_eq!(x_ticks((0., 56.), 560., Some(14.), 44.), vec![0., 14., 28., 42.]);
    // 6 giorni = 60 px dal bordo: resta; 3 giorni = 30 px: cade.
    assert_eq!(x_ticks((0., 56.), 560., Some(10.), 44.), vec![0., 10., 20., 30., 40., 50.]);
    assert_eq!(x_ticks((0., 56.), 560., Some(53.), 44.), vec![0.]);
}

#[test]
fn many_series_get_lighter_fills() {
    use super::fill_alpha;
    assert_eq!(fill_alpha(1), fill_alpha(2));
    let (t3, b3) = fill_alpha(3);
    let (t4, _) = fill_alpha(4);
    assert!(t3 < fill_alpha(2).0 && t4 < t3 && b3 == 0.);
}

#[test]
fn custom_end_labels_get_category_and_end_and_default_is_the_value() {
    let series = || vec![Bars::new("g", vec![85., 40.]), Bars::new("s", vec![15., 10.])];
    let c = BarChart::new().categories(["a", "b"]).stacked().series(series()).value_labels_with(|c, e| format!("{c}:{e}"));
    assert_eq!(c.end_labels('.'), [(100., "0:100".to_string()), (50., "1:50".to_string())]);
    let d = BarChart::new().categories(["a", "b"]).stacked().series(series()).value_labels();
    assert_eq!(d.end_labels('.').iter().map(|(e, _)| *e).collect::<Vec<_>>(), [100., 50.]);
}

#[test]
fn height_is_a_token_extent() {
    assert!(LineChart::new().height.is_none());
    assert!(matches!(LineChart::new().height(crate::Extent::Units(60)).height, Some(crate::Extent::Units(60))));
}

#[test]
fn gaps_and_time_axis_are_opt_in() {
    let n = f64::NAN;
    let c = LineChart::new().series(vec![s("a", &[1., n, n, 4.])]).gaps().x_time();
    assert!(c.gaps && c.x_time);
    assert_eq!(c.x_text(3660., None, ','), "01:01");
    assert_eq!(super::gaps::gap_spans(&c.series[0].xs, &c.series[0].ys), vec![(0., 3.)]);
    assert!(!LineChart::new().gaps);
}

#[test]
fn unmeasured_parts_are_marked_outside_the_bar() {
    let n = f64::NAN;
    let series = || vec![Bars::new("a", vec![60.]), Bars::new("b", vec![n]), Bars::new("c", vec![40.])];
    let c = BarChart::new().categories(["t"]).stacked().series(series()).unmeasured();
    assert_eq!(c.legend_name(1), "b —");
    assert_eq!(c.legend_name(0), "a");
    let st = super::bars_geom::stack(&[&[60.], &[n], &[40.]], &[], super::bars_geom::Mode::Stacked);
    assert_eq!(st[1][0], (60., 60.), "nessun tratto nella barra");
    let d = BarChart::new().categories(["t"]).stacked().series(series());
    assert_eq!(d.legend_name(1), "b");
}

#[test]
fn bar_values_beyond_the_categories_do_not_set_the_scale() {
    use super::bars::{BarChart, Bars};
    let c = BarChart::new().categories(["a", "b"]).series(vec![Bars::new("x", vec![3., 4., 1000.])]);
    assert_eq!(c.view.map(|v| v.0), Some((0., 4.)));
    let c = BarChart::new().series(vec![Bars::new("x", vec![3., 4., 1000.])]).categories(["a", "b"]).stacked();
    assert_eq!(c.view.map(|v| v.0), Some((0., 4.)), "anche con le categorie date dopo");
}

#[test]
fn zero_unknown_and_missing_bar_values_keep_a_usable_domain() {
    use super::bars::{BarChart, Bars};
    for values in [vec![], vec![0.], vec![f64::NAN], vec![f64::INFINITY]] {
        let c = BarChart::new().categories(["a", "b", "c"]).series(vec![Bars::new("x", values.clone())]);
        assert_eq!(c.view.map(|v| v.0), Some((0., 1.)), "{values:?}");
    }
}
