//! Schermata «Strumenti» dell'anteprima (`docs/anteprima.html`, `data-screen="strumenti"`): catalogo, calcolo simbolico e banco del proiettile.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

type Tool = (IconName, &'static str, &'static str);

const GROUPS: [(&str, Tone, [Tool; 4]); 2] = [
    ("Calcolo e grafici", Tone::Accent, [
        (IconName::Sigma, "Calcolo simbolico", "Derivate, integrali, limiti, con passaggi"),
        (IconName::ChartLine, "Studio di funzione", "Dominio, segno, asintoti, grafico"),
        (IconName::Equal, "Risolvi", "Equazioni e sistemi, tutti i rami"),
        (IconName::Box, "Scena 3D", "Superfici, vettori, piani"),
    ]),
    ("Fisica", Tone::Warn, [
        (IconName::Target, "Moto del proiettile", "Traiettoria, gittata, tempi"),
        (IconName::Activity, "Molle e oscillatori", "Smorzamento e ritratto di fase"),
        (IconName::Zap, "Circuiti RLC", "Transitori e risonanza"),
        (IconName::Orbit, "Dinamica dei corpi", "Forze, attriti, piani inclinati"),
    ]),
];

type Steps = [(&'static str, &'static str); 3];

const CALC: [(&str, &str, Steps); 4] = [
    ("Calcolo simbolico", "integra x·e^x dx", [
        ("Per parti: u = x, dv = eˣ dx", "∫ x·eˣ dx = x·eˣ − ∫ eˣ dx"),
        ("Integrale immediato", "∫ eˣ dx = eˣ"),
        ("Risultato", "eˣ·(x − 1) + C"),
    ]),
    ("Studio di funzione", "studia f(x) = x·e^x", [
        ("Dominio e segno", "ℝ; f(x) > 0 per x > 0"),
        ("Derivata prima", "f′(x) = eˣ·(x + 1), minimo in x = −1"),
        ("Risultato", "min (−1; −1/e), asintoto y = 0 per x → −∞"),
    ]),
    ("Risolvi", "risolvi x² − 5x + 6 = 0", [
        ("Discriminante", "Δ = 25 − 24 = 1"),
        ("Formula risolutiva", "x = (5 ± 1) / 2"),
        ("Risultato", "x = 2, x = 3"),
    ]),
    ("Scena 3D", "disegna z = sin(x)·cos(y)", [
        ("Dominio", "[−π, π] × [−π, π]"),
        ("Campionamento", "64 × 64 punti, normali per vertice"),
        ("Risultato", "superficie pronta, 4096 vertici"),
    ]),
];

/// Curva di un simulatore: punti parametrici su `[0, dur]`, intervalli degli assi, nomi dei parametri e tre letture.
struct Sim {
    xs: Vec<f64>,
    ys: Vec<f64>,
    ranges: ((f64, f64), (f64, f64)),
    axes: (&'static str, &'static str, &'static str, &'static str),
    params: [(&'static str, &'static str); 2],
    reads: [(&'static str, f64, &'static str); 3],
    dur: f64,
}

const N: usize = 120;

fn simulate(tool: usize, v: f64, th: f64) -> Sim {
    let g = 9.81;
    let curve = |dur: f64, f: &dyn Fn(f64) -> (f64, f64)| (0..=N).map(|i| f(dur * i as f64 / N as f64)).unzip::<f64, f64, Vec<_>, Vec<_>>();
    match tool {
        0 => {
            let a = th.to_radians();
            let t_end = 2. * v * a.sin() / g;
            let (xs, ys) = curve(t_end, &|t| (v * a.cos() * t, v * a.sin() * t - g * t * t / 2.));
            Sim { xs, ys, ranges: ((0., 95.), (0., 50.)), axes: ("x", "m", "y", "m"), params: [("Velocità iniziale", "m/s"), ("Angolo", "°")],
                reads: [("Gittata", v * v * (2. * a).sin() / g, "m"), ("Altezza max", (v * a.sin()).powi(2) / (2. * g), "m"), ("Tempo di volo", t_end, "s")], dur: t_end }
        }
        1 | 2 => {
            let (w, gam) = (v / 2., th / 50.);
            let (xs, ys) = if tool == 1 { curve(6., &|t| (t, (-gam * t).exp() * (w * t).cos())) } else { curve(6., &|t| (t, 1. - (-gam * t).exp() * (w * t).cos())) };
            let (y_range, params) = if tool == 1 {
                ((-1., 1.), [("Pulsazione ω", "rad/s"), ("Smorzamento", "%")])
            } else {
                ((0., 2.), [("Frequenza propria", "rad/s"), ("Resistenza", "Ω")])
            };
            let tail = if tool == 1 { (-gam * 6.).exp() * 100. } else { (-gam * std::f64::consts::PI / w).exp() * 100. };
            let tail_label = if tool == 1 { "Ampiezza a 6 s" } else { "Sovraelongazione" };
            Sim { xs, ys, ranges: ((0., 6.), y_range), axes: ("t", "s", if tool == 1 { "x" } else { "vC" }, if tool == 1 { "m" } else { "V" }), params,
                reads: [("Periodo", std::f64::consts::TAU / w, "s"), ("Qualità Q", w / (2. * gam), ""), (tail_label, tail, "%")], dur: 6. }
        }
        _ => {
            let a = g * (th.to_radians().sin() - 0.1 * th.to_radians().cos());
            let (xs, ys) = curve(4., &|t| (t, v * t + a * t * t / 2.));
            let top = v * 4. + a * 8.;
            Sim { xs, ys, ranges: ((0., 4.), (0., top.max(1.))), axes: ("t", "s", "s", "m"), params: [("Velocità iniziale", "m/s"), ("Inclinazione", "°")],
                reads: [("Accelerazione", a, "m/s²"), ("Velocità a 4 s", v + a * 4., "m/s"), ("Spazio a 4 s", top, "m")], dur: 4. }
        }
    }
}

pub struct Strumenti {
    selected: [usize; 2],
    expr: Entity<InputState>,
    plot: Entity<PlotState>,
    sv: Entity<SliderState>,
    sth: Entity<SliderState>,
    launch: (f64, f64),
    playing: bool,
    t: f64,
    _subs: Vec<Subscription>,
}

impl Strumenti {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let expr = cx.new(|cx| InputState::new(window, cx).default_value(CALC[0].1));
        let plot = cx.new(|_| PlotState::new());
        let sv = cx.new(|_| SliderState::new().min(5.).max(30.).step(0.5).default_value(22.));
        let sth = cx.new(|_| SliderState::new().min(10.).max(80.).step(1.).default_value(52.));
        let subs = vec![
            cx.subscribe(&sv, |t, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(v) = ev {
                    t.launch.0 = f64::from(v.start());
                    t.t = 0.;
                    t.redraw(cx);
                }
            }),
            cx.subscribe(&sth, |t, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(v) = ev {
                    t.launch.1 = f64::from(v.start());
                    t.t = 0.;
                    t.redraw(cx);
                }
            }),
        ];
        cx.spawn(async move |this, cx| {
            let mut last = Instant::now();
            loop {
                cx.background_executor().timer(Duration::from_secs_f64(1. / 60.)).await;
                let now = Instant::now();
                let dt = (now - last).as_secs_f64().min(0.05);
                last = now;
                if this.update(cx, |t, cx| t.tick(dt, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        let mut page = Self { selected: [0, 0], expr, plot, sv, sth, launch: (22., 52.), playing: true, t: 0., _subs: subs };
        page.redraw(cx);
        page
    }

    fn sim(&self) -> Sim {
        simulate(self.selected[1], self.launch.0, self.launch.1)
    }

    fn tick(&mut self, dt: f64, cx: &mut Context<Self>) {
        if !self.playing {
            return;
        }
        self.t += dt;
        if self.t > self.sim().dur + 0.9 {
            self.t = 0.;
        }
        self.redraw(cx);
    }

    fn redraw(&mut self, cx: &mut Context<Self>) {
        let sim = self.sim();
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let i = ((self.t.min(sim.dur) / sim.dur) * N as f64).round() as usize;
        let (xs, ys): (Arc<[f64]>, Arc<[f64]>) = (sim.xs.as_slice().into(), sim.ys.as_slice().into());
        self.plot.update(cx, |pl, _| {
            pl.labels(sim.axes.0, sim.axes.2);
            pl.units(Some(sim.axes.1.into()), Some(sim.axes.3.into()));
            pl.set_series(vec![
                Series::new("traiettoria", xs, ys).dashed().color(p.fg3).unlisted(),
                Series::new("percorso", &sim.xs[..=i], &sim.ys[..=i]).color(p.accent).width(3.).unlisted(),
                Series::new("corpo", &sim.xs[i..=i], &sim.ys[i..=i]).style(SeriesStyle::Scatter).color(p.accent).width(10.).unlisted(),
            ]);
            pl.set_ranges(sim.ranges.0, sim.ranges.1);
        });
        cx.notify();
    }
}

impl Render for Strumenti {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let mut page = Page::new("Strumenti")
            .eyebrow("Gli stessi strumenti che usa il tutor")
            .action(Button::new("find-tool", "Cerca uno strumento").ghost().icon(IconName::Search));
        for (g, (title, tone, tools)) in GROUPS.iter().enumerate() {
            let c = tone.color(&p);
            let cards = tools.iter().enumerate().map(|(i, &(ic, name, desc))| {
                let on = self.selected[g] == i;
                div()
                    .id(("tool", g * 4 + i))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .cursor_pointer()
                    .on_click(cx.listener(move |t, _, window, cx| {
                        t.selected[g] = i;
                        if g == 0 {
                            t.expr.update(cx, |e, cx| e.set_value(CALC[i].1, window, cx));
                        } else {
                            t.t = 0.;
                            t.playing = true;
                            t.redraw(cx);
                        }
                        cx.notify();
                    }))
                    .child(div().size_8().flex().items_center().justify_center().rounded(s.r_md).bg(if on { c } else { p.soft(c) }).child(icon(ic).color(if on { p.on_accent } else { c })))
                    .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(name))
                    .child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg2).child(desc))
            });
            let eyebrow = div().text_size(k.theme.type_scale.small.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg3).child(title.to_uppercase());
            page = page.child(eyebrow).child(CardGrid::new().items(cards));
        }
        let (cas_name, _, cas_steps) = &CALC[self.selected[0]];
        let steps = cas_steps.iter().enumerate().map(|(i, &(note, math))| {
            let last = i == cas_steps.len() - 1;
            div()
                .flex()
                .gap_3()
                .p_3()
                .rounded(s.r_md)
                .bg(if last { p.soft(p.ok) } else { p.raised })
                .child(div().size_6().flex_none().flex().items_center().justify_center().rounded_full().bg(if last { p.ok } else { p.soft(p.accent) }).text_color(if last { p.on_accent } else { p.accent }).child(if last { icon(IconName::Check).size(k.theme.type_scale.body.size).into_any_element() } else { format!("{}", i + 1).into_any_element() }))
                .child(div().flex().flex_col().child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(note)).child(div().font_family(k.theme.fonts.mono).text_color(p.fg).child(math)))
        });
        let cas = Card::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().flex().items_center().gap_2().child(icon(GROUPS[0].2[self.selected[0]].0).color(p.accent)).child(div().text_size(k.theme.type_scale.title.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(*cas_name)))
                    .child(Pill::new("verificato numericamente").tone(Tone::Ok).icon(IconName::BadgeCheck)),
            )
            .child(div().flex().items_center().gap_2().py_3().child(div().flex_1().child(Field::new(&self.expr).icon(IconName::ChevronRight))).child(Button::new("calc", "Calcola").primary()))
            .child(div().flex().flex_col().gap_2().children(steps));
        let sim = self.sim();
        let slider = |label: &'static str, v: String, st: &Entity<SliderState>| {
            div().flex_1().min_w_0().flex().flex_col().gap_1().child(div().flex().justify_between().text_size(k.theme.type_scale.small.size).text_color(p.fg2).child(label).child(div().font_family(k.theme.fonts.mono).text_color(p.fg).child(v))).child(Slider::new(st))
        };
        let ro = |label: &'static str, v: f64, unit: &'static str| {
            div().flex_1().flex().flex_col().p_2p5().rounded(s.r_md).bg(p.raised).child(div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(label)).child(div().font_family(k.theme.fonts.mono).text_size(k.theme.type_scale.title.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(format!("{v:.1} {unit}").replace('.', ",")))
        };
        let (play_icon, play_tip) = if self.playing { (IconName::Pause, "Pausa") } else { (IconName::Play, "Riprendi") };
        let [(l0, u0), (l1, u1)] = sim.params;
        let [r0, r1, r2] = sim.reads;
        let sim_card = Card::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().flex().items_center().gap_2().child(icon(GROUPS[1].2[self.selected[1]].0).color(p.warn)).child(div().text_size(k.theme.type_scale.title.size).font_weight(FontWeight::SEMIBOLD).text_color(p.fg).child(GROUPS[1].2[self.selected[1]].1)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(IconButton::new("sim-pause", play_icon, play_tip).on_click(cx.listener(|t, _, _, cx| {
                                t.playing = !t.playing;
                                cx.notify();
                            })))
                            .child(IconButton::new("sim-reset", IconName::RotateCcw, "Rilancia").on_click(cx.listener(|t, _, _, cx| {
                                t.t = 0.;
                                t.playing = true;
                                t.redraw(cx);
                            }))),
                    ),
            )
            .child(div().h(px(180.)).mt_3().child(Plot::new(&self.plot)))
            .child(div().flex().gap_4().pt_3().child(slider(l0, format!("{} {u0}", self.launch.0), &self.sv)).child(slider(l1, format!("{} {u1}", self.launch.1), &self.sth)))
            .child(div().flex().gap_2().pt_3().child(ro(r0.0, r0.1, r0.2)).child(ro(r1.0, r1.1, r1.2)).child(ro(r2.0, r2.1, r2.2)));
        page.child(div().flex().items_start().gap_4().child(div().flex_1().min_w_0().child(cas)).child(div().flex_1().min_w_0().child(sim_card)))
    }
}
