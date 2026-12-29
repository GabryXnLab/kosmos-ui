//! Un'app GPUI vera contro un compositore di prova senza schermo (`compositor.rs`). Il client è questo stesso binario,
//! rilanciato sul test ignorato `client`: GPUI vuole un processo suo. Serve un driver Vulkan o GL, anche software
//! (lavapipe o llvmpipe, che presentano su `wl_shm`).
//!
//! `cargo test -p kosmos-shell --test esterni`: layer-shell e connessione.
//! Tocco, dita, blocco e scopo dei campi vogliono la patch (patches/README.md):
//! (quel `--config` riscrive Cargo.lock: rimetterlo com'era dopo la prova)
//! `cargo test -p kosmos-shell --features session-lock,raw-touch,text-content,movable --test esterni
//!   --config 'patch.crates-io.gpui_platform_linux.path="patches/gpui_platform_linux"'`
#![cfg(target_os = "linux")]

mod client;
// Tocco, blocco e campi si provano solo con la patch: senza le sue feature quegli ordini non partono.
#[cfg_attr(
    not(all(
        feature = "session-lock",
        feature = "raw-touch",
        feature = "text-content"
    )),
    allow(dead_code)
)]
mod compositor;
#[cfg(feature = "text-content")]
mod fields;

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use compositor::{Compositor, Event};

const TIMEOUT: Duration = Duration::from_secs(60);

struct Session {
    // Prima il client: quando il compositore si chiude il client non deve più esserci.
    client: Client,
    compositor: Compositor,
}

struct Client {
    child: Child,
    lines: Receiver<String>,
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Session {
    fn start(scene: &str) -> Self {
        Self::start_on(Compositor::start(), scene)
    }

    fn start_on(compositor: Compositor, scene: &str) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "client::client", "--ignored", "--nocapture"])
            .env(client::SCENE, scene)
            .env("WAYLAND_DISPLAY", compositor.socket())
            .env("XDG_RUNTIME_DIR", compositor.socket().parent().unwrap())
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DISPLAY")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (sender, lines) = channel();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(Result::ok) {
                // libtest può scrivere «test … » sulla stessa riga della prima stampa.
                if let Some((_, said)) = line.split_once(client::MARK) {
                    let _ = sender.send(said.to_owned());
                }
            }
        });
        Self {
            client: Client { child, lines },
            compositor,
        }
    }

    /// Il primo evento per cui `pick` dà qualcosa; un errore di protocollo ferma la prova.
    fn wait<T>(&self, what: &str, mut pick: impl FnMut(&Event) -> Option<T>) -> T {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let event = self.compositor.events.recv_timeout(left);
            let event = event.unwrap_or_else(|_| panic!("il compositore non ha visto: {what}"));
            if let Event::Violation(text) = &event {
                panic!("aspettando {what}, il client ha violato il protocollo: {text}");
            }
            if let Some(found) = pick(&event) {
                return found;
            }
        }
    }

    fn said(&self, expected: &str) {
        let line = self.client.lines.recv_timeout(TIMEOUT);
        assert_eq!(line.as_deref(), Ok(expected), "riga attesa dal client");
    }
}

#[test]
fn a_bar_is_configured_across_the_screen() {
    let session = Session::start("bar");
    let (namespace, size, zone) =
        session.wait("la configurazione della barra", |event| match event {
            Event::LayerConfigured {
                namespace,
                size,
                zone,
                ..
            } => Some((namespace.clone(), *size, *zone)),
            _ => None,
        });
    assert_eq!(
        (namespace.as_str(), size, zone),
        ("prova-barra", (compositor::WIDTH, 32), 32)
    );
    session.wait("il primo fotogramma", |event| {
        matches!(event, Event::Mapped).then_some(())
    });
}

#[test]
fn an_expanding_surface_opens_and_folds_above_everything_without_the_keyboard() {
    let session = Session::start("expanding");
    for expected in [(300, 40), (400, 500), (300, 40)] {
        let seen = session.wait("la misura chiesta", |event| match event {
            Event::LayerConfigured {
                size,
                overlay,
                keyboard,
                ..
            } => Some((*size, *overlay, *keyboard)),
            _ => None,
        });
        assert_eq!(seen, (expected, true, false));
        // GPUI ha accettato la misura: la vista si ridisegna larga così.
        session.said(&format!("width {}", expected.0));
    }
}

/// Schermo 480×800, icona da 40 ancorata in alto a destra.
#[cfg(feature = "movable")]
#[test]
fn an_icon_is_dragged_under_the_pointer_and_opens_on_a_click() {
    let session = Session::start_on(Compositor::start_with_pointer(), "movable");
    let placed = |what: &str, wanted: ((i32, i32), (i32, i32))| {
        session.wait(what, |event| match event {
            Event::LayerAt { origin, size } => ((*origin, *size) == wanted).then_some(()),
            _ => None,
        })
    };
    let icon = (40, 40);
    let compositor = &session.compositor;
    // Aperta fuori dallo schermo, torna dentro appena lo schermo si conosce.
    placed("l'icona fuori", ((480 - 40 - 9000, 100), icon));
    let (mut inside, mut mapped) = (false, false);
    session.wait("l'icona tornata dentro e mostrata", |event| {
        inside |= matches!(
            event,
            Event::LayerAt {
                origin: (0, 100),
                ..
            }
        );
        mapped |= matches!(event, Event::Mapped);
        (inside && mapped).then_some(())
    });

    // Trascinata di 200 px a destra e 300 in basso a passi fitti: mai indietro, mai oltre il puntatore.
    compositor.pointer_to(20., 120.);
    compositor.button(true);
    for step in 1..=100 {
        compositor.pointer_to(20. + f64::from(step * 2), 120. + f64::from(step * 3));
        std::thread::sleep(Duration::from_millis(3));
    }
    std::thread::sleep(Duration::from_millis(100));
    compositor.pointer_to(221., 420.);
    let (mut last, mut moves) = ((0, 100), 0);
    session.wait("l'icona sotto il puntatore", |event| {
        if let Event::LayerAt { origin, size } = event {
            assert_eq!(*size, icon);
            assert!(
                origin.0 >= last.0 && origin.1 >= last.1,
                "torna indietro: {last:?} → {origin:?}"
            );
            assert!(
                origin.0 <= 201 && origin.1 <= 400,
                "oltre il puntatore: {origin:?}"
            );
            (last, moves) = (*origin, moves + 1);
        }
        (last == (201, 400)).then_some(())
    });
    assert!(
        moves > 5,
        "si muove durante il trascinamento, non alla fine: {moves}"
    );

    // Oltre l'angolo dello schermo resta intera; il rilascio la lascia lì.
    compositor.pointer_to(2000., 2000.);
    placed("l'icona nell'angolo", ((440, 760), icon));
    compositor.button(false);
    session.said("Moved 0 760");

    // Un clic che trema di 2 px non la sposta e apre la barra, intera e lì vicino; poi il pannello; poi l'icona dov'era.
    compositor.pointer_to(460., 780.);
    compositor.button(true);
    compositor.pointer_to(462., 779.);
    compositor.button(false);
    session.said("Clicked 0 760");
    let click = || {
        std::thread::sleep(Duration::from_millis(300));
        compositor.button(true);
        compositor.button(false);
    };
    compositor.pointer_to(400., 760.);
    placed("la barra", ((480 - 300 - 12, 800 - 60 - 12), (300, 60)));
    click();
    placed(
        "il pannello",
        ((480 - 400 - 12, 800 - 500 - 12), (400, 500)),
    );
    click();
    placed("l'icona dov'era", ((440, 760), icon));
}

#[test]
fn a_private_queue_on_gpui_s_connection_gets_its_events() {
    let session = Session::start("link");
    session.said("sync 1");
    // Il secondo parte da un compito GPUI più tardi, quando la coda è già ferma ad aspettare.
    session.said("sync 2");
}

// Con la `Root`, le decorazioni del client disegnano ombra e bordo e spostano il contenuto di 20 px.
#[cfg(feature = "session-lock")]
#[test]
fn a_layer_surface_has_no_frame_to_draw() {
    Session::start("frame-layer").said("decorations server");
}

#[test]
fn a_window_without_server_decorations_still_draws_its_frame() {
    Session::start("frame-window").said("decorations client");
}

// Il tocco esiste solo nella copia patchata, che la feature `session-lock` implica.
#[cfg(feature = "session-lock")]
#[test]
fn a_touch_reaches_gpui_as_a_touch_and_clicks() {
    let session = Session::start("touch");
    session.wait("il primo fotogramma", |event| {
        matches!(event, Event::Mapped).then_some(())
    });
    session.compositor.touch_down(0, 100.0, 200.0);
    session.compositor.touch_up(0);
    session.said("click touch=true x=100 y=200");

    // Un tocco annullato dal compositore non è un clic: il prossimo clic è quello del tocco dopo.
    session.compositor.touch_down(0, 10.0, 20.0);
    session.compositor.touch_cancel();
    std::thread::sleep(Duration::from_millis(600));
    session.compositor.touch_down(0, 50.0, 60.0);
    session.compositor.touch_up(0);
    session.said("click touch=true x=50 y=60");
}

#[cfg(feature = "session-lock")]
#[test]
fn the_session_locks_and_unlocks_only_on_request() {
    let session = Session::start("lock");
    session.said("unlock before locked: NotLocked");
    session.wait("la superficie di blocco", |event| {
        matches!(event, Event::LockMapped).then_some(())
    });
    session.compositor.send_locked();
    session.said("Locked");
    session.compositor.touch_down(0, 100.0, 200.0);
    session.compositor.touch_up(0);
    session.said("unlocked");
    session.wait("lo sblocco", |event| {
        matches!(event, Event::Unlocked).then_some(())
    });
}

#[cfg(feature = "session-lock")]
#[test]
fn a_client_that_dies_leaves_the_session_locked() {
    let mut session = Session::start("lock");
    session.said("unlock before locked: NotLocked");
    session.wait("la superficie di blocco", |event| {
        matches!(event, Event::LockMapped).then_some(())
    });
    session.compositor.send_locked();
    session.said("Locked");
    // Uscita ordinata, con tutti i Drop: è il caso in cui uno sblocco di troppo potrebbe partire.
    session.compositor.touch_down(0, 100.0, 700.0);
    session.compositor.touch_up(0);
    session.client.child.wait().unwrap();
    let mut unlocked = false;
    session.wait("la fine del client", |event| {
        unlocked |= matches!(event, Event::Unlocked);
        matches!(event, Event::ClientGone).then_some(())
    });
    // Il processo è già uscito: ciò che ha mandato è tutto nel socket, il compositore finisce di leggerlo.
    std::thread::sleep(Duration::from_millis(200));
    unlocked |= session
        .compositor
        .events
        .try_iter()
        .any(|event| matches!(event, Event::Unlocked));
    assert!(!unlocked, "il client ha sbloccato uscendo");
}

#[cfg(feature = "raw-touch")]
#[test]
fn overlapping_fingers_each_arrive_with_their_own_id_and_never_click() {
    let session = Session::start("raw");
    session.wait("il primo fotogramma", |event| {
        matches!(event, Event::Mapped).then_some(())
    });
    let compositor = &session.compositor;
    compositor.touch_down(0, 10.0, 20.0);
    compositor.touch_down(1, 110.0, 120.0);
    compositor.touch_up(0);
    compositor.touch_up(1);
    // Un cancel vale per tutte le dita; gli id di Wayland si riusano, quelli di GPUI no.
    compositor.touch_down(0, 30.0, 40.0);
    compositor.touch_down(1, 130.0, 140.0);
    compositor.touch_cancel();
    for line in [
        "finger 1 Started 10 20",
        "finger 2 Started 110 120",
        "finger 1 Ended 10 20",
        "finger 2 Ended 110 120",
        "finger 3 Started 30 40",
        "finger 4 Started 130 140",
        "finger 3 Cancelled 30 40",
        "finger 4 Cancelled 130 140",
    ] {
        session.said(line);
    }
    let extra = session
        .client
        .lines
        .recv_timeout(Duration::from_millis(600));
    assert!(extra.is_err(), "riga di troppo: {extra:?}");
}

#[cfg(feature = "raw-touch")]
#[test]
fn two_overlapping_fingers_type_two_letters_on_the_keyboard() {
    let session = Session::start("keyboard");
    session.wait("il primo fotogramma", |event| {
        matches!(event, Event::Mapped).then_some(())
    });
    let line = session.client.lines.recv_timeout(TIMEOUT).unwrap();
    let keys = line.strip_prefix("keys ").expect("posizioni dei tasti");
    let at: Vec<f64> = keys.split(' ').map(|n| n.parse().unwrap()).collect();
    let compositor = &session.compositor;
    // Il secondo pollice si posa prima che il primo si alzi: col riconoscitore di GPUI la seconda lettera si perde.
    compositor.touch_down(0, at[0], at[1]);
    compositor.touch_down(1, at[2], at[3]);
    compositor.touch_up(0);
    compositor.touch_up(1);
    session.said(r#"Text("q")"#);
    session.said(r#"Text("w")"#);
    let extra = session
        .client
        .lines
        .recv_timeout(Duration::from_millis(600));
    assert!(extra.is_err(), "riga di troppo: {extra:?}");
}

#[cfg(feature = "text-content")]
#[test]
fn the_input_method_learns_what_each_focused_field_holds() {
    use wayland_protocols::wp::text_input::zv3::server::zwp_text_input_v3::{
        ContentHint, ContentPurpose,
    };
    let session = Session::start_on(Compositor::start_with_keyboard(), "fields");
    session.wait("il primo fotogramma", |event| {
        matches!(event, Event::Mapped).then_some(())
    });
    session.compositor.focus();
    let secret = ContentHint::HiddenText | ContentHint::SensitiveData;
    let mut last = None;
    for (field, expected) in [
        (
            "mascherato, senza dirlo",
            (secret, ContentPurpose::Password),
        ),
        ("testo", (ContentHint::None, ContentPurpose::Normal)),
        ("email", (ContentHint::None, ContentPurpose::Email)),
        ("PIN", (secret, ContentPurpose::Pin)),
        (
            "dato sensibile",
            (ContentHint::SensitiveData, ContentPurpose::Normal),
        ),
        ("con l'occhio", (secret, ContentPurpose::Password)),
    ] {
        if last.is_some() {
            session.compositor.touch_down(0, 240.0, 700.0);
            session.compositor.touch_up(0);
        }
        // Il primo tipo diverso da quello di prima: uno di passaggio, anche per un attimo, fa fallire.
        let told = session.wait(field, |event| match event {
            Event::TextInput(hint, purpose) if last != Some((*hint, *purpose)) => {
                Some((*hint, *purpose))
            }
            _ => None,
        });
        assert_eq!(told, expected, "campo: {field}");
        last = Some(told);
    }
}
