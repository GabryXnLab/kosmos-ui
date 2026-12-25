//! App finta «Oggi / Studio / Ripasso / Strumenti» composta solo da moduli: il criterio di K3b è che la
//! schermata (da `// --- schermata` a `// --- fine schermata`) stia sotto le 60 righe, senza una riga di stile.
//! `KOSMOS_THEME=mono`, `KOSMOS_LIGHT=1`, `KOSMOS_SMOKE_SECS=n` come la vetrina; finestra stretta (< 820 px) = dock.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::overlays::{self, Command};
use kosmos::*;

// --- schermata
struct Demo {
    section: SharedString,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sections = [
            Section::new("oggi", "Oggi", IconName::LayoutDashboard).badge("3"),
            Section::new("studio", "Studio", IconName::BookOpen),
            Section::new("ripasso", "Ripasso", IconName::Calendar),
            Section::new("strumenti", "Strumenti", IconName::Terminal),
            Section::new("profilo", "Profilo", IconName::User).separated(),
            Section::new("impostazioni", "Impostazioni", IconName::Settings),
        ];
        let dark = Kosmos::get(cx).palette().dark;
        let page = match self.section.as_ref() {
            "oggi" => Page::new("Oggi").eyebrow("Lunedì").subtitle("Tre cose da fare prima di cena")
                .action(Button::new("new", "Nuova sessione").variant(ButtonVariant::Primary).icon(IconName::Plus))
                .child(CardGrid::new().items(["Analisi 1", "Fisica 1", "Algebra lineare", "Chimica"].map(topic))),
            "studio" => Page::new("Studio").state(PageState::empty("Nessuna fonte").detail("Aggiungi un PDF o una foto degli appunti")
                .action(Button::new("add", "Aggiungi fonte").icon(IconName::Plus))),
            "ripasso" => Page::new("Ripasso").state(PageState::Loading),
            _ => Page::new("Strumenti").state(PageState::error("Motore non raggiungibile").detail("Riprova fra poco")
                .action(Button::new("retry", "Riprova"))),
        };
        let this = cx.entity();
        AppShell::new("Athena", self.section.clone())
            .sections(sections)
            .on_select(move |id, _, cx| this.update(cx, |d, cx| { d.section = id.clone(); cx.notify(); }))
            .logo(IconTile::new(IconName::Sparkles).size(TileSize::Xs))
            .rail_header(div().flex().items_center().gap_2().child(IconTile::letter("Marco").size(TileSize::Sm)).child(kosmos::Text::body_strong("Marco Rossi")))
            .action(ThemeToggle::new(dark).on_click(|_, cx| install(Kosmos::get(cx).theme, !Kosmos::get(cx).palette().dark, cx)))
            .action(Avatar::new("Marco Rossi"))
            .content(page)
    }
}

fn topic(name: &'static str) -> impl IntoElement {
    div().flex().flex_col().gap_3().child(SectionHeader::new(name).eyebrow("Materia")).child(ProgressBar::new(Some(0.6)))
}
// --- fine schermata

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
            |_| vec![Command::new("oggi", "Vai a Oggi", "Vai").icon(IconName::LayoutDashboard)],
            |id, w, cx| overlays::toast(overlays::Toast::new(format!("Eseguito: {id}")), w, cx),
        );
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1180.), px(780.))), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opened = open_window(options, cx, |window, cx| {
            let demo = cx.new(|_| Demo { section: "oggi".into() });
            overlays::root(demo, window, cx)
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
