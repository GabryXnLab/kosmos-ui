//! L'ora grande del blocco: cifre a riquadro fisso, spaziatura stretta e corpo secondo la larghezza della finestra.

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, IntoElement, Render, Size, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect;
use kosmos::touch::LockClock;
use kosmos::{install, presets};

struct View;

const TIMES: [&str; 5] = ["00", "000", "11:11", "20:48", "9:41"];

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().items_start().children(TIMES.map(|t| LockClock::new(t, t)))
    }
}

fn measure(time: &str) -> Size<gpui_kit::Pixels> {
    let nodes = inspect::nodes();
    nodes.iter().find(|n| n.probe.text.as_deref() == Some(time)).unwrap_or_else(|| panic!("manca «{time}»: {nodes:?}")).bounds.size
}

#[gpui_kit::test]
fn fixed_digits_and_size_per_width(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let v = cx.new(|_| View);
        gpui_kit::base::Root::new(v, window, cx)
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    inspect::set_active(true);
    for (width, body) in [(400., 86.), (800., 136.), (1200., 116.)] {
        vcx.simulate_resize(size(px(width), px(900.)));
        for _ in 0..2 {
            inspect::clear();
            vcx.update(|w, _| w.refresh());
            vcx.run_until_parked();
        }
        // Una cifra in più allarga di un riquadro meno la spaziatura, qualunque sia il font.
        let step = f32::from(measure("000").width - measure("00").width);
        assert!((step - body * (0.624 - 0.05)).abs() <= 1.5, "{width}: {step}");
        let height = f32::from(measure("00").height);
        assert!((height - body * 0.94).abs() <= 1.5, "{width}: {height}");
        assert_eq!(measure("11:11"), measure("20:48"), "{width}");
    }
    inspect::set_active(false);
}
