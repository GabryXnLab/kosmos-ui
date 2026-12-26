//! Pagina «Home mobile»: lo sfondo a tutta area e le superfici traslucide che vi poggiano, nelle quattro forme.

use gpui_kit::prelude::*;
use gpui_kit::*;
use kosmos::Text;
use kosmos::*;

pub struct HomeMobilePage {
    dark: Option<bool>,
    wallpaper: Wallpaper,
}

impl HomeMobilePage {
    pub fn new() -> Self {
        Self { dark: None, wallpaper: Wallpaper::gradient([]) }
    }
}

impl Render for HomeMobilePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Kosmos::get(cx).palette();
        // Lo sfondo si rifà solo al cambio di aspetto, non a ogni disegno.
        if self.dark.replace(p.dark) != Some(p.dark) {
            self.wallpaper = Wallpaper::gradient([p.bg, p.accent, p.highlight, p.bg, p.info].map(|c| p.disabled_of(c, p.bg)));
        }
        let scheda = |id: &'static str, kind, title: &'static str| {
            GlassSurface::new(id).kind(kind).flex().flex_col().justify_center().p_5().child(Text::h3(title)).child(Text::caption("sfondo sfocato una volta sola"))
        };
        div().w_full().h(px(620.)).child(
            Backdrop::new("hm-sfondo", &self.wallpaper).child(
                div()
                    .size_full()
                    .p_8()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(div().flex().gap_4().child(scheda("hm-card", Glass::Card, "Scheda").flex_1().h(px(138.))).child(scheda("hm-strong", Glass::Strong, "Pannello").flex_1().h(px(138.))))
                    .child(div().flex_1())
                    .child(scheda("hm-pill", Glass::Pill, "Pillola").h(px(72.)))
                    .child(div().flex().justify_center().child(scheda("hm-dock", Glass::Dock, "Dock").w(px(420.)).h(px(92.)))),
            ),
        )
    }
}
