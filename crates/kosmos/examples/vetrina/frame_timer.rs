//! Misura (KOSMOS_FRAME_STATS=1): tempo CPU di request_layout (render della pagina) + prepaint + paint del contenuto, per fotogramma.
//! Non comprende la rasterizzazione della GPU né la soluzione del layout fra le fasi.

use std::panic::Location;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui_kit::*;

static FRAMES: Mutex<Vec<f64>> = Mutex::new(Vec::new());
static CURRENT: Mutex<Duration> = Mutex::new(Duration::ZERO);

pub struct FrameTimer(pub AnyElement);

fn add(t: Instant) {
    *CURRENT.lock().expect("lock") += t.elapsed();
}

impl Element for FrameTimer {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        *CURRENT.lock().expect("lock") = Duration::ZERO;
        let t = Instant::now();
        let id = self.0.request_layout(window, cx);
        add(t);
        (id, ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        let t = Instant::now();
        self.0.prepaint(window, cx);
        add(t);
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        let t = Instant::now();
        self.0.paint(window, cx);
        add(t);
        FRAMES.lock().expect("lock").push(CURRENT.lock().expect("lock").as_secs_f64() * 1e3);
    }
}

/// Stampa i fotogrammi misurati (scartati i primi 5: compilazione dei font, glifi, prima disposizione).
pub fn report(label: &str) {
    let mut v = FRAMES.lock().expect("lock").clone();
    let total = v.len();
    if total <= 5 {
        println!("[frame] {label}: {total} fotogrammi, troppo pochi");
        return;
    }
    v.drain(..5);
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let mean = v.iter().sum::<f64>() / n as f64;
    let over8 = v.iter().filter(|x| **x > 8.).count();
    println!("[frame] {label}: {n} fotogrammi, media {mean:.2} ms, p95 {:.2} ms, max {:.2} ms, oltre 8 ms: {over8}", v[(n * 95 / 100).min(n - 1)], v[n - 1]);
}
