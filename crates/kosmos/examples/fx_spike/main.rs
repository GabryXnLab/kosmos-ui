//! Spike S-10, strada A (`kosmos::fx`): gradiente radiale, conico, rumore, maschera sfumata e vetro su sfondo statico
//! calcolati in CPU e dipinti come immagine in cache. Esito e misure: `docs/f0/SPIKE-A.md`.
//!
//! `KOSMOS_FX_BENCH=1` banco senza finestra · `KOSMOS_FX=0` stessa disposizione senza immagini (riferimento) ·
//! `KOSMOS_SCALE=2` fattore di scala forzato · `KOSMOS_FX_RESIZE=1` ridimensiona la finestra ogni 600 ms ·
//! `KOSMOS_FRAME_STATS=1` tempi CPU dei fotogrammi (ridisegno continuo) · `KOSMOS_SMOKE_SECS`, `KOSMOS_THEME`, `KOSMOS_LIGHT`.

mod bench;
mod effects;
mod fx;
#[path = "../vetrina/frame_timer.rs"]
mod frame_timer;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

const GAP: f32 = 24.;
const CAPTION: f32 = 22.;

struct Cache {
    key: (u32, u32, u32, bool),
    bg: Arc<RenderImage>,
    cards: Vec<(Arc<RenderImage>, f64)>,
}

struct Spike {
    fx: bool,
    stats: bool,
    cache: Option<Cache>,
}

/// Carte 3×2 centrate, larghe al più 400 px con rapporto 5:3.
fn layout(vw: f32, vh: f32) -> (f32, f32, Vec<Point<f32>>) {
    let cw = ((vw - 4. * GAP) / 3.).min(400.).floor();
    let ch = (cw * 0.6).floor();
    let (x0, y0) = (((vw - 3. * cw - 2. * GAP) / 2.).floor(), ((vh - 2. * (ch + CAPTION) - GAP) / 2.).max(GAP).floor());
    let pts = (0..6).map(|i| Point { x: x0 + (i % 3) as f32 * (cw + GAP), y: y0 + (i / 3) as f32 * (ch + CAPTION + GAP) }).collect();
    (cw, ch, pts)
}

impl Spike {
    fn regenerate(&mut self, vw: f32, vh: f32, window: &mut Window, cx: &App) {
        let scale = window.scale_factor();
        let k = Kosmos::get(cx);
        let key = ((vw * scale) as u32, (vh * scale) as u32, (scale * 100.) as u32, k.dark);
        if self.cache.as_ref().is_some_and(|c| c.key == key) {
            return;
        }
        let t = Instant::now();
        let p = k.palette();
        let (w, h) = (key.0 as usize, key.1 as usize);
        let bg = effects::scene(p, w, h, scale);
        let (cw, ch, pts) = layout(vw, vh);
        let (pw, ph) = ((cw * scale) as usize, (ch * scale) as usize);
        let cards: Vec<_> = (0..6)
            .map(|i| {
                let (x, y) = ((pts[i].x * scale) as usize, (pts[i].y * scale) as usize);
                let m = effects::card(i, p, pw, ph, scale, || bg.crop(x, y, pw, ph));
                (m.image, m.ms)
            })
            .collect();
        let bg_image = bg.to_image();
        let bytes = bg.image_bytes() + 6 * pw * ph * 4;
        // Senza drop_image le tessere delle immagini vecchie restano nell'atlante della GPU.
        if let Some(old) = self.cache.take() {
            let _ = window.drop_image(old.bg);
            old.cards.into_iter().for_each(|(img, _)| drop(window.drop_image(img)));
        }
        let ms: Vec<String> = cards.iter().map(|c| format!("{:.1}", c.1)).collect();
        eprintln!("[fx] rigenerazione {w}×{h} @{scale}x: {:.1} ms (carte {}), {} KiB", t.elapsed().as_secs_f64() * 1e3, ms.join(" / "), bytes / 1024);
        self.cache = Some(Cache { key, bg: bg_image, cards });
    }
}

impl Render for Spike {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vs = window.viewport_size();
        let (vw, vh) = (f32::from(vs.width), f32::from(vs.height));
        if self.fx {
            self.regenerate(vw, vh, window, cx);
        }
        if self.stats {
            window.request_animation_frame();
        }
        let k = *Kosmos::get(cx);
        let (p, s) = (*k.palette(), k.theme.shape);
        let (cw, ch, pts) = layout(vw, vh);
        let mut root = div().relative().size_full().bg(p.desk).text_color(p.fg).font_family(k.theme.fonts.ui).text_size(k.theme.type_scale.body.size);
        if let Some(c) = self.cache.as_ref().filter(|_| self.fx) {
            root = root.child(img(c.bg.clone()).absolute().top_0().left_0().w(px(vw)).h(px(vh)));
        }
        for (i, pt) in pts.iter().enumerate() {
            let mut card = div().absolute().left(px(pt.x)).top(px(pt.y)).w(px(cw)).h(px(ch)).rounded(s.r_lg);
            let mut caption = effects::NAMES[i].to_string();
            match self.cache.as_ref().filter(|_| self.fx) {
                Some(c) => {
                    card = card.child(img(c.cards[i].0.clone()).absolute().inset_0().size_full().rounded(s.r_lg));
                    caption = format!("{caption} · {:.1} ms", c.cards[i].1);
                }
                None => card = card.bg(p.surface),
            }
            if i >= 4 {
                card = card.border_1().border_color(p.line).child(div().absolute().inset_0().p_4().flex().flex_col().gap_1().child("Vetro su sfondo noto").child(div().text_color(p.fg2).child("testo vivo sopra l'immagine")));
            }
            root = root.child(card).child(div().absolute().left(px(pt.x)).top(px(pt.y + ch + 4.)).text_color(p.fg2).child(caption));
        }
        if self.stats { frame_timer::FrameTimer(root.into_any_element()).into_any_element() } else { root.into_any_element() }
    }
}

fn main() {
    if std::env::var("KOSMOS_FX_BENCH").is_ok() {
        bench::run();
        return;
    }
    let smoke = std::env::var("KOSMOS_SMOKE_SECS").ok().and_then(|v| v.parse::<u64>().ok());
    let theme = if std::env::var("KOSMOS_THEME").is_ok_and(|v| v == "mono") { presets::riftgate_mono() } else { presets::athena() };
    let dark = std::env::var("KOSMOS_LIGHT").is_err();
    let scale = std::env::var("KOSMOS_SCALE").ok().and_then(|v| v.parse::<f32>().ok());
    let resize = std::env::var("KOSMOS_FX_RESIZE").is_ok();
    let stats = std::env::var_os("KOSMOS_FRAME_STATS").is_some();
    let fx_on = std::env::var("KOSMOS_FX").map_or(true, |v| v != "0");
    application().with_assets(AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(theme, dark, cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1440.), px(900.))), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some("Kosmos — fx spike".into()), ..Default::default() }),
            ..Default::default()
        };
        let opened = open_window(options, cx, move |window, cx| {
            if let Some(f) = scale {
                window.set_scale_factor(f);
            }
            let spike = cx.new(|cx| {
                if resize {
                    cx.spawn_in(window, async move |_, cx| {
                        for i in 0..12 {
                            cx.background_executor().timer(Duration::from_millis(600)).await;
                            let to = if i % 2 == 0 { size(px(1100.), px(700.)) } else { size(px(1440.), px(900.)) };
                            if cx.update(|window, _| window.resize(to)).is_err() {
                                return;
                            }
                        }
                    })
                    .detach();
                }
                Spike { fx: fx_on, stats, cache: None }
            });
            overlays::root(spike, window, cx)
        });
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("[fx] finestra non aperta: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if let Some(n) = smoke {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_secs(n)).await;
                cx.update(|cx| {
                    if stats {
                        frame_timer::report(if fx_on { "fx" } else { "senza fx" });
                    }
                    cx.quit()
                });
            })
            .detach();
        }
    });
}
