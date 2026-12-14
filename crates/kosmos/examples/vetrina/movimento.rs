//! Pagina «Movimento» della vetrina: hover e pressione, cascata d'ingresso, numeri che contano, molla.
//! `KOSMOS_REDUCED_MOTION=1` spegne tutto (valore finale subito); `KOSMOS_MOTION_LOOP=1` ripete cascata e conteggi ogni 1,5 s
//! (serve alla misura dei fotogrammi, `KOSMOS_FRAME_STATS=1`).

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::components::{lerp, spring};
use kosmos::Text;
use kosmos::*;

const VALUES: [[f64; 3]; 3] = [[14., 87., 1250.], [3., 62., 18_400.], [27., 99., 4.5]];

pub struct MovimentoPage {
    replay: usize,
    set: usize,
    unknown: bool,
    spring_n: usize,
    looping: bool,
    switch_on: bool,
}

impl MovimentoPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let looping = std::env::var("KOSMOS_MOTION_LOOP").is_ok_and(|v| v == "1");
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(1500)).await;
                let alive = this.update(cx, |t, cx| {
                    if t.looping {
                        t.replay += 1;
                        t.set = (t.set + 1) % VALUES.len();
                        t.spring_n += 1;
                        t.switch_on = !t.switch_on;
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        Self { replay: 0, set: 0, unknown: false, spring_n: 0, looping, switch_on: false }
    }

    fn block(title: &'static str, body: impl IntoElement) -> Card {
        Card::new().child(SectionHeader::new(title)).child(div().pt_3().child(body))
    }

    fn interaction(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let toast = cx.listener(|_, _, w, cx| overlays::toast(overlays::Toast::new("Premuto"), w, cx));
        let card = Card::new().level(Level::Raised).id("mov-card").on_click(|_, _, _| {}).child(Text::body("Card cliccabile: velo e ombra salgono in fast"));
        let flip = cx.listener(|t, _, _, cx| {
            t.switch_on = !t.switch_on;
            cx.notify();
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Cluster::new().child(Switch::new("mov-sw", self.switch_on, "Interruttore").on_click(flip)).child(Text::body("La manopola scorre in fast e, se la inverti a metà, riparte da dov'è")))
            .child(Cluster::new().children([
                Button::new("mov-b1", "Primario").primary().on_click(toast),
                Button::new("mov-b2", "Secondario"),
                Button::new("mov-b3", "Ghost").ghost(),
                Button::new("mov-b4", "Elimina").danger(),
            ]))
            .child(Cluster::new().children([
                Pill::new("Analisi 1").series(0).id("mov-p1").on_click(|_, _, _| {}),
                Pill::new("Fisica 1").series(1).id("mov-p2").on_click(|_, _, _| {}),
                Pill::new("Neutra").id("mov-p3").on_click(|_, _, _| {}),
            ]))
            .child(card)
    }

    fn cascade(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let again = cx.listener(|t, _, _, cx| {
            t.replay += 1;
            cx.notify();
        });
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Cluster::new().child(Button::new("mov-replay", "Rilancia la cascata").on_click(again)))
            .child(CardGrid::new().id(format!("mov-grid-{}", self.replay)).level(Level::Raised).items((1..=7).map(|i| Text::body(format!("Card {i}")))).raw(Card::new().level(Level::Raised).child(Text::body("Cella grezza"))))
    }

    fn counters(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let next = cx.listener(|t, _, _, cx| {
            t.set = (t.set + 1) % VALUES.len();
            cx.notify();
        });
        let toggle = cx.listener(|t, _, _, cx| {
            t.unknown = !t.unknown;
            cx.notify();
        });
        let v = VALUES[self.set];
        let known = |x: f64| (!self.unknown).then_some(x);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Cluster::new().children([Button::new("mov-next", "Cambia valori").on_click(next), Button::new("mov-unk", "Ignoto / noto").ghost().on_click(toggle)]))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(MetricTile::new("Ripassi", known(v[0]), "").level(Level::Raised).animate("mov-c0"))
                    .child(MetricTile::new("Esercizi giusti", known(v[1]), "%").level(Level::Raised).animate("mov-c1"))
                    .child(MetricTile::new("Parole", known(v[2]), "").level(Level::Raised).animate("mov-c2")),
            )
    }

    fn springs(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let go = cx.listener(|t, _, _, cx| {
            t.spring_n += 1;
            cx.notify();
        });
        let m = Kosmos::get(cx).theme.motion;
        let p = *Kosmos::get(cx).palette();
        let reduce = cx.reduce_motion();
        let (from, to) = if self.spring_n.is_multiple_of(2) { (240., 0.) } else { (0., 240.) };
        let bar = |id: &'static str, bounce: f32, label: &'static str| {
            let chip = div().h(px(28.)).w(px(60.)).rounded_full().bg(p.accent).ml(px(to));
            let chip = if reduce {
                chip.into_any_element()
            } else {
                let anim = Animation::new(m.slow * 2).with_easing(move |t| spring(t, bounce));
                chip.with_animation((id, self.spring_n), anim, move |d, v| d.ml(px(lerp(from, to, v)))).into_any_element()
            };
            div().flex().items_center().gap_3().child(div().w(px(150.)).child(Text::body(label).ink(Ink::Fg2))).child(div().w(px(340.)).child(chip))
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Cluster::new().child(Button::new("mov-spring", "Sposta").on_click(go)))
            .child(bar("sp-critical", 0., "Critica (bounce 0)"))
            .child(bar("sp-panel", m.spring_bounce, "Pannelli (token)"))
            .child(bar("sp-lively", 0.3, "Vivace (bounce 0,3)"))
    }
}

impl Render for MovimentoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Page::new("Movimento")
            .eyebrow("Token Motion")
            .subtitle("Tutto dai token e spento con il movimento ridotto (KOSMOS_REDUCED_MOTION=1)")
            .child(Self::block("Hover e pressione", self.interaction(cx)))
            .child(Self::block("Ingresso a cascata", self.cascade(cx)))
            .child(Self::block("Numeri che contano", self.counters(cx)))
            .child(Self::block("Molla", self.springs(cx)))
    }
}
