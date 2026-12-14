//! Schermata «Studio» dell'anteprima (`docs/anteprima.html`, `data-screen="studio"`).

mod lato;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

use crate::dati::SUBJECTS;

const X_RANGE: (f64, f64) = (-2.4, 2.4);

fn f(x: f64) -> f64 {
    x * x * x - 3. * x + 1.
}

fn comma(v: f64, decimals: usize) -> String {
    format!("{v:.decimals$}").replace('.', ",").replace('-', "−")
}

/// Punti `c` in (a, b) dove la tangente è parallela alla secante: f′(c) = 3c² − 3 = m.
fn lagrange_points(a: f64, b: f64) -> Vec<f64> {
    let m = (f(b) - f(a)) / (b - a);
    let q = (m + 3.) / 3.;
    if q < 0. { return Vec::new() }
    let r = q.sqrt();
    [-r, r].into_iter().filter(|c| *c > a && *c < b).collect()
}

pub struct Studio {
    mode: usize,
    plot: Entity<PlotState>,
    sa: Entity<SliderState>,
    sb: Entity<SliderState>,
    ab: (f64, f64),
    try_in: Entity<InputState>,
    ask: Entity<TextareaState>,
    feedback: Option<bool>,
    _subs: Vec<Subscription>,
}

impl Studio {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let plot = cx.new(|_| PlotState::new());
        let sa = cx.new(|_| SliderState::new().min(-2.2).max(1.2).step(0.01).default_value(-1.5));
        let sb = cx.new(|_| SliderState::new().min(-1.5).max(2.2).step(0.01).default_value(2.));
        let subs = vec![
            cx.subscribe(&sa, |t, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(v) = ev {
                    t.ab.0 = f64::from(v.start()).min(t.ab.1 - 0.2);
                    t.redraw(cx);
                }
            }),
            cx.subscribe(&sb, |t, _, ev: &SliderEvent, cx| {
                if let SliderEvent::Change(v) = ev {
                    t.ab.1 = f64::from(v.start()).max(t.ab.0 + 0.2);
                    t.redraw(cx);
                }
            }),
        ];
        let mut this = Self {
            mode: 0,
            plot,
            sa,
            sb,
            ab: (-1.5, 2.),
            try_in: cx.new(|cx| InputState::new(window, cx).placeholder("c = …")),
            ask: cx.new(|cx| Composer::state("Chiedi ad Athena…", window, cx)),
            feedback: None,
            _subs: subs,
        };
        this.redraw(cx);
        this
    }

    fn redraw(&mut self, cx: &mut Context<Self>) {
        let (a, b) = self.ab;
        let m = (f(b) - f(a)) / (b - a);
        let cs = lagrange_points(a, b);
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        let line = |name: &'static str, x0: f64, x1: f64, g: &dyn Fn(f64) -> f64| Series::new(name, vec![x0, x1], vec![g(x0), g(x1)]);
        let xs: Vec<f64> = (0..=240).map(|i| X_RANGE.0 + (X_RANGE.1 - X_RANGE.0) * f64::from(i) / 240.).collect();
        let ys: Vec<f64> = xs.iter().map(|x| f(*x)).collect();
        let mut series = vec![
            Series::new("f(x)", xs, ys).color(p.accent).width(2.5),
            line("secante", X_RANGE.0, X_RANGE.1, &|x| f(a) + m * (x - a)).color(p.highlight).dashed(),
        ];
        for c in &cs {
            series.push(line("tangente", c - 1.1, c + 1.1, &|x| f(*c) + m * (x - c)).color(p.ok).width(1.5).unlisted());
        }
        let dots = |name: &'static str, x: f64, c: Hsla| Series::new(name, vec![x], vec![f(x)]).style(SeriesStyle::Scatter).color(c).point_label(name).unlisted();
        series.extend([dots("a", a, p.fg), dots("b", b, p.fg)]);
        series.extend(cs.iter().map(|c| dots("c", *c, p.ok)));
        self.plot.update(cx, |p, _| {
            p.set_series(series);
            p.set_ranges(X_RANGE, (-4., 5.));
        });
        cx.notify();
    }
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let this = cx.entity();
        let (a, b) = self.ab;
        let cs = lagrange_points(a, b);
        let cval = if cs.is_empty() { "nessun c in (a, b)".to_string() } else { cs.iter().map(|c| format!("c ≈ {}", comma(*c, 3))).collect::<Vec<_>>().join("   ") };
        let sm = |t: &'static str| div().text_size(k.theme.type_scale.small.size).text_color(p.fg3).child(t);
        let crumbs = div()
            .flex()
            .items_center()
            .gap_1p5()
            .text_size(k.theme.type_scale.body.size)
            .text_color(p.fg2)
            .child(div().size(px(9.)).rounded(px(4.)).bg(p.series(0)))
            .child(SUBJECTS[0].name)
            .child(icon(IconName::ChevronRight).size(s.icon * 0.7).color(p.fg3))
            .child(div().text_color(p.fg).font_weight(FontWeight::SEMIBOLD).child("Teorema di Lagrange"));
        let modes = Segmented::new("mode", ["Spiega", "Esercizi", "Socratico"], self.mode).on_select({
            let this = this.clone();
            move |i, _, cx| this.update(cx, |t, cx| { t.mode = i; cx.notify(); })
        });
        let user = ChatMessage::user("u1").child("Non capisco perché Lagrange chiede la continuità su [a, b] chiuso e la derivabilità solo su (a, b) aperto.");
        let block = FigureCard::new("f(x) = x³ − 3x + 1")
            .note("sposta a e b")
            .action(IconButton::new("detach", IconName::PictureInPicture2, "Apri in una finestra"))
            .action(IconButton::new("fullscreen", IconName::Maximize2, "Schermo intero"))
            .body_height(px(170.))
            .control(FigureControl::new("a", comma(a, 2), Slider::new(&self.sa)))
            .control(FigureControl::new("b", comma(b, 2), Slider::new(&self.sb)))
            .footer(div().flex().items_center().gap_3().child(Pill::new("Calcolato dal motore").tone(Tone::Ok).icon(IconName::BadgeCheck)).child(div().font_family(k.theme.fonts.mono).text_size(k.theme.type_scale.small.size).text_color(p.fg2).child(cval)))
            .mt_1()
            .child(Plot::new(&self.plot));
        let try_box = div()
            .mt_1()
            .p_3p5()
            .flex()
            .flex_col()
            .gap_2p5()
            .rounded(s.r_lg)
            .bg(p.raised)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size_7().flex().items_center().justify_center().rounded(s.r_sm).bg(p.soft(p.highlight)).child(icon(IconName::Lightbulb).size(s.icon * 0.8).color(p.highlight)))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Prova tu"))
                    .child(sm("Per f(x) = x² su [0, 2], quanto vale c?")),
            )
            .child(div().flex().gap_2().child(Field::new(&self.try_in)).child(Button::new("verify", "Verifica").primary().on_click({
                let this = this.clone();
                move |_, _, cx| this.update(cx, |t, cx| {
                    let v = t.try_in.read(cx).value().replace(',', ".").trim().trim_start_matches("c =").trim().parse::<f64>().ok();
                    t.feedback = Some(v.is_some_and(|v| (v - 1.).abs() < 1e-3));
                    cx.notify();
                })
            })))
            .when_some(self.feedback, |d, ok| {
                d.child(if ok {
                    Callout::success("Giusto: la secante ha pendenza 2 e f′(c) = 2c, quindi c = 1.").icon(IconName::CircleCheck)
                } else {
                    Callout::warning("Non ancora. Calcola prima la pendenza della secante fra 0 e 2.").icon(IconName::CircleDashed)
                })
            });
        let ai = ChatMessage::assistant("a1")
            .child("Parti da cosa promette il teorema: esiste un punto c in cui la tangente è parallela alla secante che unisce gli estremi.")
            .child(div().flex().justify_center().child(div().px_3().py_1p5().rounded(s.r_md).bg(p.raised).italic().font_family(k.theme.fonts.mono).text_color(p.fg).child("f′(c) = ( f(b) − f(a) ) / ( b − a )")))
            .child("La secante usa i valori negli estremi, quindi lì la funzione deve essere continua. La tangente invece serve solo dentro: negli estremi la derivata può anche non esistere.")
            .child(div().flex().child(Pill::new("Bramanti, p. 212").tone(Tone::Highlight).icon(IconName::BookOpen)))
            .child(block)
            .child(try_box);
        let chat = div()
            .id("chat")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(div().flex().flex_col().gap_4().pb_4().child(div().flex().flex_wrap().items_center().justify_between().gap_2p5().child(crumbs).child(modes)).child(user).child(ai));
        let composer = ["Fammi un controesempio", "Collega a Rolle", "Dammi un esercizio d'esame"]
            .into_iter()
            .enumerate()
            .fold(Composer::new(&self.ask), |c, (i, t)| c.above(Pill::new(t).id(("sugg", i))))
            .leading(IconButton::new("attach", IconName::Paperclip, "Allega"))
            .leading(IconButton::new("formula", IconName::Sigma, "Formula"))
            .trailing(IconButton::new("dictate", IconName::Mic, "Detta"));
        let column = div().flex().flex_col().flex_1().min_w_0().child(chat).child(composer);
        let wide = window.viewport_size().width >= px(1100.);
        div().size_full().flex().gap_4().p(s.page_pad).child(column).when(wide, |d| d.child(div().id("ctx").flex_none().overflow_y_scroll().child(lato::panel(cx))))
    }
}
