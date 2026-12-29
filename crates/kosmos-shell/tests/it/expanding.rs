use gpui_kit::layer_shell::{Anchor, KeyboardInteractivity, Layer};
use gpui_kit::{WindowKind, px, size};
use kosmos_shell::{Edge, Expanding};

fn panel() -> Expanding {
    Expanding::new(
        (Edge::Top, Edge::Right),
        px(12.),
        size(px(300.), px(40.)),
        size(px(400.), px(900.)),
    )
}

#[test]
fn it_starts_compact_in_its_corner_above_everything_and_without_the_keyboard() {
    let options = panel().surface("panel").window_options().unwrap();
    let bounds = options.window_bounds.expect("bounds").get_bounds();
    assert_eq!(bounds.size, size(px(300.), px(40.)));
    let WindowKind::LayerShell(layer) = options.kind else {
        panic!("not a layer surface");
    };
    assert_eq!(layer.layer, Layer::Overlay);
    assert_eq!(layer.anchor, Anchor::TOP | Anchor::RIGHT);
    assert_eq!(layer.margin, Some((px(12.), px(12.), px(12.), px(12.))));
    assert_eq!(layer.keyboard_interactivity, KeyboardInteractivity::None);
}

#[test]
fn it_gives_up_what_does_not_fit_on_the_display() {
    let small = Some(size(px(280.), px(720.)));
    assert_eq!(panel().fitted(small), size(px(256.), px(40.)));
    assert_eq!(panel().fitted(None), size(px(300.), px(40.)));
}
