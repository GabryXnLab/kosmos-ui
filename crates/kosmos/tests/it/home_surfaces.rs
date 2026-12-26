//! Sfondo e superfici traslucide: si disegnano ferme, spostate e fuori da uno sfondo, e a schermo fermo non chiedono fotogrammi.

use gpui_kit::prelude::*;
use gpui_kit::{Context, TestAppContext, Window, div, px};
use kosmos::{Backdrop, Glass, GlassSurface, Kosmos, Wallpaper, presets};

struct View {
    wallpaper: Wallpaper,
    x: f32,
    renders: usize,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders += 1;
        let surface = |id: &'static str, kind| GlassSurface::new(id).kind(kind).w(px(200.)).h(px(80.)).child("testo");
        div()
            .size_full()
            .child(surface("fuori", Glass::Card))
            .child(div().w_full().h(px(300.)).child(Backdrop::new("sfondo", &self.wallpaper).child(div().pl(px(self.x)).child(surface("dentro", Glass::Dock)))))
    }
}

#[gpui_kit::test]
fn surfaces_settle_after_moving(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        kosmos::install(presets::respiro(), true, cx);
    });
    let (view, cx) = cx.add_window_view(|_, cx| {
        let p = *Kosmos::get(cx).palette();
        View { wallpaper: Wallpaper::gradient([p.bg, p.accent]), x: 0., renders: 0 }
    });
    cx.run_until_parked();
    for x in [10., 20., 30.] {
        view.update(cx, |v, cx| {
            v.x = x;
            cx.notify();
        });
        cx.run_until_parked();
    }
    let still = view.update(cx, |v, _| v.renders);
    cx.run_until_parked();
    assert_eq!(view.update(cx, |v, _| v.renders), still, "a schermo fermo nessun fotogramma");
}
