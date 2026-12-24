//! Le cache dei grafici seguono l'ambiente (lingua, scala del testo), non solo i dati e le dimensioni.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, IntoElement, Modifiers, MouseButton, Window, div, point, Render, TestAppContext, VisualTestContext, px, size};

use super::{LineChart, Series};
use crate::{Labels, Plot, PlotState, install, presets, set_accessibility, set_labels};

/// Finestra 600×400 con `view` come radice, già disegnata.
pub(super) fn open<V: Render>(cx: &mut TestAppContext, view: V) -> (Entity<V>, VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
        set_labels(Labels::italian(), cx);
    });
    let window = cx.add_window(move |_, _| view);
    let root = window.root(cx).expect("radice");
    let mut v = VisualTestContext::from_window(window.into(), cx);
    v.simulate_resize(size(px(600.), px(400.)));
    redraw(&mut v);
    (root, v)
}

pub(super) fn redraw(v: &mut VisualTestContext) {
    v.update(|w, _| w.refresh());
    v.run_until_parked();
}

pub(super) fn english(v: &mut VisualTestContext) {
    v.update(|_, cx| set_labels(Labels::english(), cx));
    redraw(v);
}

#[gpui_kit::test]
fn end_labels_follow_language_and_text_scale(cx: &mut TestAppContext) {
    let (c, mut v) = open(cx, LineChart::new().series(vec![Series::new("a", vec![0., 1.], vec![1., 38.5])]).end_labels());
    let ends = |v: &VisualTestContext| c.read_with(v, |c, _| c.ends.as_ref().map(|e| (e.labels[0].1.to_string(), e.margin_r)).expect("fine"));
    let before = ends(&v);
    assert!(before.0.contains(','), "{before:?}");
    english(&mut v);
    assert_eq!(ends(&v).0, before.0.replace(',', "."));
    v.update(|_, cx| set_accessibility(false, 3., cx));
    redraw(&mut v);
    assert!(ends(&v).1 > before.1, "{:?} {before:?}", ends(&v));
}

/// `Plot` in una vista che conta i suoi disegni.
struct Counted(Entity<PlotState>, Rc<Cell<usize>>);

impl Render for Counted {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.1.set(self.1.get() + 1);
        div().size_full().child(Plot::new(&self.0))
    }
}

#[gpui_kit::test]
fn plot_redraws_only_when_the_pointer_changes_something(cx: &mut TestAppContext) {
    let n = Rc::new(Cell::new(0));
    let st = cx.new(|_| {
        let mut s = PlotState::default();
        s.set_series(vec![Series::new("a", vec![0., 1.], vec![0., 0.])]);
        s
    });
    let (_, mut v) = open(cx, Counted(st.clone(), n.clone()));
    let mut moves = |to: [(f32, f32); 3], button: Option<MouseButton>| {
        n.set(0);
        for (x, y) in to {
            v.simulate_mouse_move(point(px(x), px(y)), button, Modifiers::default());
            v.run_until_parked();
        }
        n.get()
    };
    let far = [(300., 40.), (310., 40.), (320., 40.)];
    moves(far, None);
    assert_eq!(moves(far, None), 0, "lontano dai punti non cambia nulla");
    let area = st.read_with(cx, |s, _| s.plot_bounds.expect("disegnato"));
    let mut v = moves;
    let near = (f32::from(area.right()) - 2., f32::from(area.center().y));
    assert_eq!(v([near, near, near], None), 1, "sullo stesso punto un disegno solo");
}

/// Dati cambiati a puntatore fermo: basta il `notify` dell'app.
#[gpui_kit::test]
fn plot_redraws_when_the_data_change_under_a_still_pointer(cx: &mut TestAppContext) {
    let n = Rc::new(Cell::new(0));
    let st = cx.new(|_| PlotState::default());
    let (_, mut v) = open(cx, Counted(st.clone(), n.clone()));
    v.simulate_mouse_move(point(px(300.), px(100.)), None, Modifiers::default());
    v.run_until_parked();
    n.set(0);
    st.update(&mut v, |s, cx| {
        s.set_series(vec![Series::new("a", vec![0., 1.], vec![0., 1.])]);
        cx.notify();
    });
    v.run_until_parked();
    assert!(n.get() > 0);
}

/// Dati e intervalli che un'app può davvero passare: nessun panico, con ogni stile e tratteggio.
#[gpui_kit::test]
fn plot_survives_non_finite_data_and_degenerate_ranges(cx: &mut TestAppContext) {
    use super::super::SeriesStyle;
    let st = cx.new(|_| PlotState::default());
    let (_, mut v) = open(cx, Counted(st.clone(), Rc::default()));
    let (nan, inf) = (f64::NAN, f64::INFINITY);
    let data: Vec<(&str, Vec<f64>, Vec<f64>)> = vec![
        ("vuota", vec![], vec![]),
        ("un punto", vec![1.], vec![1.]),
        ("y nan", vec![0., 1., 2.], vec![0., nan, 2.]),
        ("y inf", vec![0., 1., 2.], vec![0., inf, -inf]),
        ("x nan", vec![0., nan, 2.], vec![0., 1., 2.]),
        ("x inf", vec![-inf, 1., inf], vec![0., 1., 2.]),
        ("enormi", vec![-1e308, 0., 1e308], vec![-1e308, 0., 1e308]),
        ("minimi", vec![0., 5e-324], vec![0., 5e-324]),
    ];
    let ranges = [None, Some(((0., 1.), (0., 1.))), Some(((1., 1.), (2., 2.))), Some(((0., 1e-300), (0., 1e-300))), Some(((nan, 1.), (0., inf))), Some(((5., 1.), (3., -3.)))];
    for (_, xs, ys) in &data {
        for style in [SeriesStyle::Line, SeriesStyle::Step, SeriesStyle::Scatter] {
            for dashed in [false, true] {
                for r in ranges {
                    let mut s = Series::new("a", xs.clone(), ys.clone()).style(style);
                    s.dashed = dashed;
                    st.update(&mut v, |st, cx| {
                        *st = PlotState::default();
                        st.set_series(vec![s]);
                        if let Some((x, y)) = r {
                            st.set_ranges(x, y);
                        }
                        cx.notify();
                    });
                    v.run_until_parked();
                    v.simulate_mouse_move(point(px(301.), px(100.)), None, Modifiers::default());
                    v.simulate_mouse_move(point(px(300.), px(100.)), None, Modifiers::default());
                    v.run_until_parked();
                }
            }
        }
    }
}

/// Pendenze oltre `f32` (x quasi uguali, y fuori scala): i controlli di Bézier non sono finiti e si va di rette.
#[gpui_kit::test]
fn smooth_lines_survive_controls_beyond_f32(cx: &mut TestAppContext) {
    let chart = LineChart::new().series(vec![Series::new("a", vec![0., 1e-7, 1000.], vec![0., 1e300, 0.])]).y_domain(0., 1.);
    let (_, mut v) = open(cx, chart);
    redraw(&mut v);
}

type Draw = Box<dyn Fn(&mut gpui_kit::App) -> gpui_kit::AnyView>;

/// Gli altri grafici con gli stessi dati: vuoti, un punto, valori non finiti o enormi, col puntatore sopra.
#[gpui_kit::test]
fn every_chart_survives_unusual_data(cx: &mut TestAppContext) {
    use crate::{AreaChart, Band, BandChart, BarChart, Bars, Radar, RadarChart, SparkBars, SparkStrip, Sparkline};
    struct Swap(Option<gpui_kit::AnyView>);
    impl Render for Swap {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().children(self.0.clone())
        }
    }
    struct Still<E>(Box<dyn Fn() -> E>);
    impl<E: IntoElement + 'static> Render for Still<E> {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child((self.0)())
        }
    }
    let (root, mut v) = open(cx, Swap(None));
    let (nan, inf) = (f64::NAN, f64::INFINITY);
    let data: Vec<Vec<f64>> = vec![vec![], vec![1.], vec![2., 2.], vec![0., nan, 2.], vec![0., inf, -inf], vec![nan, nan], vec![-1e308, 0., 1e308], vec![0., 5e-324]];
    for ys in &data {
        for xs in [(0..ys.len()).map(|i| i as f64).collect::<Vec<_>>(), ys.clone()] {
            let (x, y) = (xs, ys.clone());
            let series = || vec![Series::new("a", x.clone(), y.clone())];
            let (l, a, m, z, u) = (series(), series(), series(), series(), series());
            let (b1, b2, b3) = (y.clone(), x.clone(), y.clone());
            let (y1, y2, x3, y3) = (y.clone(), y.clone(), x.clone(), y.clone());
            let [s1, s2, s3] = [(); 3].map(|()| std::sync::Arc::<[f64]>::from(y.clone()));
            let all: Vec<(&str, Draw)> = vec![
                ("linee", Box::new(move |cx| cx.new(|_| LineChart::new().series(l.clone()).end_labels()).into())),
                ("barre con riferimento ignoto", Box::new(move |cx| cx.new(|_| BarChart::new().series(vec![Bars::new("a", b1.clone())]).reference(nan, "obiettivo")).into())),
                ("banda con riferimento ignoto", Box::new(move |cx| cx.new(|_| BandChart::new().series(vec![Band::new("a", b2.clone(), b3.clone(), b3.clone(), b3.clone())]).reference(nan, "obiettivo")).into())),
                ("dominio minuscolo", Box::new(move |cx| cx.new(|_| LineChart::new().series(m.clone()).y_domain(0., 1e-300)).into())),
                ("dominio nullo", Box::new(move |cx| cx.new(|_| LineChart::new().series(z.clone()).y_domain(1., 1.)).into())),
                ("dominio ignoto", Box::new(move |cx| cx.new(|_| LineChart::new().series(u.clone()).y_domain(nan, 1.)).into())),
                ("area", Box::new(move |cx| cx.new(|_| AreaChart::new().series(a.clone())).into())),
                ("barre", Box::new(move |cx| cx.new(|_| BarChart::new().series(vec![Bars::new("a", y1.clone())])).into())),
                ("banda", Box::new(move |cx| cx.new(|_| BandChart::new().series(vec![Band::new("a", x3.clone(), y3.clone(), y3.clone(), y3.clone())])).into())),
                ("radar", Box::new(move |cx| cx.new(|_| RadarChart::new().series(vec![Radar::new("a", y2.clone())])).into())),
                ("sparkline", Box::new(move |cx| { let s = s1.clone(); cx.new(|_| Still(Box::new(move || Sparkline::new(s.clone())))).into() })),
                ("sparkbars", Box::new(move |cx| { let s = s2.clone(); cx.new(|_| Still(Box::new(move || SparkBars::new(s.clone())))).into() })),
                ("sparkstrip", Box::new(move |cx| { let s = s3.clone(); cx.new(|_| Still(Box::new(move || SparkStrip::new(s.clone())))).into() })),
            ];
            for (name, draw) in all {
                // Il caso in prova, mostrato solo se il test fallisce.
                println!("{name} x={x:?} y={ys:?}");
                let view = v.update(|_, cx| draw(cx));
                root.update(&mut v, |r, _| r.0 = Some(view));
                redraw(&mut v);
                for at in [(300., 200.), (301., 200.), (590., 10.)] {
                    v.simulate_mouse_move(point(px(at.0), px(at.1)), None, Modifiers::default());
                }
                redraw(&mut v);
            }
        }
    }
}
