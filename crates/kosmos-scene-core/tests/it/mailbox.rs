use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use kosmos_scene_core::{PoseFrame, pose_channel};

fn frame(time_s: f64) -> PoseFrame {
    PoseFrame { time_s, ..PoseFrame::default() }
}

#[test]
fn the_newest_frame_wins_and_wakes_only_from_empty() {
    let wakes = Arc::new(AtomicUsize::new(0));
    let counted = wakes.clone();
    let (sender, mut receiver) = pose_channel(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    });
    assert!(receiver.take().is_none());
    sender.publish(frame(1.0));
    sender.clone().publish(frame(2.0));
    assert_eq!(wakes.load(Ordering::SeqCst), 1);
    assert_eq!(receiver.take().map(|f| f.time_s), Some(2.0));
    assert!(receiver.take().is_none());
    sender.publish(frame(3.0));
    assert_eq!(wakes.load(Ordering::SeqCst), 2);
}

#[test]
fn a_producer_on_another_thread_is_never_missed() {
    const LAST: u32 = 2000;
    let (woken, wakes) = mpsc::channel();
    let (sender, mut receiver) = pose_channel(move || woken.send(()).expect("the consumer listens"));
    let producer = thread::spawn(move || {
        for step in 1..=LAST {
            sender.publish(frame(f64::from(step) * 1e-3));
        }
    });
    let end = f64::from(LAST) * 1e-3;
    let mut time = 0.0;
    while time < end {
        // ermetico: the bound only turns a lost wake into a failure instead of a hang.
        wakes.recv_timeout(Duration::from_secs(20)).expect("a wake for the pending frame");
        // One wake for each time the mailbox fills: there is always a frame to take.
        let found = receiver.take().expect("a frame behind every wake").time_s;
        assert!(found > time, "{found} after {time}");
        time = found;
    }
    producer.join().expect("the producer ends");
    assert!(wakes.try_recv().is_err(), "no wake while the mailbox was full");
    assert!(receiver.take().is_none());
}
