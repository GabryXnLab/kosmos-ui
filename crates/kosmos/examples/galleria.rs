//! Galleria: una sola pagina della vetrina a finestra piena, per iterare su un componente senza la rail.
//! `KOSMOS_PAGE=<nome|indice>` (default la prima; nomi come nella rail della vetrina o il loro slug con i trattini, senza distinguere le maiuscole; uno sconosciuto esce con errore 2 elencando i validi),
//! `KOSMOS_THEME=mono|respiro`, `KOSMOS_LIGHT=1`, `KOSMOS_CONTRAST=1`, `KOSMOS_TEXT_SCALE=1.25`, `KOSMOS_DENSITY=compatta|comoda`, `KOSMOS_TOKENS=<file.toml>` (ricarica dei token a caldo),
//! `KOSMOS_SMOKE_SECS=<n>`, `KOSMOS_DUMP_TREE=<file.json>` (albero dei controlli, `kosmos::inspect`),
//! `KOSMOS_FORCE_STATE=hover|press|focus|disabled` (stato forzato dei controlli, `kosmos::interact`). Le pagine sono quelle della vetrina, incluse con `#[path]`.

#[path = "vetrina/pagine.rs"]
mod pagine;
#[path = "vetrina/scelta_pagina.rs"]
mod scelta_pagina;

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

struct Galleria {
    page: AnyView,
}

impl Galleria {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut pages = pagine::all(window, cx);
        let want = std::env::var("KOSMOS_PAGE").unwrap_or_default();
        let titles: Vec<&str> = pages.iter().map(|p| p.title).collect();
        let idx = scelta_pagina::resolve(&titles, &want).unwrap_or_else(|e| {
            eprintln!("[galleria] KOSMOS_PAGE: {e}");
            std::process::exit(2)
        });
        Self { page: pages.swap_remove(idx).view }
    }
}

impl Render for Galleria {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        div()
            .id("galleria")
            .size_full()
            .bg(p.desk)
            .text_color(p.fg)
            .font_family(k.theme.fonts.ui)
            .text_size(k.theme.type_scale.body.size)
            .child(div().id("scroll").size_full().min_h_0().overflow_y_scroll().p_6().child(self.page.clone()))
    }
}

/// `KOSMOS_LOG=1`: log di GPUI su stderr (scheda e backend scelti), li legge `scripts/gles30.sh`.
struct Stderr;

impl log::Log for Stderr {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("[{}] {}", r.level(), r.args());
        }
    }
    fn flush(&self) {}
}

fn main() {
    if std::env::var_os("KOSMOS_LOG").is_some() && log::set_logger(&Stderr).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    let smoke = std::env::var("KOSMOS_SMOKE_SECS").ok().and_then(|v| v.parse::<u64>().ok());
    let mut theme = match std::env::var("KOSMOS_THEME").as_deref() {
        Ok("mono") => presets::riftgate_mono(),
        Ok("respiro") => presets::respiro(),
        _ => presets::athena(),
    };
    match std::env::var("KOSMOS_DENSITY").as_deref() {
        Ok("compatta") => theme.space = Space::compact(),
        Ok("comoda") => theme.space = Space::comfortable(),
        _ => {}
    }
    let dark = std::env::var("KOSMOS_LIGHT").is_err();
    application().with_assets(AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(theme, dark, cx);
        set_accessibility(
            std::env::var("KOSMOS_CONTRAST").is_ok_and(|v| v == "1"),
            std::env::var("KOSMOS_TEXT_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.),
            cx,
        );
        set_labels(if std::env::var("KOSMOS_LANG").is_ok_and(|v| v == "en") { Labels::english() } else { pagine::launcher::tool_lexicon() }, cx);
        interact::set_forced(interact::ForcedState::from_env());
        dev_tokens::watch_from_env(cx);
        overlays::bind_keys(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1360.), px(860.))), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some("Kosmos — galleria".into()), ..Default::default() }),
            ..Default::default()
        };
        let opened = open_window(options, cx, |window, cx| {
            let galleria = cx.new(|cx| Galleria::new(window, cx));
            kosmos::inspect::dump_on_env(window, cx);
            overlays::root(galleria, window, cx)
        });
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("[galleria] finestra non aperta: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if let Some(n) = smoke {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_secs(n)).await;
                cx.update(|cx| cx.quit());
            })
            .detach();
        }
    });
}
