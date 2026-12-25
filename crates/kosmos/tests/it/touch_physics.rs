//! Fisica e controllore del trascinamento (`kosmos::touch`), con il tempo dato dal test: nessun orologio, nessuna finestra.
use std::time::{Duration, Instant};

use kosmos::touch::AxisDrag;
use kosmos::touch::physics::{Spring, VelocityTracker, pick_stop, rubber_band, rubber_band_inverse};

const SETTLE: Duration = Duration::from_millis(300);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Un solo istante di partenza: tutto il resto è sommato.
fn zero() -> Instant {
    // ermetico: `Instant` non ha altro costruttore; conta solo la distanza da questo punto.
    Instant::now()
}

fn close(a: f32, b: f32, tol: f32) {
    assert!((a - b).abs() <= tol, "{a} lontano da {b} più di {tol}");
}

fn sheet(t: Instant) -> AxisDrag {
    let mut d = AxisDrag::new(0);
    d.layout(&[0., 300., 600.], 600., SETTLE, t);
    d
}

#[test]
fn velocita_costante_e_dito_fermo() {
    let t = zero();
    let mut v = VelocityTracker::default();
    assert_eq!(v.velocity(t), 0.);
    for i in 0..10 {
        v.push(t + ms(i * 8), i as f32 * 8.);
    }
    let last = t + ms(72);
    close(v.velocity(last), 1000., 5.);
    close(v.velocity(last + ms(16)), 1000., 5.);
    assert_eq!(v.velocity(last + ms(60)), 0., "fermo prima del rilascio");
}

#[test]
fn una_pausa_separa_i_movimenti() {
    let t = zero();
    let mut v = VelocityTracker::default();
    v.push(t, 0.);
    v.push(t + ms(8), 80.);
    for i in 0..4 {
        v.push(t + ms(68 + i * 8), 80. - i as f32 * 4.);
    }
    close(v.velocity(t + ms(92)), -500., 5.);
}

#[test]
fn la_molla_parte_da_posizione_e_velocita_date() {
    let t = zero();
    let s = Spring::new(100., -700., 400., SETTLE, t);
    close(s.position(t), 100., 0.01);
    close(s.velocity(t), -700., 0.1);
    // La velocità è davvero la derivata della posizione.
    let (a, b) = (s.position(t + ms(100)), s.position(t + ms(101)));
    close((b - a) / 0.001, s.velocity(t + Duration::from_micros(100_500)), 20.);
}

#[test]
fn la_molla_non_supera_la_meta_a_nessuna_velocita_e_si_ferma() {
    let t = zero();
    for v in [0., 300., 2000., 9000., 40_000.] {
        for (from, to, v) in [(0., 400., v), (400., 0., -v)] {
            let s = Spring::new(from, v, to, SETTLE, t);
            let mut before = from;
            for i in 0..=1000 {
                let x = s.position(t + ms(i));
                assert!((x - before) * (to - from) >= -0.01, "torna indietro a {i} ms (v={v})");
                assert!((x - to) * (to - from) <= 0.01, "supera {to} a {i} ms: {x} (v={v})");
                before = x;
            }
            assert!(s.done(t + SETTLE * 2), "arresto finito (v={v})");
        }
    }
}

#[test]
fn la_molla_lanciata_via_dalla_meta_torna_e_si_ferma() {
    let t = zero();
    let s = Spring::new(400., 3000., 400., SETTLE, t);
    assert!(s.position(t + ms(30)) > 410.);
    assert!(!s.done(t));
    assert!(s.done(t + SETTLE * 2));
}

#[test]
fn interrompere_a_meta_non_salta() {
    let t = zero();
    let mut d = sheet(t);
    d.settle_to(2, true, t);
    let mid = t + ms(80);
    let (x, v) = (d.position(mid), d.velocity(mid));
    assert!(x > 50. && x < 550. && v > 100., "a metà corsa: {x} {v}");
    d.settle_to(0, true, mid);
    close(d.position(mid), x, 0.01);
    close(d.velocity(mid), v, 1.);
    // La presa ferma il contenitore dov'è; poi segue il dito 1:1.
    let grab = mid + ms(20);
    let x = d.position(grab);
    d.grab(grab);
    close(d.position(grab), x, 0.01);
    close(d.position(grab + ms(500)), x, 0.01);
    d.drag(37., grab + ms(500));
    close(d.position(grab + ms(500)), x + 37., 0.01);
}

#[test]
fn cambiare_misure_a_meta_corsa_non_salta() {
    let t = zero();
    let mut d = sheet(t);
    d.settle_to(2, true, t);
    let mid = t + ms(80);
    let x = d.position(mid);
    d.layout(&[0., 250., 500.], 500., SETTLE, mid);
    close(d.position(mid), x, 0.01);
    assert_eq!(d.position(mid + SETTLE * 3), 500.);
}

#[test]
fn elastico_continuo_limitato_e_invertibile() {
    assert_eq!(rubber_band(50., 0., 100., 400.), 50.);
    close(rubber_band(100.1, 0., 100., 400.), 100.05, 0.01);
    let mut before = 100.;
    for i in 1..200 {
        let raw = 100. + i as f32 * 50.;
        let x = rubber_band(raw, 0., 100., 400.);
        assert!(x > before && x < 500. && x < raw, "{raw} -> {x}");
        before = x;
    }
    for raw in [-300., -20., 40., 130., 700.] {
        close(rubber_band_inverse(rubber_band(raw, 0., 100., 400.), 0., 100., 400.), raw, 0.5);
    }
}

#[test]
fn arresto_da_posizione_e_velocita() {
    let stops = [0., 300., 600.];
    assert_eq!(pick_stop(&stops, 140., 0.), 0);
    assert_eq!(pick_stop(&stops, 160., 0.), 1);
    assert_eq!(pick_stop(&stops, 20., 500.), 1, "un lancio va almeno al successivo");
    assert_eq!(pick_stop(&stops, 290., -500.), 0);
    assert_eq!(pick_stop(&stops, 100., 5000.), 2, "un lancio forte ne salta uno");
    assert_eq!(pick_stop(&stops, 600., 5000.), 2);
    assert_eq!(pick_stop(&[], 10., 900.), 0);
}

/// Dito a velocità costante di `v` px/s per `n` passi da 8 ms.
fn swipe(d: &mut AxisDrag, t: Instant, v: f32, n: u64) -> Instant {
    d.grab(t);
    for i in 1..=n {
        d.drag(v * 0.008 * i as f32, t + ms(i * 8));
    }
    t + ms(n * 8)
}

#[test]
fn il_rilascio_continua_dalla_velocita_del_dito() {
    let t = zero();
    let mut d = sheet(t);
    let end = swipe(&mut d, t, 900., 10);
    let x = d.position(end);
    assert_eq!(d.release(true, end), 1);
    close(d.position(end), x, 0.01);
    close(d.velocity(end), 900., 10.);
    assert!(d.tick(end + ms(16)));
    assert!(!d.tick(end + SETTLE * 3), "a corsa finita niente fotogrammi");
    assert_eq!(d.position(end + SETTLE * 3), 300.);
}

#[test]
fn un_passo_solo_e_tocco_senza_movimento() {
    let t = zero();
    let mut pages = AxisDrag::new(0).one_step();
    pages.layout(&[0., 100., 200., 300.], 100., SETTLE, t);
    let end = swipe(&mut pages, t, 6000., 5);
    assert_eq!(pages.release(true, end), 1);
    // Toccare a metà corsa e lasciare senza muovere riprende la stessa meta.
    let mid = end + ms(5);
    pages.grab(mid);
    assert_eq!(pages.release(true, mid + ms(200)), 1);
}

#[test]
fn soglia_da_raggiungere() {
    let t = zero();
    let mut d = AxisDrag::new(0).hard_min().must_reach();
    d.layout(&[0., 64.], 128., SETTLE, t);
    let end = swipe(&mut d, t, 1500., 4);
    assert_eq!(d.release(true, end), 0, "un lancio breve non basta");
    let t = end + SETTLE * 3;
    let end = swipe(&mut d, t, 1500., 10);
    assert_eq!(d.release(true, end), 1);
    d.grab(end);
    d.drag(-500., end + ms(8));
    assert_eq!(d.position(end + ms(8)), 0., "niente elastico sotto il primo arresto");
}

#[test]
fn movimento_ridotto_arriva_subito() {
    let t = zero();
    let mut d = sheet(t);
    let end = swipe(&mut d, t, 900., 10);
    d.release(false, end);
    assert_eq!(d.position(end), 300.);
    assert!(!d.tick(end));
}

#[test]
fn il_numero_esterno_vale_come_il_dito() {
    let t = zero();
    let (mut hand, mut number) = (sheet(t), sheet(t));
    hand.grab(t);
    number.drive(0., t);
    for i in 1..=12 {
        let at = t + ms(i * 8);
        hand.drag(i as f32 * 6., at);
        number.drive(i as f32 * 6. / 600., at);
        close(hand.position(at), number.position(at), 0.01);
    }
    let end = t + ms(96);
    assert_eq!(hand.release(true, end), number.release(true, end));
    close(hand.velocity(end), number.velocity(end), 2.);
    close(number.progress(end), 0.12, 0.001);
}
