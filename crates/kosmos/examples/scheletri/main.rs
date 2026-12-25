//! Gli scheletri di schermata (CONTRATTI §C7, `docs/ricette/`), uno alla volta a finestra piena:
//! `KOSMOS_SCHELETRO=<ricetta> cargo run --features examples --example scheletri` (guscio, pagina-dashboard, master-detail, banco-strumenti,
//! vista-dati, impostazioni, stati; default il primo). `KOSMOS_THEME=mono`, `KOSMOS_LIGHT=1`, `KOSMOS_SMOKE_SECS=n`.
//! I file accanto a questo sono ciò che `scripts/nuova-schermata.sh` copia in un'app.

mod viste;

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::*;

struct Vista(AnyView);

impl Render for Vista {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        div().id("scheletro").size_full().overflow_y_scroll().bg(k.palette().desk).text_color(k.palette().fg).font_family(k.theme.fonts.ui).text_size(k.theme.type_scale.body.size).child(self.0.clone())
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
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, window_size(size(px(1280.), px(800.))), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let opened = open_window(options, cx, |window, cx| {
            let want = std::env::var("KOSMOS_SCHELETRO").unwrap_or_default();
            let view = viste::per_nome(&want, window, cx);
            overlays::root(cx.new(|_| Vista(view)), window, cx)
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
