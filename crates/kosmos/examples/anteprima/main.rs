//! Riproduzione dell'anteprima approvata di Athena (`docs/anteprima.html`) con soli moduli e componenti Kosmos (K4):
//! guscio con le sei sezioni, una schermata per file. `KOSMOS_THEME=mono`, `KOSMOS_LIGHT=1`, `KOSMOS_SMOKE_SECS=n`
//! come la vetrina; `KOSMOS_SCREEN=<id>` apre la schermata `id` (oggi, studio, ripasso, strumenti, materie, profilo).

mod dati;
mod materie;
mod oggi;
mod profilo;
mod ripasso;
mod strumenti;
mod studio;

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Command};
use kosmos::*;

const SCREENS: [&str; 6] = ["oggi", "studio", "ripasso", "strumenti", "materie", "profilo"];

struct Anteprima {
    section: SharedString,
    views: [AnyView; 6],
}

impl Anteprima {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let section = std::env::var("KOSMOS_SCREEN").ok().filter(|s| SCREENS.contains(&s.as_str())).unwrap_or_else(|| "oggi".into());
        let views = [
            cx.new(|cx| oggi::Oggi::new(window, cx)).into(),
            cx.new(|cx| studio::Studio::new(window, cx)).into(),
            cx.new(|cx| ripasso::Ripasso::new(window, cx)).into(),
            cx.new(|cx| strumenti::Strumenti::new(window, cx)).into(),
            cx.new(|cx| materie::Materie::new(window, cx)).into(),
            cx.new(|cx| profilo::Profilo::new(window, cx)).into(),
        ];
        Self { section: section.into(), views }
    }
}

impl Render for Anteprima {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = [
            Section::new("oggi", "Oggi", IconName::Sun),
            Section::new("studio", "Studio", IconName::BookOpen),
            Section::new("ripasso", "Ripasso", IconName::Layers).badge("14"),
            Section::new("strumenti", "Strumenti", IconName::LayoutGrid),
            Section::new("materie", "Materie e fonti", IconName::Folder),
            Section::new("profilo", "Profilo", IconName::User),
        ];
        let i = SCREENS.iter().position(|s| *s == self.section.as_ref()).unwrap_or(0);
        let this = cx.entity();
        AppShell::new("Athena", self.section.clone())
            .sections(sections)
            .search_hint("Cerca, apri o chiedi qualcosa…")
            .rail_footer(dati::rail_subjects(cx))
            .on_select(move |id, _, cx| this.update(cx, |a, cx| { a.section = id.clone(); cx.notify(); }))
            .action(IconButton::new("settings", IconName::Settings, "Impostazioni"))
            .content(self.views[i].clone())
    }
}

fn main() {
    let smoke = std::env::var("KOSMOS_SMOKE_SECS").ok().and_then(|v| v.parse::<u64>().ok());
    let theme = if std::env::var("KOSMOS_THEME").is_ok_and(|v| v == "mono") { presets::riftgate_mono() } else { presets::athena() };
    let dark = std::env::var("KOSMOS_LIGHT").is_err();
    application().with_assets(AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        register_fonts(cx);
        install(theme, dark, cx);
        overlays::bind_keys(cx);
        overlays::on_open_palette(
            cx,
            |_| {
                vec![
                    Command::new("oggi", "Vai a Oggi", "Vai").icon(IconName::Sun),
                    Command::new("studio", "Continua con il tutor", "Studio").icon(IconName::BookOpen),
                    Command::new("ripasso", "Ripassa le carte di oggi", "Ripasso").icon(IconName::Layers),
                ]
            },
            |id, w, cx| overlays::toast(overlays::Toast::new(format!("Eseguito: {id}")), w, cx),
        );
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1280.), px(820.))), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opened = open_window(options, cx, |window, cx| {
            let app = cx.new(|cx| Anteprima::new(window, cx));
            overlays::root(app, window, cx)
        });
        cx.spawn(async move |cx| {
            if opened.await.is_err() {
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
