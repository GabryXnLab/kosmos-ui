use gpui_kit::{Pixels, px};

use super::{ListItem, filter_items, is_compact, step_position};

fn items() -> Vec<ListItem> {
    vec![
        ListItem::new("a", "Analisi 1").subtitle("Limiti e derivate"),
        ListItem::new("b", "Fisica 1"),
        ListItem::new("c", "Geometria").subtitle("Algebra lineare"),
    ]
}

#[test]
fn empty_query_keeps_all_in_order() {
    assert_eq!(filter_items(&items(), ""), vec![0, 1, 2]);
    assert_eq!(filter_items(&items(), "  "), vec![0, 1, 2]);
}

#[test]
fn matches_title_and_subtitle_case_insensitive() {
    assert_eq!(filter_items(&items(), "FISICA"), vec![1]);
    assert_eq!(filter_items(&items(), "lineare"), vec![2]);
    assert_eq!(filter_items(&items(), "xyz"), Vec::<usize>::new());
}

#[test]
fn step_clamps_at_ends_and_starts_from_edges() {
    assert_eq!(step_position(None, 1, 3), Some(0));
    assert_eq!(step_position(None, -1, 3), Some(2));
    assert_eq!(step_position(Some(2), 1, 3), Some(2));
    assert_eq!(step_position(Some(0), -1, 3), Some(0));
    assert_eq!(step_position(Some(1), 1, 3), Some(2));
    assert_eq!(step_position(None, 1, 0), None);
}

#[test]
fn compact_follows_the_container_width_against_the_threshold() {
    assert!(is_compact(px(599.), px(600.)));
    assert!(!is_compact(px(600.), px(600.)));
    assert!(!is_compact(px(1400.), px(600.)));
}

#[gpui_kit::test]
fn reloading_the_items_keeps_the_shift_anchor(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::prelude::*;
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let (md, vcx) = cx.add_window_view(|w, cx| super::MasterDetail::new("md", items(), None, |_, _, _| gpui_kit::div().into_any_element(), w, cx).multi_select());
    vcx.update(|_, cx| {
        md.update(cx, |m, cx| {
            // Clic su «c», Maiusc+clic su «b»: l'àncora resta «c».
            m.pick(2, false, false, cx);
            m.pick(1, false, true, cx);
            let mut more = items();
            more.push(ListItem::new("d", "Storia"));
            m.set_items(more, cx);
            m.pick(3, false, true, cx);
            assert_eq!(m.selected_ids(), ["c", "d"]);
        });
    });
}

struct Framed {
    md: gpui_kit::Entity<super::MasterDetail>,
    width: f32,
}

impl gpui_kit::Render for Framed {
    fn render(&mut self, _: &mut gpui_kit::Window, _: &mut gpui_kit::Context<Self>) -> impl gpui_kit::IntoElement {
        use gpui_kit::prelude::*;
        gpui_kit::div().w(px(self.width)).h(px(300.)).child(self.md.clone())
    }
}

#[gpui_kit::test]
fn selection_scroll_and_focus_survive_one_and_two_columns(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::prelude::*;
    use gpui_kit::{VisualTestContext, div, point};
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::install(crate::presets::athena(), true, cx);
    });
    let window = cx.add_window(|window, cx| {
        let items = (0..40).map(|i| ListItem::new(format!("v{i}"), format!("Voce {i}"))).collect();
        let detail = |_: &ListItem, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| div().h(px(2000.)).into_any_element();
        Framed { md: cx.new(|cx| super::MasterDetail::new("md", items, None, detail, window, cx)), width: 1000. }
    });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(gpui_kit::size(px(1200.), px(400.)));
    let md = window.read_with(&vcx, |h, _| h.md.clone()).unwrap();
    let draw = |vcx: &mut VisualTestContext| {
        for _ in 0..3 {
            vcx.update(|w, _| w.refresh());
            vcx.run_until_parked();
        }
    };
    let width = |vcx: &mut VisualTestContext, w: f32| {
        window.update(vcx, |h, _, cx| {
            h.width = w;
            cx.notify();
        })
        .unwrap();
        draw(vcx);
    };
    draw(&mut vcx);
    vcx.update(|_, cx| {
        md.update(cx, |m, cx| {
            m.pick(5, false, false, cx);
            m.focus_row.set(Some(5));
        })
    });
    draw(&mut vcx);
    let (list, detail) = vcx.update(|_, cx| {
        let m = md.read(cx);
        (m.scroll.clone(), m.detail_scroll.clone())
    });
    list.set_offset(point(px(0.), px(-100.)));
    detail.set_offset(point(px(0.), px(-200.)));
    draw(&mut vcx);
    let focused = |vcx: &mut VisualTestContext| vcx.update(|w, cx| md.read(cx).focus.contains_focused(w, cx));
    assert!(focused(&mut vcx), "la riga ha il focus");

    for _ in 0..2 {
        width(&mut vcx, 400.);
        assert_eq!(detail.offset().y, px(-200.), "dettaglio in una colonna");
        width(&mut vcx, 1000.);
        assert_eq!(vcx.update(|_, cx| md.read(cx).selected_ids()), ["v5"]);
        assert_eq!((list.offset().y, detail.offset().y), (px(-100.), px(-200.)));
        assert!(focused(&mut vcx), "il focus torna sulla riga");
    }

    // In una colonna, tornati all'elenco, un'altra voce parte dall'inizio.
    width(&mut vcx, 400.);
    vcx.update(|_, cx| md.update(cx, |m, cx| m.pick(7, false, false, cx)));
    draw(&mut vcx);
    assert_eq!(detail.offset().y, Pixels::ZERO);
}
