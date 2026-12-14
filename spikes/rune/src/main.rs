//! Spike S-12: la metà superiore della pagina Dashboard della vetrina di Kosmos (intestazione, hero con anelli,
//! card «Riprendi», quattro KPI) scritta con Rune, con i valori del preset athena scuro
//! (crates/kosmos/src/presets/athena.rs, TypeScale::athena). Aura a gradienti radiali e card con backdrop blur.
//!
//!   cargo run --release -- --snap dash.png --size 1280x800 --scale 1
//!   RUNE_DASH_BENCH=300 cargo run --release      # ms per fotogramma, headless (bench.rs)

#![forbid(unsafe_code)]

mod bench;
mod tokens;

use rune::{AppSpec, Color, Cx, El, Shape, col, el, row, text};
use tokens::{T, Tok, tok};

pub const SIZE: (f32, f32) = (1280.0, 800.0);
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../../../crates/kosmos/assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../../../crates/kosmos/assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../../../crates/kosmos/assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../../../crates/kosmos/assets/fonts/GeistMono-Regular.ttf"),
];
pub const FAMILIES: (&str, &str) = ("Geist", "Geist Mono");

#[derive(Default)]
pub struct State {
    /// Cambia a ogni passo del bench: forza vista, diff e layout come un render intero di GPUI.
    pub tick: u32,
}

fn pill(t: &Tok, label: &str, tone: Option<Color>) -> El {
    let (bg, fg, line) = match tone {
        Some(c) => (c.alpha(0.14), c, c.alpha(0.28)),
        None => (t.raised, t.fg2, t.line),
    };
    row().h(26.0).px(10.0).radius(13.0).center_y().fill(bg).border(1.0, line)
        .child(text(label.to_string()).font(T::SMALL.font(500.0)).color(fg))
}

fn button(t: &Tok, label: &str, primary: bool) -> El {
    let b = row().h(38.0).px(16.0).radius(19.0).center().role("button").label(label.to_string());
    let b = if primary { b.fill(t.primary).border(1.0, t.primary) } else { b.border(1.0, t.line_strong) };
    b.child(text(label.to_string()).font(T::BODY.font(600.0)).color(if primary { t.on_primary } else { t.fg }))
}

/// Arco da 12 in punto in senso orario, `frac` del giro, come polilinea.
fn arc(cx: f32, cy: f32, r: f32, frac: f32) -> Vec<[f32; 2]> {
    let n = (96.0 * frac).max(2.0) as usize;
    (0..=n).map(|i| {
        let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * frac * i as f32 / n as f32;
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect()
}

fn rings(t: &Tok, size: f32, rings: &[(f32, Color)], big: &str, small: &str) -> El {
    let c = size / 2.0;
    let mut shape = Shape::new();
    for (i, (frac, color)) in rings.iter().enumerate() {
        let r = c - 8.0 - i as f32 * 16.0;
        shape = shape.stroke_with(arc(c, c, r, 1.0), true, 10.0, rune::LineCap::Round, t.line_strong)
            .stroke_with(arc(c, c, r, *frac), false, 10.0, rune::LineCap::Round, *color);
    }
    el().size(size, size).shape(shape).child(
        col().w_full().h_full().center().gap(0.0)
            .child(text(big.to_string()).font(if size > 120.0 { T::DISPLAY.style() } else { T::TITLE.style() }).color(t.fg))
            .children((!small.is_empty()).then(|| text(small.to_string()).font(T::SMALL.style()).color(t.fg3))),
    )
}

fn card(t: &Tok, key: &str) -> El {
    col().key(key.to_string()).radius(t.r_lg).padding(20.0).gap(10.0)
        .shadow(8.0, 28.0, Color::BLACK.alpha(0.35))
        .backdrop_blur(if std::env::var_os("RUNE_DASH_NOBLUR").is_some() { 0.0 } else { 18.0 })
        .fill(t.surface.alpha(0.62))
        .linear_gradient(std::f32::consts::PI, [(0.0, t.top_highlight.alpha(0.06)), (1.0, Color::TRANSPARENT)])
        .border(1.0, t.line)
}

fn header(t: &Tok) -> El {
    col().gap(4.0)
        .child(text("MODULO").font(T::EYEBROW.style()).color(t.primary))
        .child(text("Dashboard").font(T::DISPLAY.style()).color(t.fg))
        .child(text("Hero, KPI, regioni principale e laterale: 3, 2 o 1 colonne secondo il contenitore").font(T::SMALL.style()).color(t.fg2))
}

fn hero(t: &Tok, s: &State) -> El {
    let left = col().grow(1.0).min_w(260.0).gap(12.0)
        .child(row().gap(8.0).child(pill(t, "Giovedì 12 novembre", None)).child(pill(t, "Analisi 1 · esame 9 dicembre", Some(t.accent))))
        .child(text("Buon pomeriggio, Marco.").font(T::HERO.style()).color(t.fg))
        .child(text("Sei in anticipo sul piano: Analisi 1 è al 68% con il 67% del tempo trascorso. Oggi ti restano 1 h 35 di studio per restarci.")
            .w_full().wrap().font(T::LEAD.style()).color(t.fg2));
    let days = format!("{}", 27 + s.tick % 2);
    let right = col().items_center().gap(8.0)
        .child(rings(t, 176.0, &[(0.67, t.fg3), (0.68, t.series[0])], &days, "giorni"))
        .child(row().gap(8.0).child(pill(t, "Tempo trascorso 67%", None)).child(pill(t, "Padronanza 68%", Some(t.series[0]))));
    row().w_full().gap(16.0).items_center().justify_between().child(left).child(right)
}

fn resume(t: &Tok) -> El {
    let left = col().grow(1.0).min_w(260.0).gap(8.0)
        .child(text("RIPRENDI DA IERI, 18:40").font(T::EYEBROW.style()).color(t.fg3))
        .child(text("Limiti notevoli e forme indeterminate").font(T::HEADING.style()).color(t.fg))
        .child(text("lim x→0 (1 − cos x) / x² = ½").font(T::BODY.style().mono()).color(t.fg2))
        .child(row().child(pill(t, "Bramanti-Pagani-Salsa, p. 212", Some(t.highlight))))
        .child(text("Prossimo passo: 3 esercizi con forma 0/0, circa 25 min.").font(T::SMALL.style()).color(t.fg3))
        .child(row().gap(8.0).child(button(t, "Riprendi", true)).child(button(t, "Scegli un altro concetto", false)));
    let right = col().items_center().gap(8.0)
        .child(rings(t, 88.0, &[(0.62, t.primary)], "62%", ""))
        .child(text("padronanza del concetto").font(T::SMALL.style()).color(t.fg3))
        .child(pill(t, "+7 in 3 giorni", Some(t.ok)));
    card(t, "resume").child(row().w_full().gap(16.0).items_center().justify_between().child(left).child(right))
}

fn spark(n: usize, phase: f32, base: f32) -> Vec<f32> {
    (0..n).map(|i| base + (i as f32 * 0.7 + phase).sin() + (i as f32 * 0.23).cos() * 0.5).collect()
}

fn sparkline(values: &[f32], w: f32, h: f32, color: Color) -> El {
    let (lo, hi) = values.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let pts: Vec<[f32; 2]> = values.iter().enumerate()
        .map(|(i, v)| [w * i as f32 / (values.len() - 1) as f32, h - 2.0 - (h - 4.0) * (v - lo) / (hi - lo).max(1e-3)]).collect();
    el().w_full().h(h).shape(Shape::new().stroke_with(pts, false, 2.0, rune::LineCap::Round, color).view_box(w, h))
}

struct Kpi { label: &'static str, value: &'static str, unit: &'static str, delta: Option<&'static str>, caption: &'static str, series: usize, trend: Option<(usize, f32, f32)>, bar: Option<f32>, glyph: &'static str }

const KPIS: [Kpi; 4] = [
    Kpi { label: "Ripassi dovuti", value: "14", unit: "stasera", delta: Some("+3"), caption: "6 Analisi · 4 Fisica · 3 Geometria", series: 0, trend: Some((14, 0.0, 3.0)), bar: None, glyph: "≡" },
    Kpi { label: "Serie", value: "12", unit: "giorni", delta: None, caption: "ultimi 14 giorni, una pausa il 31 ott", series: 4, trend: None, bar: Some(0.86), glyph: "▦" },
    Kpi { label: "Esercizi giusti", value: "87", unit: "%", delta: Some("+4"), caption: "142 su 163 in 8 settimane", series: 2, trend: Some((14, 1.0, 5.0)), bar: None, glyph: "✓" },
    Kpi { label: "Studio in settimana", value: "8.2", unit: "h", delta: Some("+1.2"), caption: "su 14 h di obiettivo · lun–gio", series: 1, trend: Some((7, 2.0, 4.0)), bar: None, glyph: "◷" },
];

fn kpi(t: &Tok, k: &Kpi, i: usize) -> El {
    let c = t.series[k.series];
    let icon = row().size(30.0, 30.0).radius(10.0).center().fill(c.alpha(0.16)).border(1.0, c.alpha(0.3))
        .child(text(k.glyph).font(T::BODY.font(600.0)).color(c));
    let head = row().w_full().gap(10.0).center_y().child(icon).child(text(k.label).font(T::SMALL.font(500.0)).color(t.fg2));
    let value = row().gap(6.0).items_end()
        .child(text(k.value).font(T::DISPLAY.style()).color(t.fg))
        .child(text(k.unit).font(T::SMALL.style()).color(t.fg3).pb(5.0))
        .child(el().grow(1.0))
        .children(k.delta.map(|d| pill(t, d, Some(t.ok))));
    let foot = match (k.trend, k.bar) {
        (Some((n, ph, b)), _) => sparkline(&spark(n, ph, b), 240.0, 34.0, c),
        (_, Some(f)) => el().w_full().h(8.0).radius(4.0).fill(t.raised)
            .child(el().w_frac(f).h_full().radius(4.0).fill(c)),
        _ => el(),
    };
    card(t, &format!("kpi{i}")).gap(8.0)
        .child(head).child(value).child(foot)
        .child(text(k.caption).font(T::SMALL.style()).color(t.fg3))
}

fn aura(c: Color, x: f32, y: f32, r: f32) -> El {
    el().absolute(x - r, y - r).size(2.0 * r, 2.0 * r)
        .radial_gradient([0.5, 0.5], r, [(0.0, c), (1.0, c.alpha(0.0))])
}

pub fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok();
    let kpis = KPIS.iter().enumerate().fold(el().w_full().equal_columns(4).gap(16.0), |r, (i, k)| r.child(kpi(&t, k, i)));
    let page = col().w_full().h_full().padding(t.page_pad).gap(t.gutter)
        .child(header(&t)).child(hero(&t, s)).child(resume(&t)).child(kpis);
    el().key("root").w_full().h_full().fill(t.bg)
        .child(aura(t.primary.alpha(t.aura), 220.0, 120.0, 420.0))
        .child(aura(t.series[2].alpha(t.aura * 0.8), 1120.0, 520.0, 380.0))
        .child(aura(t.series[3].alpha(t.aura * 0.6), 640.0, 760.0, 300.0))
        .child(page)
}

fn main() {
    if let Some(n) = std::env::var("RUNE_DASH_BENCH").ok().and_then(|v| v.parse().ok()) {
        bench::run(n);
        return;
    }
    rune::run(AppSpec::<State> {
        fonts: FONTS,
        families: FAMILIES,
        scenes: &[("tick", |s| s.tick = 1)],
        ..AppSpec::new("Kosmos Dashboard (Rune)", SIZE, State::default, view)
    });
}
