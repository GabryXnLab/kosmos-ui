//! Il catalogo generato (`docs/catalogo/`, `llms.txt`) segue il codice (A-01): `scripts/catalogo.py --controlla`
//! rigenera in memoria e confronta. Se fallisce: `python3 scripts/catalogo.py` e committa i file cambiati.
use std::path::Path;
use std::process::Command;

#[test]
fn catalogo_aggiornato() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-I", "scripts/catalogo.py", "--controlla"])
        .current_dir(&repo)
        .output()
        .expect("python3 eseguibile");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
