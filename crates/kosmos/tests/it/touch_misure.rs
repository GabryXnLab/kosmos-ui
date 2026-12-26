//! Misure e identità dei componenti da tocco che un'app incontra col testo ingrandito.

use gpui_kit::prelude::*;
use gpui_kit::{AppContext, Context, Entity, IntoElement, Render, TestAppContext, VisualTestContext, Window, div, px, size};
use kosmos::inspect::{self, Node, Role};
use kosmos::touch::{MIN_TARGET, Notification, NotificationAction, TouchSlider};
use kosmos::{Pill, Slider, SliderState, Theme, install, presets, set_accessibility};

const WIDTH: f32 = 320.;

/// Disegna `view` in una finestra stretta e restituisce i nodi dell'ispettore.
fn nodes<V: Render>(cx: &mut TestAppContext, theme: Theme, text_scale: f32, view: impl FnOnce(&mut Window, &mut Context<V>) -> V) -> Vec<Node> {
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(theme, true, cx);
        set_accessibility(false, text_scale, cx);
    });
    let window = cx.add_window(|window, cx| gpui_kit::base::Root::new(cx.new(|cx| view(window, cx)), window, cx));
    let mut vcx = VisualTestContext::from_window(window.into(), cx);
    vcx.simulate_resize(size(px(WIDTH), px(900.)));
    inspect::set_active(true);
    inspect::clear();
    vcx.update(|w, _| w.refresh());
    vcx.run_until_parked();
    let nodes = inspect::nodes();
    inspect::set_active(false);
    nodes
}

fn named<'a>(nodes: &'a [Node], text: &str) -> &'a Node {
    nodes.iter().find(|n| n.probe.text.as_deref() == Some(text)).unwrap_or_else(|| panic!("manca «{text}»: {nodes:?}"))
}

const LONG: &str = "Segna come letta e archivia la conversazione";

struct Avviso;

impl Render for Avviso {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Notification::new("n", "Titolo")
                .action(NotificationAction::new("Rispondi", |_, _, _| {}).primary())
                .action(NotificationAction::new(LONG, |_, _, _| {}))
                .group(12, true)
                .on_toggle(|_, _, _| {}),
        )
    }
}

#[gpui_kit::test]
fn notification_buttons_stay_inside_the_card_with_large_text(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    for theme in [presets::athena(), presets::respiro()] {
        let nodes = nodes(cx, theme, 2., |_, _| Avviso);
        let buttons: Vec<_> = nodes.iter().filter(|n| n.probe.role == Role::Button).collect();
        assert_eq!(buttons.len(), 3, "{}: due azioni e il gruppo", theme.name);
        for b in buttons {
            assert!(b.bounds.left() >= px(0.) && b.bounds.right() <= px(WIDTH), "{}: {:?} esce dal riquadro: {:?}", theme.name, b.probe.text, b.bounds);
            assert!(b.bounds.size.height >= MIN_TARGET);
        }
        let (short, long) = (named(&nodes, "Rispondi"), named(&nodes, LONG));
        assert!(long.bounds.size.height > short.bounds.size.height, "{}: l'etichetta lunga non va a capo", theme.name);
    }
}

struct Cursori(Entity<SliderState>);

impl Render for Cursori {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(TouchSlider::new(&self.0).id("luminosita").label("Luminosità"))
            .child(Slider::new(&self.0).id("volume").label("Volume"))
    }
}

#[gpui_kit::test]
fn sliders_carry_the_id_chosen_by_the_app(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    let nodes = nodes(cx, presets::respiro(), 1., |_, cx| Cursori(cx.new(|_| SliderState::new())));
    let ids: Vec<_> = nodes.iter().filter(|n| n.probe.role == Role::Slider).map(|n| n.probe.id.as_deref().unwrap_or_default()).collect();
    assert_eq!(ids, ["luminosita", "volume"]);
}

struct Etichette;

impl Render for Etichette {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().items_start().size_full().child(Pill::new("ferma")).child(Pill::new("attiva").id("attiva").on_click(|_, _, _| {}))
    }
}

#[gpui_kit::test]
fn only_a_clickable_pill_grows_to_the_finger_target(cx: &mut TestAppContext) {
    let _serial = crate::serial();
    for theme in [presets::respiro(), presets::athena().touch()] {
        for scale in [1., 2.] {
            let nodes = nodes(cx, theme, scale, |_, _| Etichette);
            let (still, active) = (named(&nodes, "ferma").bounds.size.height, named(&nodes, "attiva").bounds.size.height);
            assert!(active >= MIN_TARGET, "{}: {active:?}", theme.name);
            assert!(still < active, "{} ×{scale}: l'etichetta ferma è alta quanto un bersaglio ({still:?})", theme.name);
            assert!(still >= theme.scaled(scale).type_scale.small.line_height, "{} ×{scale}: il testo non sta in {still:?}", theme.name);
        }
    }
    // Fuori dalla densità da tocco nulla cambia.
    let theme = presets::athena();
    let nodes = nodes(cx, theme, 1., |_, _| Etichette);
    assert_eq!(named(&nodes, "ferma").bounds.size.height, theme.shape.control_h_xs);
}
