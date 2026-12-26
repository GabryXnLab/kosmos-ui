//! Vetrina dei componenti, una pagina per gruppo (un file per pagina: si aggiungono senza toccare le altre).
//! `KOSMOS_THEME=mono` per Riftgate Mono, `KOSMOS_THEME=iris` per Iris, `KOSMOS_LIGHT=1` per il chiaro, `KOSMOS_CONTRAST=1` alto contrasto, `KOSMOS_TEXT_SCALE=1.25` scala del testo, `KOSMOS_SYSTEM=1` segue il sistema (aspetto, movimento, contrasto, scala), `KOSMOS_DENSITY=compatta|comoda` forza la densità della spaziatura (entrambi i preset comodi dal 2026-11-25), `KOSMOS_PROFILE=lite` profilo di resa leggero, `KOSMOS_PAGE=<n>` apre la pagina n,
//! `KOSMOS_SMOKE_SECS=<n>` chiude dopo n secondi, `KOSMOS_REDUCED_MOTION=1` spegne il movimento,
//! `KOSMOS_FRAME_STATS=1` stampa i tempi CPU dei fotogrammi alla chiusura, `KOSMOS_TOKENS=<file.toml>` ricarica i token a caldo
//! `KOSMOS_LANG=en` mette in inglese i testi dei componenti (`Labels::english`), `KOSMOS_TAB`/`KOSMOS_OPEN`/`KOSMOS_NARROW` guidano la pagina Monitor
//! (`kosmos::dev_tokens`; `KOSMOS_TOKENS_DUMP=<file>` scrive il preset e chiude); `KOSMOS_DUMP_TREE=<file.json>` scrive l'albero dei controlli (`kosmos::inspect`);
//! `KOSMOS_FORCE_STATE=hover|press|focus|disabled` disegna tutti i controlli del nucleo in quello stato (`kosmos::interact`).

mod frame_timer;
mod pagine;

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

use pagine::{Page, overlay};

struct Vetrina {
    pages: Vec<Page>,
    current: usize,
}

impl Vetrina {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let pages = pagine::all(window, cx);
        let current = std::env::var("KOSMOS_PAGE").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(pages.len() - 1);
        Self { pages, current }
    }
}

impl Render for Vetrina {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let stats = std::env::var_os("KOSMOS_FRAME_STATS").is_some();
        let p = *k.palette();
        // KOSMOS_RAIL_COMPACT=1: rail a sole icone (S-14), come nella schermata di studio di Athena.
        let compact = std::env::var_os("KOSMOS_RAIL_COMPACT").is_some();
        let nav = Rail::new().compact(compact).children(self.pages.iter().enumerate().map(|(i, pg)| {
            NavItem::new(("page", i), pg.icon, pg.title).compact(compact).active(self.current == i).on_click(cx.listener(move |t, _, _, cx| {
                t.current = i;
                cx.notify();
            }))
        }));
        div()
            .id("vetrina")
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), |_, w, cx| w.dispatch_action(Back.boxed_clone(), cx))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Forward), |_, w, cx| w.dispatch_action(Forward.boxed_clone(), cx))
            .size_full()
            .flex()
            .bg(p.desk)
            .text_color(p.fg)
            .font_family(k.theme.fonts.ui)
            .text_size(k.theme.type_scale.body.size)
            .child(div().h_full().flex().child(nav))
            .child(
                div()
                    .id("scroll")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_6()
                    .child(if stats { frame_timer::FrameTimer(self.pages[self.current].view.clone().into_any_element()).into_any_element() } else { self.pages[self.current].view.clone().into_any_element() }),
            )
    }
}

fn main() {
    let smoke = std::env::var("KOSMOS_SMOKE_SECS").ok().and_then(|v| v.parse::<u64>().ok());
    let mut theme = match std::env::var("KOSMOS_THEME").as_deref() {
        Ok("mono") => presets::riftgate_mono(),
        Ok("iris") => presets::iris(),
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
        // Le catture sono deterministiche: ogni preferenza è forzata dall'ambiente; `KOSMOS_SYSTEM=1` le lascia al sistema.
        let system = std::env::var("KOSMOS_SYSTEM").is_ok_and(|v| v == "1");
        let forced = |v: bool| (!system).then_some(v);
        install_system(
            theme,
            SystemOptions {
                dark: forced(dark),
                reduce_motion: forced(std::env::var("KOSMOS_REDUCED_MOTION").is_ok_and(|v| v == "1")),
                high_contrast: forced(std::env::var("KOSMOS_CONTRAST").is_ok_and(|v| v == "1")),
                text_scale: (!system).then(|| std::env::var("KOSMOS_TEXT_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.)),
                ..Default::default()
            },
            cx,
        );
        if std::env::var("KOSMOS_PROFILE").is_ok_and(|v| v == "lite") {
            kosmos::set_render_profile(kosmos::RenderProfile::Lite, cx);
        }
        set_labels(if std::env::var("KOSMOS_LANG").is_ok_and(|v| v == "en") { Labels::english() } else { pagine::launcher::tool_lexicon() }, cx);
        interact::set_forced(interact::ForcedState::from_env());
        dev_tokens::watch_from_env(cx);
        overlays::bind_keys(cx);
        bind_navigation_keys(cx);
        overlays::on_open_palette(cx, |_| overlay::commands(), |id, w, cx| {
            overlays::toast(overlays::Toast::new(format!("Eseguito: {id}")).tone(Tone::Ok), w, cx)
        });
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1360.), px(860.))), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some("Kosmos — vetrina".into()), ..Default::default() }),
            ..Default::default()
        };
        let opened = open_window(options, cx, |window, cx| {
            follow_window_appearance(window, cx);
            let vetrina = cx.new(|cx| Vetrina::new(window, cx));
            kosmos::inspect::dump_on_env(window, cx);
            overlays::root(vetrina, window, cx)
        });
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("[vetrina] finestra non aperta: {e}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        if let Some(n) = smoke {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_secs(n)).await;
                cx.update(|cx| {
                    if std::env::var_os("KOSMOS_FRAME_STATS").is_some() {
                        frame_timer::report(&std::env::var("KOSMOS_PAGE").unwrap_or_default());
                    }
                    cx.quit()
                });
            })
            .detach();
        }
    });
}
