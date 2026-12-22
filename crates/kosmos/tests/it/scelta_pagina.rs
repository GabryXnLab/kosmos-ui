//! `galleria`: `KOSMOS_PAGE` sconosciuto non cade più in silenzio sulla pagina 0.
#[path = "../../examples/vetrina/scelta_pagina.rs"]
mod scelta;

const T: &[&str] = &["Base", "Grafo di rete", "Lotto K-23 (c)", "Layout animato"];

#[test]
fn accetta_titolo_slug_e_indice() {
    assert_eq!(scelta::resolve(T, ""), Ok(0));
    assert_eq!(scelta::resolve(T, "grafo di RETE"), Ok(1));
    assert_eq!(scelta::resolve(T, "grafo-di-rete"), Ok(1));
    assert_eq!(scelta::resolve(T, "lotto-k-23-c"), Ok(2));
    assert_eq!(scelta::resolve(T, "Lotto K-23 (c)"), Ok(2));
    assert_eq!(scelta::resolve(T, "3"), Ok(3));
}

#[test]
fn un_nome_sbagliato_e_un_errore_con_i_validi() {
    let e = scelta::resolve(T, "grafo-rete").unwrap_err();
    assert!(e.contains("Grafo di rete") && e.contains("Base"), "{e}");
    assert!(scelta::resolve(T, "9").is_err());
}
