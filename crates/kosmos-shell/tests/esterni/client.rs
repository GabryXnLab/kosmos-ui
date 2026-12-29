//! Il lato GPUI delle prove: una scena per prova, scelta da `SCENE`; ciò che accade esce su stdout dopo `MARK`.

use gpui_kit::{
    App, AppContext as _, AsyncApp, Context, Decorations, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window,
    WindowOptions, div, px, rgb, size,
};
use kosmos_shell::{Edge, EventPump, Expanding, LayerSurface, WaylandLink};
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::{Connection, Dispatch, QueueHandle};

pub const SCENE: &str = "KOSMOS_SHELL_SCENA";
pub const MARK: &str = "client> ";

fn say(text: impl std::fmt::Display) {
    println!("\n{MARK}{text}");
}

#[test]
#[ignore = "è il processo client delle altre prove"]
fn client() {
    let scene = std::env::var(SCENE).expect("lo lancia Session::start");
    gpui_kit::platform::application().run(move |cx| match scene.as_str() {
        "bar" => open(
            LayerSurface::bar("prova-barra", Edge::Top, px(32.)),
            Scene::Fill,
            cx,
        ),
        "expanding" => expanding(cx),
        #[cfg(feature = "movable")]
        "movable" => movable(cx),
        "touch" => open(LayerSurface::sheet("prova-tocco"), Scene::Click, cx),
        "link" => open(LayerSurface::sheet("prova-coda"), Scene::Link(None), cx),
        "frame-layer" => frame(
            LayerSurface::sheet("prova-cornice")
                .window_options()
                .expect("misure valide"),
            cx,
        ),
        "frame-window" => frame(WindowOptions::default(), cx),
        #[cfg(feature = "raw-touch")]
        "raw" => open(LayerSurface::sheet("prova-dita"), Scene::Raw(None), cx),
        #[cfg(feature = "raw-touch")]
        "keyboard" => {
            gpui_kit::init(cx);
            kosmos::install(kosmos::presets::athena(), true, cx);
            kosmos::inspect::set_active(true);
            open(
                LayerSurface::sheet("prova-tastiera"),
                Scene::Keyboard(None),
                cx,
            );
        }
        #[cfg(feature = "text-content")]
        "fields" => crate::fields::open(cx),
        #[cfg(feature = "session-lock")]
        "lock" => lock(cx),
        other => panic!("scena sconosciuta: {other}"),
    });
}

enum Scene {
    Fill,
    Click,
    Link(Option<Link>),
    #[cfg(feature = "raw-touch")]
    Raw(Option<kosmos_shell::raw_touch::RawTouchSubscription>),
    #[cfg(feature = "raw-touch")]
    Keyboard(Option<Keyboard>),
    #[cfg(feature = "session-lock")]
    Lock,
}

/// I campi cadono in quest'ordine: prima chi usa la connessione.
struct Link {
    _pump: EventPump,
    _link: WaylandLink,
}

#[cfg(feature = "raw-touch")]
struct Keyboard {
    board: Entity<kosmos::touch::keyboard::TouchKeyboard>,
    _touches: kosmos_shell::raw_touch::RawTouchSubscription,
}

struct View(Scene);

fn open(surface: LayerSurface, scene: Scene, cx: &mut App) {
    let opened = surface
        .open(cx, move |window, cx| {
            let scene = match scene {
                Scene::Link(None) => Scene::Link(Some(connect(window, cx))),
                #[cfg(feature = "raw-touch")]
                Scene::Raw(None) => Scene::Raw(Some(raw_touches(window, cx))),
                #[cfg(feature = "raw-touch")]
                Scene::Keyboard(None) => Scene::Keyboard(Some(keyboard(window, cx))),
                scene => scene,
            };
            let view = cx.new(|_| View(scene));
            release_on_quit(&view, cx);
            view
        })
        .expect("misure valide");
    cx.spawn(async move |_| {
        if let Err(error) = opened.await {
            say(format_args!("finestra non aperta: {error:#}"));
        }
    })
    .detach();
}

/// Una superficie che si apre da sé al primo disegno e si richiude quando è aperta.
struct Unfolding {
    shape: Expanding,
    drawn: Option<f32>,
}

impl Render for Unfolding {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width.as_f32();
        if self.drawn != Some(width) {
            say(format_args!("width {width}"));
            let open = self.drawn.is_none();
            self.drawn = Some(width);
            cx.on_next_frame(window, move |view, window, cx| {
                view.shape.set_open(open, window, cx)
            });
        }
        div().size_full().bg(rgb(0x203040))
    }
}

fn expanding(cx: &mut App) {
    let shape = Expanding::new(
        (Edge::Top, Edge::Right),
        px(12.),
        size(px(300.), px(40.)),
        size(px(400.), px(500.)),
    );
    let opened = shape
        .surface("prova-pannello")
        .open(cx, |_, cx| cx.new(|_| Unfolding { shape, drawn: None }))
        .expect("misure valide");
    cx.spawn(async move |_| {
        if let Err(error) = opened.await {
            say(format_args!("finestra non aperta: {error:#}"));
        }
    })
    .detach();
}

/// Riaperta a icona, in un punto che lo schermo di prova non ha: un clic apre la barra, un clic sulla barra il pannello,
/// uno sul pannello rimette l'icona.
#[cfg(feature = "movable")]
struct Movable {
    shape: Expanding,
}

#[cfg(feature = "movable")]
impl Render for Movable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use kosmos_shell::{Form, IconEvent};
        self.shape.settle(window, cx);
        let form = self.shape.form();
        let base = div().id("tutto").size_full().relative().bg(rgb(0x203040));
        if form != Form::Icon {
            return base.on_click(cx.listener(move |view, _, window, cx| {
                let next = if form == Form::Compact {
                    Form::Expanded
                } else {
                    Form::Icon
                };
                view.shape.set_form(next, window, cx);
                cx.notify();
            }));
        }
        base.child(Expanding::icon_grip(
            &cx.entity(),
            |view: &mut Self| Some(&mut view.shape),
            |view, event, window, cx| {
                let at = view.shape.position();
                say(format_args!(
                    "{event:?} {} {}",
                    at.x.as_f32(),
                    at.y.as_f32()
                ));
                if event == IconEvent::Clicked {
                    view.shape.set_form(Form::Compact, window, cx);
                    cx.notify();
                }
            },
        ))
    }
}

#[cfg(feature = "movable")]
fn movable(cx: &mut App) {
    let shape = Expanding::new(
        (Edge::Top, Edge::Right),
        px(12.),
        size(px(300.), px(60.)),
        size(px(400.), px(500.)),
    )
    .icon(px(40.))
    .at(gpui_kit::point(px(9000.), px(100.)))
    .starting(kosmos_shell::Form::Icon);
    shape
        .surface("prova-icona")
        .open(cx, |_, cx| cx.new(|_| Movable { shape }))
        .expect("misure valide")
        .detach();
}

/// Dice chi la finestra crede debba disegnarle la cornice: è ciò che legge la `Root` di gpui-component.
fn frame(options: WindowOptions, cx: &mut App) {
    let opened = cx.open_window(options, |window, cx| {
        say(match window.window_decorations() {
            Decorations::Server => "decorations server",
            Decorations::Client { .. } => "decorations client",
        });
        cx.new(|_| View(Scene::Fill))
    });
    cx.spawn(async move |_| {
        if let Err(error) = opened.await {
            say(format_args!("finestra non aperta: {error:#}"));
        }
    })
    .detach();
}

/// Il contratto di `WaylandLink::of`: nulla di suo sopravvive alla connessione di GPUI.
fn release_on_quit(view: &Entity<View>, cx: &mut App) {
    let view = view.downgrade();
    cx.on_app_quit(move |cx| {
        let _ = view.update(cx, |view, _| view.0 = Scene::Fill);
        async {}
    })
    .detach();
}

struct Synced {
    count: u32,
    cx: AsyncApp,
}

impl Dispatch<WlCallback, ()> for Synced {
    fn event(
        state: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        _: &(),
        connection: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        state.count += 1;
        say(format_args!("sync {}", state.count));
        if state.count == 1 {
            let (connection, qh) = (connection.clone(), qh.clone());
            state
                .cx
                .spawn(async move |cx| {
                    let later = std::time::Duration::from_millis(300);
                    cx.background_executor().timer(later).await;
                    connection.display().sync(&qh, ());
                    connection.flush().expect("connessione viva");
                })
                .detach();
        }
    }
}

fn connect(window: &Window, cx: &App) -> Link {
    // SAFETY: `release_on_quit` lascia cadere pompa e connessione prima che GPUI chiuda la sua.
    let link = unsafe { WaylandLink::of(window) }.expect("finestra Wayland");
    link.surface(window).expect("wl_surface della finestra");
    let queue = link.connection().new_event_queue::<Synced>();
    link.connection().display().sync(&queue.handle(), ());
    let state = Synced {
        count: 0,
        cx: cx.to_async(),
    };
    let pump = link.listen(queue, state, cx).expect("filo di lettura");
    Link {
        _pump: pump,
        _link: link,
    }
}

#[cfg(feature = "raw-touch")]
fn raw_touches(window: &Window, cx: &App) -> kosmos_shell::raw_touch::RawTouchSubscription {
    use kosmos_shell::raw_touch::{TouchRoute, listen};
    listen(window, cx, TouchRoute::Take, |touch, _, _| {
        let at = touch.position;
        say(format_args!(
            "finger {} {:?} {} {}",
            touch.id.0,
            touch.phase,
            at.x.as_f32(),
            at.y.as_f32()
        ));
    })
}

/// La tastiera di Kosmos alimentata come nella documentazione di `raw_touch`.
#[cfg(feature = "raw-touch")]
fn keyboard(window: &mut Window, cx: &mut App) -> Keyboard {
    use kosmos::touch::keyboard::{ITALIAN, KeyboardEvent, TouchKeyboard};
    use kosmos_shell::raw_touch::{TouchRoute, listen};
    let board = cx.new(|cx| TouchKeyboard::new([&ITALIAN], cx));
    cx.subscribe(&board, |_, event: &KeyboardEvent, _| {
        say(format_args!("{event:?}"));
    })
    .detach();
    let weak = board.downgrade();
    let touches = listen(window, cx, TouchRoute::Take, move |touch, window, cx| {
        let _ = weak.update(cx, |board, cx| {
            board.handle_touch(touch.id, touch.phase, touch.position, window, cx)
        });
    });
    tell_keys(window);
    Keyboard {
        board,
        _touches: touches,
    }
}

/// Dice dove sono i tasti `q` e `w` appena hanno una misura: al primo fotogramma stanno tutti nello stesso punto.
#[cfg(feature = "raw-touch")]
fn tell_keys(window: &Window) {
    window.on_next_frame(|window, _| {
        let nodes = kosmos::inspect::nodes();
        let center = |key: &str| {
            let node = nodes
                .iter()
                .find(|node| node.probe.text.as_deref() == Some(key));
            node.map(|node| node.bounds.center())
        };
        match (center("q"), center("w")) {
            (Some(q), Some(w)) if q.x < w.x => say(format_args!(
                "keys {} {} {} {}",
                q.x.as_f32(),
                q.y.as_f32(),
                w.x.as_f32(),
                w.y.as_f32()
            )),
            _ => {
                kosmos::inspect::clear();
                window.refresh();
                tell_keys(window);
            }
        }
    });
}

#[cfg(feature = "session-lock")]
fn lock(cx: &mut App) {
    use kosmos_shell::session_lock;
    session_lock::lock(
        cx,
        |_, _, cx| cx.new(|_| View(Scene::Lock)),
        |event, _| say(format_args!("{event:?}")),
    )
    .expect("il compositore di prova ha ext-session-lock");
    let early = session_lock::unlock(cx).expect_err("non ancora bloccato");
    say(format_args!("unlock before locked: {early:?}"));
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "raw-touch")]
        if let Scene::Keyboard(Some(keyboard)) = &self.0 {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(keyboard.board.clone())
                .into_any_element();
        }
        div()
            .id("tutto")
            .size_full()
            .bg(rgb(0x203040))
            .child(div().size_full())
            .on_click(
                cx.listener(|view, event: &gpui_kit::ClickEvent, window, cx| {
                    let at = event.position();
                    match view.0 {
                        #[cfg(feature = "raw-touch")]
                        Scene::Raw(_) => say("click"),
                        Scene::Click => say(format_args!(
                            "click touch={} x={} y={}",
                            window.last_input_was_touch(),
                            at.x.as_f32(),
                            at.y.as_f32()
                        )),
                        // In basso si esce senza sbloccare.
                        #[cfg(feature = "session-lock")]
                        Scene::Lock if at.y > px(400.) => cx.quit(),
                        #[cfg(feature = "session-lock")]
                        Scene::Lock => {
                            kosmos_shell::session_lock::unlock(cx).expect("bloccato");
                            say("unlocked");
                        }
                        _ => cx.notify(),
                    }
                }),
            )
            .into_any_element()
    }
}
