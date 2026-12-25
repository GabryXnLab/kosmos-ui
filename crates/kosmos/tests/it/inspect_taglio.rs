//! Testo troncato, testo ritagliato e area di scorrimento nell'albero di `kosmos::inspect`.
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement, Render, ScrollHandle, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Extent, Probe, Role, ScrollAxis, Inspect as _};
use kosmos::{Button, install, presets};

const LUNGO: &str = "un testo decisamente troppo lungo per stare in ottanta pixel di larghezza";

struct Vista(ScrollHandle);

/// Una riga-nodo larga 80 px col testo dato.
fn riga(id: &'static str, contenitore: gpui_kit::Div, testo: &'static str) -> gpui_kit::Div {
    div().w(px(80.)).h(px(30.)).flex_none().probe(move || Probe::new(Role::ListItem).text(id).id(&gpui_kit::ElementId::from(id))).child(contenitore.child(inspect::text(testo)))
}

impl Render for Vista {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let area = div()
            .id("area")
            .h(px(40.))
            .w(px(200.))
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&self.0)
            .child(riga("dentro", div(), "ok"))
            .child(riga("sotto", div(), "ok"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(riga("troncato", div().truncate(), LUNGO))
            .child(riga("ritagliato", div().overflow_hidden().whitespace_nowrap(), LUNGO))
            .child(riga("intero", div().truncate(), "ok"))
            .child(Button::new("lungo", LUNGO).wrap(true).w(px(120.)).truncate())
            .child(Button::new("corto", "Ok"))
            .child(inspect::scroll_area(area, "area", ScrollAxis::Y, Extent::Handle(self.0.clone())))
    }
}

#[gpui_kit::test]
fn l_albero_distingue_troncato_ritagliato_e_area_di_scorrimento(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::athena(), true, cx);
    });
    let window = cx.add_window(|_, _| Vista(ScrollHandle::new()));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(600.), px(400.)));
    vcx.run_until_parked();
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();

    let nodes = inspect::nodes();
    let find = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));
    let segni = |id: &str| (find(id).truncated, find(id).clipped);
    assert_eq!(segni("troncato"), (Some(true), Some(false)));
    assert_eq!(segni("ritagliato"), (Some(false), Some(true)));
    assert_eq!(segni("intero"), (Some(false), Some(false)));

    assert_eq!(find("lungo").truncated, Some(true), "bottone col testo troncato");
    assert_eq!(segni("corto"), (Some(false), Some(false)), "bottone col testo intero");

    assert!(find("intero").scroll.is_none(), "fuori dall'area");
    let s = find("dentro").scroll.clone().expect("dentro l'area");
    assert_eq!((s.id.as_ref(), s.axis), ("area", ScrollAxis::Y));
    assert_eq!(s.visible, size(px(200.), px(40.)));
    assert_eq!(s.total, Some(size(px(200.), px(60.))));

    let json = inspect::to_json(size(px(600.), px(400.)), px(24.));
    assert!(json.contains(r#""truncated": true, "clipped": false"#) && json.contains(r#""axis": "y""#) && json.contains(r#""texts": ["#), "{json}");
    inspect::set_active(false);
}
