//! I controlli di scelta dell'aspetto: cursore di tinta, pallino, riquadro, righe raggruppate, sfondo tondo, ambito di tema.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Hsla, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Role};
use kosmos::touch::TouchSlider;
use kosmos::{Backdrop, ColorSwatch, Group, Kosmos, ListRow, SelectTile, SliderState, ThemeScope, Wallpaper, hue_stops, install, presets};

struct View {
    hue: Entity<SliderState>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().child(TouchSlider::new(&self.hue).id("tinta").label("Tinta").gradient(hue_stops()))
            .child(ColorSwatch::new("ambra", hue_stops()[1], "Ambra").selected(true))
            .child(ColorSwatch::new("verde", hue_stops()[3], "Verde"))
            .child(SelectTile::new("respiro", "Respiro").detail("Crepuscolo caldo").selected(true))
            .child(Group::plain().row(ListRow::new("rete", "Rete").on_click(|_, _, _| {})).row(ListRow::new("suono", "Suono").on_click(|_, _, _| {})))
    }
}

#[gpui_kit::test]
fn choice_controls_are_named_and_reachable(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let window = cx.add_window(|_, cx| View { hue: cx.new(|_| SliderState::new()) });
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    inspect::set_active(true);
    vcx.simulate_resize(size(px(390.), px(800.)));
    vcx.run_until_parked();
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    inspect::set_active(false);
    let node = |id: &str| nodes.iter().find(|n| n.probe.id.as_deref() == Some(id)).unwrap_or_else(|| panic!("manca {id}: {nodes:?}"));

    let hue = node("tinta");
    assert_eq!((hue.probe.role, hue.probe.label.as_deref(), hue.probe.interactive), (Role::Slider, Some("Tinta"), true));
    for (id, name, on) in [("ambra", "Ambra", true), ("verde", "Verde", false)] {
        let n = node(id);
        assert_eq!((n.probe.role, n.probe.text.as_deref(), n.probe.checked), (Role::Radio, Some(name), Some(on)));
        assert_eq!((n.bounds.size.width, n.bounds.size.height), (px(48.), px(48.)), "{id}");
    }
    let tile = node("respiro");
    assert_eq!((tile.probe.role, tile.probe.label.as_deref(), tile.probe.checked), (Role::Radio, Some("Respiro, Crepuscolo caldo"), Some(true)));
    assert_eq!(tile.bounds.size.width, px(390.));
    assert!(tile.bounds.size.height >= px(58.), "{:?}", tile.bounds);
    // A filo del riquadro (bordo di 1 px per lato) e separate da un filetto di 1 px.
    let (first, second) = (node("rete").bounds, node("suono").bounds);
    assert_eq!((first.size.width, second.size.width), (px(388.), px(388.)));
    assert_eq!(second.origin.y - (first.origin.y + first.size.height), px(1.));
}

/// Annota l'accento e l'aspetto che vede mentre si disegna.
#[derive(IntoElement)]
struct Seen(Rc<RefCell<Vec<(Hsla, bool)>>>);

impl RenderOnce for Seen {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let k = Kosmos::get(cx);
        self.0.borrow_mut().push((k.palette().accent, k.dark));
        div()
    }
}

struct Scoping(Rc<RefCell<Vec<(Hsla, bool)>>>);

impl Render for Scoping {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let wallpaper = Wallpaper::gradient(hue_stops());
        div()
            .size_full()
            .child(ThemeScope::new(Seen(self.0.clone())).accent(hue_stops()[5]).dark(false))
            .child(Seen(self.0.clone()))
            .child(Backdrop::new("anteprima", &wallpaper).corner_radius(px(24.)))
    }
}

#[gpui_kit::test]
fn theme_scope_reaches_only_its_subtree(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(presets::respiro(), true, cx);
    });
    let seen = Rc::new(RefCell::new(Vec::new()));
    let window = cx.add_window(|_, _| Scoping(seen.clone()));
    VisualTestContext::from_window(window.into(), cx).run_until_parked();

    let outer = cx.update(|cx| Kosmos::get(cx).palette().accent);
    let seen = seen.borrow();
    let [.., inside, after] = seen.as_slice() else { panic!("{seen:?}") };
    assert!(inside.0 != outer && !inside.1, "{inside:?}");
    assert_eq!(*after, (outer, true));
}
