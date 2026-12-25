use gpui_kit::prelude::*;
use gpui_kit::*;
use crate::TypeStyled;

use crate::Kosmos;

/// Radice della finestra di sistema di un pannello staccato: fondo e font del tema, il contenuto riempie.
pub struct DetachedRoot {
    view: AnyView,
}

impl Render for DetachedRoot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let k = *Kosmos::get(cx);
        let p = *k.palette();
        div().size_full().bg(p.bg).text_color(p.fg).font_family(k.theme.fonts.ui).type_style(k.theme.type_scale.body, None).child(self.view.clone())
    }
}

/// Apre `view` in una finestra di sistema propria. `on_close` parte quando l'utente la chiude: lì il chiamante
/// rimette il contenuto dove stava (un'entità non si disegna in due finestre insieme, quindi il posto d'origine
/// resta vuoto finché la finestra esiste). La finestra si apre in modo asincrono: l'esito arriva dal `Task`, che va
/// atteso o staccato con `detach()`: lasciarlo cadere annulla l'apertura.
pub fn detach_to_window(
    view: AnyView,
    title: impl Into<SharedString>,
    size: Size<Pixels>,
    on_close: impl Fn(&mut App) + 'static,
    cx: &mut App,
) -> Task<gpui_kit::Result<AnyWindowHandle>> {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        titlebar: Some(TitlebarOptions { title: Some(title.into()), ..Default::default() }),
        ..Default::default()
    };
    let opened = open_window(options, cx, |window, cx| {
        window.on_window_should_close(cx, move |_, cx| {
            on_close(cx);
            true
        });
        cx.new(|_| DetachedRoot { view })
    });
    cx.spawn(async move |_| opened.await.map(|(handle, _)| handle))
}
