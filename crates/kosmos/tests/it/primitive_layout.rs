//! Primitive di layout (CONTRATTI §C2, A-02a): per ogni primitiva, passo e allineamento i rettangoli della primitiva e
//! dei suoi figli coincidono al pixel con quelli della catena `div` equivalente, nelle due densità.
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Bounds, Context, Div, IntoElement, Pixels, Render, SharedString, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::{Cluster, Cover, Extent, Frame, Inset, Items, Justify, Kosmos, Layer, Pin, Reel, Row, Scroll, Space, Spacer, Spacing, Stack, Theme, install, presets};

type Build = Box<dyn Fn(Vec<Div>, &Space) -> AnyElement>;

struct Case {
    name: String,
    w: f32,
    prim: Build,
    eq: Build,
}

fn case(name: impl Into<String>, w: f32, prim: impl Fn(Vec<Div>, &Space) -> AnyElement + 'static, eq: impl Fn(Vec<Div>, &Space) -> AnyElement + 'static) -> Case {
    Case { name: name.into(), w, prim: Box::new(prim), eq: Box::new(eq) }
}

struct Harness(Vec<Case>);

const KIDS: usize = 3;

fn kids(tag: &str) -> Vec<Div> {
    (0..KIDS)
        .map(|k| {
            let t = format!("{tag}c{k}");
            div().w(px(30. + 12. * k as f32)).h(px(10. + 6. * k as f32)).debug_selector(move || t)
        })
        .collect()
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sp = Kosmos::get(cx).theme.space;
        div().flex().flex_wrap().items_start().w(px(3800.)).children(self.0.iter().enumerate().flat_map(|(i, c)| {
            ["a", "b"].map(|s| {
                let tag = format!("{s}{i}");
                let inner = if s == "a" { (c.prim)(kids(&tag), &sp) } else { (c.eq)(kids(&tag), &sp) };
                let t = tag.clone();
                div().flex_none().w(px(c.w)).h(px(110.)).debug_selector(move || t).child(inner)
            })
        }))
    }
}

fn s(sp: &Space, x: Spacing) -> Pixels {
    sp.at(x)
}

fn items_div(d: Div, a: Items) -> Div {
    match a {
        Items::Start => d.items_start(),
        Items::Center => d.items_center(),
        Items::End => d.items_end(),
        Items::Stretch => d.items_stretch(),
    }
}

fn justify_div(d: Div, j: Justify) -> Div {
    match j {
        Justify::Start => d.justify_start(),
        Justify::Center => d.justify_center(),
        Justify::End => d.justify_end(),
        Justify::Between => d.justify_between(),
    }
}

const ITEMS: [Items; 4] = [Items::Start, Items::Center, Items::End, Items::Stretch];
const JUSTIFY: [Justify; 4] = [Justify::Start, Justify::Center, Justify::End, Justify::Between];

fn flex_cases() -> Vec<Case> {
    let mut v = vec![
        case("Row::new", 400., |k, _| Row::new().children(k).into_any_element(), |k, _| div().flex().children(k).into_any_element()),
        case("Stack::new", 400., |k, _| Stack::new().children(k).into_any_element(), |k, _| div().flex().flex_col().w_full().gap(px(16.)).children(k).into_any_element()),
        case("Stack::hug", 400., |k, _| Stack::new().hug().children(k).into_any_element(), |k, _| div().flex().flex_col().gap(px(16.)).children(k).into_any_element()),
        case("Cluster::new", 110., |k, _| Cluster::new().children(k).into_any_element(), |k, _| {
            div().flex().flex_row().flex_wrap().items_center().gap(px(8.)).children(k).into_any_element()
        }),
    ];
    for g in Spacing::ALL {
        for a in ITEMS {
            v.push(case(
                format!("Row gap {g:?} items {a:?}"),
                400.,
                move |k, _| Row::new().gap(g).items(a).children(k).into_any_element(),
                move |k, sp| items_div(div().flex().gap(s(sp, g)), a).children(k).into_any_element(),
            ));
            v.push(case(
                format!("Stack gap {g:?} items {a:?}"),
                400.,
                move |k, _| Stack::new().gap(g).items(a).children(k).into_any_element(),
                move |k, sp| items_div(div().flex().flex_col().w_full().gap(s(sp, g)), a).children(k).into_any_element(),
            ));
            v.push(case(
                format!("Cluster gap {g:?} items {a:?}"),
                110.,
                move |k, _| Cluster::new().gap(g).items(a).children(k).into_any_element(),
                move |k, sp| items_div(div().flex().flex_row().flex_wrap().items_center().gap(s(sp, g)), a).children(k).into_any_element(),
            ));
        }
    }
    for j in JUSTIFY {
        v.push(case(format!("Row justify {j:?}"), 400., move |k, _| Row::new().justify(j).children(k).into_any_element(), move |k, _| justify_div(div().flex(), j).children(k).into_any_element()));
        v.push(case(
            format!("Stack fill justify {j:?}"),
            400.,
            move |k, _| Stack::new().fill().justify(j).children(k).into_any_element(),
            move |k, _| justify_div(div().flex().flex_col().w_full().gap(px(16.)), j).size_full().children(k).into_any_element(),
        ));
        v.push(case(
            format!("Cluster justify {j:?}"),
            400.,
            move |k, _| Cluster::new().justify(j).children(k).into_any_element(),
            move |k, _| justify_div(div().flex().flex_row().flex_wrap().items_center().gap(px(8.)), j).children(k).into_any_element(),
        ));
    }
    v
}

fn box_cases() -> Vec<Case> {
    let mut v = vec![
        case("Inset::new", 400., |k, _| Inset::new().children(k).into_any_element(), |k, _| div().children(k).into_any_element()),
        case("Spacer::new", 400., |mut k, _| {
            let (b, a) = (k.pop(), k.remove(0));
            Row::new().child(a).child(Spacer::new().children(k)).children(b).into_any_element()
        }, |mut k, _| {
            let (b, a) = (k.pop(), k.remove(0));
            div().flex().child(a).child(div().flex_1().children(k)).children(b).into_any_element()
        }),
    ];
    type Side = (&'static str, fn(Inset, Spacing) -> Inset, fn(Div, Pixels) -> Div);
    let sides: [Side; 5] = [
        ("pad", Inset::pad, |d, p| d.p(p)),
        ("pad_x", Inset::pad_x, |d, p| d.px(p)),
        ("pad_y", Inset::pad_y, |d, p| d.py(p)),
        ("pad_top", Inset::pad_top, |d, p| d.pt(p)),
        ("pad_bottom", Inset::pad_bottom, |d, p| d.pb(p)),
    ];
    for g in Spacing::ALL {
        for (n, f, e) in sides {
            v.push(case(format!("Inset {n} {g:?}"), 400., move |k, _| f(Inset::new(), g).children(k).into_any_element(), move |k, sp| e(div(), s(sp, g)).children(k).into_any_element()));
        }
    }
    for n in [1u8, 3] {
        v.push(case(
            format!("Inset indent {n}"),
            400.,
            move |k, _| Inset::new().indent(n).children(k).into_any_element(),
            move |k, sp| div().pl(s(sp, Spacing::S4) * f32::from(n)).children(k).into_any_element(),
        ));
    }
    // Metodi comuni, dentro una riga (asse principale) e una colonna (trasversale).
    type Common = (&'static str, fn(Inset) -> Inset, fn(Div) -> Div);
    let common: [Common; 10] = [
        ("grow", Inset::grow, |d| d.flex_1()),
        ("fixed", Inset::fixed, |d| d.flex_none()),
        ("fill", Inset::fill, |d| d.size_full()),
        ("fill_w", Inset::fill_w, |d| d.w_full()),
        ("fill_h", Inset::fill_h, |d| d.h_full()),
        ("no_min_w", |i| i.grow().no_min_w(), |d| d.flex_1().min_w_0()),
        ("no_min_h", |i| i.grow().no_min_h(), |d| d.flex_1().min_h_0()),
        ("align_self start", |i| i.align_self(Items::Start), |d| d.self_start()),
        ("align_self center", |i| i.align_self(Items::Center), |d| d.self_center()),
        ("align_self end", |i| i.align_self(Items::End), |d| d.self_end()),
    ];
    for (n, f, e) in common {
        let wide = || div().w(px(600.)).h(px(10.));
        v.push(case(
            format!("{n} in riga"),
            300.,
            move |mut k, _| {
                let a = k.remove(0);
                div().flex().size_full().child(a).child(f(Inset::new()).child(wide()).children(k)).into_any_element()
            },
            move |mut k, _| {
                let a = k.remove(0);
                div().flex().size_full().child(a).child(e(div()).child(wide()).children(k)).into_any_element()
            },
        ));
        v.push(case(
            format!("{n} in colonna"),
            300.,
            move |mut k, _| {
                let a = k.remove(0);
                div().flex().flex_col().size_full().child(a).child(f(Inset::new()).children(k)).into_any_element()
            },
            move |mut k, _| {
                let a = k.remove(0);
                div().flex().flex_col().size_full().child(a).child(e(div()).children(k)).into_any_element()
            },
        ));
    }
    v
}

fn ext(sp: &Space, e: Extent) -> Pixels {
    match e {
        Extent::Step(g) => sp.at(g),
        Extent::Units(n) => sp.s1 * f32::from(n),
    }
}

/// Cornice e misure (anche sulle altre primitive), copertina, strato e scorrimento.
fn frame_cases() -> Vec<Case> {
    const EXTENTS: [Extent; 4] = [Extent::Step(Spacing::S3), Extent::Step(Spacing::S12), Extent::Units(30), Extent::Units(55)];
    let mut v = Vec::new();
    for e in EXTENTS {
        type Meas = (&'static str, fn(Frame, Extent) -> Frame, fn(Div, Pixels) -> Div);
        let meas: [Meas; 7] = [
            ("w", |f, e| f.w(e), |d, p| d.w(p)),
            ("h", |f, e| f.h(e), |d, p| d.h(p)),
            ("size", |f, e| f.size(e), |d, p| d.size(p)),
            ("min_w", |f, e| f.min_w(e), |d, p| d.min_w(p)),
            ("min_h", |f, e| f.min_h(e), |d, p| d.min_h(p)),
            ("max_w", |f, e| f.max_w(e), |d, p| d.max_w(p)),
            ("max_h", |f, e| f.max_h(e), |d, p| d.max_h(p)),
        ];
        for (n, f, d) in meas {
            v.push(case(format!("Frame {n} {e:?}"), 400., move |k, _| f(Frame::new(), e).children(k).into_any_element(), move |k, sp| d(div(), ext(sp, e)).children(k).into_any_element()));
            v.push(case(format!("Frame {n} {e:?} in riga fixed"), 400., move |k, _| Row::new().child(f(Frame::new(), e).fixed().children(k)).into_any_element(), move |k, sp| {
                div().flex().child(d(div(), ext(sp, e)).flex_none().children(k)).into_any_element()
            }));
        }
        v.push(case(format!("Row w h {e:?}"), 400., move |k, _| Row::new().gap(Spacing::S2).w(e).h(e).children(k).into_any_element(), move |k, sp| {
            div().flex().gap(sp.s2).w(ext(sp, e)).h(ext(sp, e)).children(k).into_any_element()
        }));
        v.push(case(format!("Stack min_h max_h {e:?}"), 400., move |k, _| Stack::new().min_h(e).max_h(Extent::Units(40)).children(k).into_any_element(), move |k, sp| {
            div().flex().flex_col().w_full().gap(px(16.)).min_h(ext(sp, e)).max_h(sp.s1 * 40.).children(k).into_any_element()
        }));
    }
    v.push(case("Frame ratio 2", 400., |k, _| Frame::new().w(Extent::Units(60)).ratio(2.).children(k).into_any_element(), |k, sp| div().w(sp.s1 * 60.).aspect_ratio(2.).children(k).into_any_element()));
    v.push(case("Frame clip", 400., |k, _| Frame::new().w(Extent::Units(10)).h(Extent::Units(8)).clip().children(k).into_any_element(), |k, sp| {
        div().w(sp.s1 * 10.).h(sp.s1 * 8.).overflow_hidden().children(k).into_any_element()
    }));
    v.push(case("Cover", 400., |k, _| Cover::new().child(Row::new().children(k)).into_any_element(), |k, _| {
        div().flex().items_center().justify_center().size_full().child(div().flex().children(k)).into_any_element()
    }));
    type Pn = (&'static str, Pin, fn(Div, Pixels) -> Div);
    let pins: [Pn; 5] = [
        ("TopLeft", Pin::TopLeft, |d, i| d.top(i).left(i)),
        ("TopRight", Pin::TopRight, |d, i| d.top(i).right(i)),
        ("BottomLeft", Pin::BottomLeft, |d, i| d.bottom(i).left(i)),
        ("BottomRight", Pin::BottomRight, |d, i| d.bottom(i).right(i)),
        ("Fill", Pin::Fill, |d, i| d.top(i).right(i).bottom(i).left(i)),
    ];
    for (n, p, e) in pins {
        for g in [Spacing::S0, Spacing::S2, Spacing::S5] {
            v.push(case(format!("Layer pin {n} {g:?}"), 400., move |mut k, _| {
                let (b, a) = (k.pop().unwrap(), k.remove(0));
                Layer::new().w(Extent::Units(60)).h(Extent::Units(25)).child(a).child(Layer::pin(p).inset(g).child(b)).children(k).into_any_element()
            }, move |mut k, sp| {
                let (b, a) = (k.pop().unwrap(), k.remove(0));
                div().relative().w(sp.s1 * 60.).h(sp.s1 * 25.).child(a).child(e(div().absolute(), sp.at(g)).child(b)).children(k).into_any_element()
            }));
        }
    }
    for g in [Spacing::S0, Spacing::S2, Spacing::S6] {
        v.push(case(format!("Scroll {g:?}"), 400., move |k, _| {
            Scroll::new(SharedString::from(format!("sv{g:?}"))).gap(g).max_h(Extent::Units(14)).children(k).into_any_element()
        }, move |k, sp| {
            div().id(SharedString::from(format!("sv{g:?}"))).flex().flex_col().gap(sp.at(g)).max_h(sp.s1 * 14.).overflow_y_scroll().children(k).into_any_element()
        }));
        v.push(case(format!("Reel {g:?}"), 400., move |k, _| {
            Reel::new(SharedString::from(format!("rl{g:?}"))).gap(g).w(Extent::Units(20)).items(Items::Center).children(k).into_any_element()
        }, move |k, sp| {
            div().id(SharedString::from(format!("rl{g:?}"))).flex().flex_row().gap(sp.at(g)).w(sp.s1 * 20.).items_center().overflow_x_scroll().children(k).into_any_element()
        }));
    }
    v.push(case("Scroll in colonna grow no_min_h", 300., |mut k, _| {
        let a = k.remove(0);
        div().flex().flex_col().size_full().child(a).child(Scroll::new("sg").grow().no_min_h().children(k)).into_any_element()
    }, |mut k, _| {
        let a = k.remove(0);
        div().flex().flex_col().size_full().child(a).child(div().id("sg").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().children(k)).into_any_element()
    }));
    v
}

fn check(theme: Theme, cases: Vec<Case>, cx: &mut TestAppContext) {
    cx.update(|cx: &mut App| {
        gpui_kit::init(cx);
        install(theme, true, cx);
    });
    let names: Vec<(String, f32)> = cases.iter().map(|c| (c.name.clone(), c.w)).collect();
    let window = cx.add_window(|_, _| Harness(cases));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(3900.), px(4000.)));
    for _ in 0..3 {
        vcx.run_until_parked();
        vcx.update(|window, _| window.refresh());
    }
    let mut b = |n: String| -> Option<Bounds<Pixels>> { vcx.debug_bounds(Box::leak(n.into_boxed_str())) };
    let mut fails = Vec::new();
    for (i, (name, _)) in names.iter().enumerate() {
        let (ra, rb) = (b(format!("a{i}")).expect("contenitore a"), b(format!("b{i}")).expect("contenitore b"));
        for k in 0..KIDS {
            let (ca, cb) = (b(format!("a{i}c{k}")), b(format!("b{i}c{k}")));
            let (Some(ca), Some(cb)) = (ca, cb) else {
                fails.push(format!("{name}, figlio {k}: rettangolo mancante"));
                continue;
            };
            let (oa, ob) = (ca.origin - ra.origin, cb.origin - rb.origin);
            if oa != ob || ca.size != cb.size {
                fails.push(format!("{name}, figlio {k}: {oa:?} {:?} contro {ob:?} {:?}", ca.size, cb.size));
            }
        }
    }
    assert!(fails.is_empty(), "{} scarti:\n{}", fails.len(), fails.join("\n"));
}

#[gpui_kit::test]
fn flex_uguali_alla_catena_div_comoda(cx: &mut TestAppContext) {
    check(presets::athena(), flex_cases(), cx);
}

#[gpui_kit::test]
fn flex_uguali_alla_catena_div_compatta(cx: &mut TestAppContext) {
    check(presets::riftgate_mono(), flex_cases(), cx);
}

#[gpui_kit::test]
fn blocchi_uguali_alla_catena_div_comoda(cx: &mut TestAppContext) {
    check(presets::athena(), box_cases(), cx);
}

#[gpui_kit::test]
fn blocchi_uguali_alla_catena_div_compatta(cx: &mut TestAppContext) {
    check(presets::riftgate_mono(), box_cases(), cx);
}

/// `.id(..)` per ultimo: la primitiva diventa `Stateful` con i gestori (la testa `flex id tooltip` di Riftgate).
#[gpui_kit::test]
fn id_e_gestori_compilano(cx: &mut TestAppContext) {
    cx.update(|cx: &mut App| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let _ = Row::new().gap(Spacing::S2).id("r").on_click(|_, _, _| {}).when(true, |r| r.child(div()));
    let _ = Stack::new().key_context("k").children([div()]);
}

#[gpui_kit::test]
fn cornice_strato_scorrimento_uguali_alla_catena_div_comoda(cx: &mut TestAppContext) {
    check(presets::athena(), frame_cases(), cx);
}

#[gpui_kit::test]
fn cornice_strato_scorrimento_uguali_alla_catena_div_compatta(cx: &mut TestAppContext) {
    check(presets::riftgate_mono(), frame_cases(), cx);
}

/// Lo scorrimento è vero: la colonna ha un id, un contenuto più alto del limite e la sua altezza è il limite.
#[gpui_kit::test]
fn scroll_si_ferma_al_massimo(cx: &mut TestAppContext) {
    check(presets::athena(), vec![case("Scroll limite", 400., |k, _| Scroll::new("lim").max_h(Extent::Units(5)).children(k).into_any_element(), |k, sp| {
        div().id("lim").flex().flex_col().max_h(sp.s1 * 5.).overflow_y_scroll().children(k).into_any_element()
    })], cx);
}

struct Scorrevole(bool);

impl Render for Scorrevole {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let fig = |t: &'static str| div().w(px(40.)).h(px(30.)).flex_none().debug_selector(move || t.into());
        let corpo = [fig("c0"), fig("c1"), fig("c2"), fig("c3")];
        if self.0 {
            div().w(px(100.)).child(Scroll::new("sc-clip").max_h(Extent::Units(10)).clip().children(corpo)).into_any_element()
        } else {
            div().w(px(100.)).child(Reel::new("rl-clip").w(Extent::Units(10)).clip().children(corpo)).into_any_element()
        }
    }
}

/// `.clip()` su Scroll e Reel ritaglia ma non spegne lo scorrimento sull'asse di scorrimento (A-02b).
#[gpui_kit::test]
fn clip_non_spegne_lo_scorrimento_di_scroll_e_reel(cx: &mut TestAppContext) {
    cx.update(|cx: &mut App| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    for verticale in [true, false] {
        let window = cx.add_window(move |_, _| Scorrevole(verticale));
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        vcx.simulate_resize(size(px(400.), px(400.)));
        vcx.run_until_parked();
        let prima = vcx.debug_bounds("c0").expect("figlio disegnato");
        let delta = if verticale { gpui_kit::point(px(0.), px(-20.)) } else { gpui_kit::point(px(-20.), px(0.)) };
        vcx.simulate_event(gpui_kit::ScrollEvent { position: prima.center(), delta: gpui_kit::ScrollDelta::Pixels(delta), ..Default::default() });
        vcx.run_until_parked();
        let dopo = vcx.debug_bounds("c0").unwrap();
        assert_ne!(prima.origin, dopo.origin, "{}: con clip() non scorre", if verticale { "Scroll" } else { "Reel" });
    }
}
