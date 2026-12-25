use gpui_kit::layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions};
use gpui_kit::{WindowKind, WindowOptions, px, size};
use kosmos_shell::{Edge, Keyboard, LayerSurface, LayerSurfaceError, Level, Zone};

fn layer(options: &WindowOptions) -> &LayerShellOptions {
    match &options.kind {
        WindowKind::LayerShell(options) => options,
        _ => panic!("not a layer surface"),
    }
}

fn size_of(options: &WindowOptions) -> (f32, f32) {
    let size = options.window_bounds.expect("bounds").get_bounds().size;
    (size.width.as_f32(), size.height.as_f32())
}

#[test]
fn a_bar_spans_its_edge_and_reserves_its_thickness() {
    let options = LayerSurface::bar("bar", Edge::Top, px(32.))
        .window_options()
        .unwrap();
    assert_eq!(size_of(&options), (0., 32.));
    let layer = layer(&options);
    assert_eq!(layer.namespace, "bar");
    assert_eq!(layer.layer, Layer::Top);
    assert_eq!(layer.anchor, Anchor::TOP | Anchor::LEFT | Anchor::RIGHT);
    assert_eq!(layer.exclusive_zone, Some(px(32.)));
    assert_eq!(layer.keyboard_interactivity, KeyboardInteractivity::None);

    let options = LayerSurface::bar("dock", Edge::Left, px(48.))
        .window_options()
        .unwrap();
    assert_eq!(size_of(&options), (48., 0.));
}

#[test]
fn a_sheet_and_a_home_cover_the_screen_on_opposite_sides_of_windows() {
    let sheet = LayerSurface::sheet("sheet").window_options().unwrap();
    let home = LayerSurface::home("home").window_options().unwrap();
    assert_eq!(layer(&sheet).layer, Layer::Overlay);
    assert_eq!(layer(&home).layer, Layer::Bottom);
    for options in [&sheet, &home] {
        assert_eq!(layer(options).anchor, Anchor::all());
        assert_eq!(layer(options).exclusive_zone, Some(px(-1.)));
        assert_eq!(size_of(options), (0., 0.));
    }
}

#[test]
fn builders_change_only_what_they_name() {
    let options = LayerSurface::sheet("sheet")
        .level(Level::Top)
        .zone(Zone::Respect)
        .keyboard(Keyboard::Exclusive)
        .margin(px(1.), px(2.), px(3.), px(4.))
        .window_options()
        .unwrap();
    let layer = layer(&options);
    assert_eq!(layer.layer, Layer::Top);
    assert_eq!(layer.anchor, Anchor::all());
    assert_eq!(layer.exclusive_zone, Some(px(0.)));
    assert_eq!(layer.margin, Some((px(1.), px(2.), px(3.), px(4.))));
    assert_eq!(
        layer.keyboard_interactivity,
        KeyboardInteractivity::Exclusive
    );
}

#[test]
fn a_size_the_compositor_would_kill_the_client_for_is_an_error() {
    let floating = |edges: &[Edge], width, height| {
        LayerSurface::floating("toast", edges.iter().copied(), size(px(width), px(height)))
            .window_options()
            .map(|_| ())
    };
    assert_eq!(
        floating(&[Edge::Top], 0., 40.),
        Err(LayerSurfaceError::NoWidth)
    );
    assert_eq!(
        floating(&[Edge::Left, Edge::Right], 0., 0.5),
        Err(LayerSurfaceError::NoHeight)
    );
    assert_eq!(floating(&[Edge::Left, Edge::Right], 0., 40.), Ok(()));
    assert_eq!(floating(&[], 200., 40.), Ok(()));
}
