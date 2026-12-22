//! `kosmos::guard::theme_contrast` (A-06, C4): verde sui preset, rosso su un tema con uno stato sotto AA.

use kosmos::guard::theme_contrast;
use kosmos::presets::{athena, riftgate_mono};

#[test]
fn presets_pass() {
    for t in [athena(), riftgate_mono()] {
        if let Err(v) = theme_contrast(&t) {
            panic!("{}: {}", t.name, v.join("\n"));
        }
    }
}

#[test]
fn state_below_aa_fails() {
    let mut t = athena();
    t.light.warn = t.light.bg;
    t.dark.err = t.dark.bg;
    let v = theme_contrast(&t).expect_err("stati illeggibili");
    assert!(v.iter().any(|l| l.contains("chiaro") && l.contains("stato warn su bg")), "{v:?}");
    assert!(v.iter().any(|l| l.contains("scuro") && l.contains("stato err su bg")), "{v:?}");
}
