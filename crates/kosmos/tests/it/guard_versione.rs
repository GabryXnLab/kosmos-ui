//! La versione del workspace è quella dell'ultimo tag, cioè della prima voce rilasciata di CHANGELOG.md (B-03).
//! Al rilascio: versione nuova, tag locale, `scripts/catalogo.py --changelog`, commit dei due file, tag spostato lì.

#[test]
fn la_versione_coincide_con_il_changelog() {
    let released = include_str!("../../../../CHANGELOG.md")
        .lines()
        .find_map(|l| l.strip_prefix("- **v")?.split_once("**"))
        .expect("CHANGELOG.md senza voci rilasciate")
        .0;
    assert_eq!(env!("CARGO_PKG_VERSION"), released);
}
