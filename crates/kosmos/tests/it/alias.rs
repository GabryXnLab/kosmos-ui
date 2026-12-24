//! Alias dei nomi inventati più spesso dagli agenti (A-10, `scripts/non_esiste.py`): compilano, fanno quanto dicono
//! e le deprecate dicono cosa usare.
use kosmos::{Callout, IconButton, IconName, Theme, Tone};

#[test]
#[allow(deprecated)]
fn tone_bad_ed_error_sono_err() {
    assert_eq!(Tone::Bad, Tone::Err);
    assert_eq!(Tone::Error, Tone::Err);
}

#[test]
fn la_nota_delle_deprecate_dice_cosa_usare() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/components/badge.rs")).unwrap();
    assert_eq!(src.matches("#[deprecated(note = \"usa Tone::Err\")]").count(), 2);
}

#[test]
fn alias_veri_compilano() {
    let _ = IconButton::new("x", IconName::Delete, "x").enabled(false);
    let _ = Callout::info("x").tone(Tone::Err);
    let a = Theme::athena();
    assert_eq!(a.palette(true).accent, kosmos::presets::athena().palette(true).accent);
}

#[test]
fn ogni_riga_della_tabella_e_nel_file_e_in_api() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tab = std::fs::read_to_string(repo.join("docs/catalogo/non-esiste.md")).unwrap();
    for n in ["Trash2", "Tone::Bad", "on_hover", "dropdown_menu", "z_index"] {
        assert!(tab.contains(n), "{n} manca da non-esiste.md");
    }
    let out = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-I", "scripts/api.py", "Trash2"])
        .current_dir(&repo)
        .output()
        .unwrap();
    let t = String::from_utf8_lossy(&out.stdout);
    assert!(t.contains("IconName::Delete"), "{t}");
}
